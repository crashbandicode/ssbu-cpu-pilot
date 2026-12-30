//! Switch-only raw game calls for the AI-as-pad (13.0.5). Ported from the
//! Training Modpack fork's `cpu_pilot.rs` (`native`, `ready`, `set_rank`,
//! `think`, `finish`), unchanged in what they read, write and call.
//!
//! The caller must already have checked the game version and the 64-byte
//! guards of every function called here, and must call these only on the
//! game thread during a battle. Every AI call runs on a private copy of the
//! AI random stream (stream 4, `ai`), and the shared stream is put back
//! before returning, so the AI's draws never reach the checked stream.
use crate::online::EntryAi;
use crate::pad::{self, MappedInputs};
use crate::partner::{AiImage, AI_SIZE, KEEP, PARTNER};
use crate::reason::Reason;
use core::ptr;

pub mod offsets {
    pub const AI_THINK: usize = 0x2da180;
    pub const AI_SET_RANK: usize = 0x6b8400;
    pub const AI_RESET: usize = 0x2d8d40;
    pub const RANK_TABLE: usize = 0x4470dc0;
    pub const AI_SERVICE: usize = 0x52b6fd8;
    pub const RNG_ROOT: usize = 0x52c35b0;
    pub const CONTROLLER_VTABLE: usize = 0x4f85d30;
    /// Byte offset of stream 4 (`ai`) among the 0x14-byte random streams.
    pub const AI_STREAM: usize = 0x50;
    /// FighterEntry fields.
    pub const ENTRY_CONTROLLER: usize = 0x4178;
    pub const ENTRY_INFO: usize = 0xf8;
    pub const MODE_INITIALIZED: usize = 0x53144d8;
    pub const MELEE_MODE: usize = 0x52c51b0;
    pub const GAME_MODE: usize = 0x53050f0;
}

/// The AI stream is 20 bytes.
pub type Stream = [u8; 20];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Native {
    pub ctrl: usize,
    pub ai: usize,
    pub service: usize,
    pub random: usize,
    pub slot: u8,
}

#[inline]
unsafe fn read<T: Copy>(address: usize) -> T {
    ptr::read_unaligned(address as *const T)
}

#[inline]
unsafe fn write<T: Copy>(address: usize, value: T) {
    ptr::write_unaligned(address as *mut T, value)
}

#[inline]
unsafe fn ptr_at(address: usize) -> Option<usize> {
    let value: usize = read(address);
    (value != 0 && value % 8 == 0).then_some(value)
}

unsafe fn check_controller(base: usize, ctrl: usize) -> Result<(), &'static str> {
    if ctrl == 0 || ctrl % 8 != 0 {
        return Err("controller_pointer");
    }
    if read::<usize>(ctrl) != base + offsets::CONTROLLER_VTABLE {
        return Err("controller_vtable");
    }
    Ok(())
}

/// The controller and fighter-info pointers of a `FighterEntry`.
pub unsafe fn controller(base: usize, entry: usize) -> Result<(usize, usize), &'static str> {
    let ctrl = read(entry + offsets::ENTRY_CONTROLLER);
    check_controller(base, ctrl)?;
    let info = ptr_at(entry + offsets::ENTRY_INFO).ok_or("fighter_info_pointer")?;
    Ok((ctrl, info))
}

/// The address of the shared AI random stream.
pub unsafe fn ai_stream(base: usize) -> Option<usize> {
    ptr_at(ptr_at(ptr_at(base + offsets::RNG_ROOT)?)?).map(|state| state + offsets::AI_STREAM)
}

/// The AI service singleton.
pub unsafe fn service(base: usize) -> Option<usize> {
    ptr_at(ptr_at(base + offsets::AI_SERVICE)?)
}

pub unsafe fn scope(base: usize) -> crate::online::Scope {
    crate::online::scope(
        read::<u8>(base + offsets::MODE_INITIALIZED) & 1 != 0,
        read(base + offsets::MELEE_MODE),
        read(base + offsets::GAME_MODE),
    )
}

/// The entry's controller follows no leader: Popo's, never Nana's.
pub unsafe fn leads_itself(n: Native) -> bool {
    read::<usize>(n.ctrl + 0x60) == 0
}

/// The fighter leads a partner with an AI of its own.
pub unsafe fn has_partner(n: Native) -> bool {
    read::<usize>(n.ai + PARTNER) != 0
}

/// One controller observed by both online mapping and the manager hook.
pub struct OnlineEntry {
    pub ctrl: usize,
    pub info: usize,
    pub slot: u8,
    pub ai: EntryAi,
}

/// A missing controller does not erase the fighter-info CPU flag. With no
/// slot to index, require all eight service flags clear before skipping it.
/// A malformed live controller cannot establish that the peer left.
pub unsafe fn online_entry(base: usize, entry: usize, service: usize) -> Result<Option<OnlineEntry>, (&'static str, Reason)> {
    if entry == 0 {
        return Ok(None);
    }
    if entry % 8 != 0 {
        return Err(("online_entry_alignment", Reason::Binding));
    }
    let ctrl = read::<usize>(entry + offsets::ENTRY_CONTROLLER);
    let info = read::<usize>(entry + offsets::ENTRY_INFO);
    if info % 8 != 0 {
        return Err(("fighter_info_pointer", Reason::Binding));
    }
    let cpu = ("online_native_ai", Reason::NativeCpu);
    if ctrl == 0 {
        if (info != 0 && read::<u8>(info + 0x92) != 0) || read::<u64>(service + 0x80) != 0 {
            return Err(cpu);
        }
        return Ok(None);
    }
    check_controller(base, ctrl).map_err(|gate| (gate, Reason::Binding))?;
    let slot = read::<u32>(ctrl + 8);
    if slot >= 8 {
        return Err(("online_slot_bounds", Reason::Binding));
    }
    let mut found = EntryAi {
        operation_cpu: read::<u8>(ctrl + 0x70) != 0 || read::<u8>(service + 0x80 + slot as usize) != 0,
        follower: read::<usize>(ctrl + 0x60) != 0,
        partner: false,
    };
    if info == 0 {
        return Err(if crate::online::plays_itself(found) { cpu } else { ("fighter_info_pointer", Reason::Binding) });
    }
    found.operation_cpu |= read::<u8>(info + 0x92) != 0;
    let ai = read::<usize>(ctrl + 0x58);
    if !crate::online::plays_itself(found) && ai != 0 {
        if ai % 8 != 0 || read::<usize>(ai + 8) != ctrl {
            return Err(("ai_controller_backlink", Reason::Binding));
        }
        found.partner = read::<usize>(ai + PARTNER) != 0;
    }
    Ok(Some(OnlineEntry { ctrl, info, slot: slot as u8, ai: found }))
}

/// Native manager inputs/identity used for the scene-wide online lease.
pub unsafe fn stage_state(service: usize) -> (i32, u8, i32) {
    (read(service + 0x1fc), read(service + 0xd0), read(service + 0x150))
}

/// Saved shared inputs for one synchronous process_begin call. Only its
/// matching post-body hook may finish it, before the native epilogue runs.
pub struct StageCall {
    service: usize,
    random: usize,
    shared: Stream,
    d0: u8,
}

pub unsafe fn stage_begin(service: usize, random: usize, private: Stream) -> StageCall {
    let call = StageCall {
        service,
        random,
        shared: read(random),
        d0: read(service + 0xd0),
    };
    write(random, private);
    write(service + 0xd0, call.d0 | 1);
    call
}

/// Restore each storage independently, and never dereference a dead singleton.
pub unsafe fn stage_end(base: usize, call: StageCall) -> Option<(Stream, i32)> {
    let same_random = ai_stream(base) == Some(call.random);
    let same_service = service(base) == Some(call.service);
    let private = if same_random {
        let private = read(call.random);
        write(call.random, call.shared);
        Some(private)
    } else {
        None
    };
    if same_service {
        write(call.service + 0xd0, call.d0);
        private.map(|private| (private, read(call.service + 0x1fc)))
    } else {
        None
    }
}

pub unsafe fn stream_copy(random: usize) -> Stream {
    read(random)
}

/// Qualifies P1's own (human) AI object: back-links, slot, loaded scripts,
/// and no operation-CPU flag anywhere (a real CPU is never piloted).
pub unsafe fn resolve(base: usize, ctrl: usize, info: usize, slot: u8) -> Result<Native, &'static str> {
    let ai = ptr_at(ctrl + 0x58).ok_or("ai_pointer")?;
    let context = ptr_at(ptr_at(ai).ok_or("ai_context_root")?).ok_or("ai_context")?;
    let service = service(base).ok_or("service")?;
    if read::<usize>(ai + 8) != ctrl {
        return Err("ai_controller_backlink");
    }
    if read::<usize>(context + 0x30) != ai {
        return Err("context_ai_backlink");
    }
    let s = i32::from(slot);
    if read::<i32>(ctrl + 8) != s || read::<i32>(ctrl + 0x6c) != s || read::<i32>(ai + 0x160) != s {
        return Err("native_slot_mismatch");
    }
    if read::<u8>(ctrl + 0x69) != 1 {
        return Err("controller_not_loaded");
    }
    if read::<u8>(ctrl + 0x70) != 0 {
        return Err("controller_operation_cpu");
    }
    if read::<u8>(info + 0x92) != 0 {
        return Err("fighter_info_operation_cpu");
    }
    if read::<u8>(service + 0x80 + usize::from(slot & 7)) != 0 {
        return Err("service_operation_cpu");
    }
    if read::<u8>(context + 0x38) == 0 {
        return Err("context_not_loaded");
    }
    if read::<usize>(context + 0x10) == 0 || read::<usize>(context + 0x18) == 0 {
        return Err("context_scripts_missing");
    }
    let random = ai_stream(base).ok_or("rng_state")?;
    Ok(Native {
        ctrl,
        ai,
        service,
        random,
        slot,
    })
}

/// The native AI may think this frame.
pub unsafe fn ready(n: Native) -> Result<(), &'static str> {
    let record = ptr_at(n.ai + 0x168).ok_or("ai_record_pointer")?;
    if read::<i32>(n.service + 0x1fc) != 2 {
        return Err("service_not_battle");
    }
    if read::<u8>(n.ctrl + 0x69) == 0 {
        return Err("ready_controller_not_loaded");
    }
    if read::<u32>(n.ai + 0xc44) & 0x8000 == 0 {
        return Err("ai_active_flag_missing");
    }
    if read::<u8>(n.ai + 0xc08) == 0x24 {
        return Err("ai_control_mode");
    }
    let flags: u32 = read(record + 0x54);
    if flags & 0x8000_0000 == 0 {
        return Err("record_active_flag_missing");
    }
    if flags & 0x800 != 0 {
        return Err("record_pause_flag");
    }
    if read::<u8>(record + 0x55) & 8 != 0 {
        return Err("record_inactive_flag");
    }
    if read::<u8>(record + 0x260) != 0 {
        return Err("record_blocked_state");
    }
    Ok(())
}

pub unsafe fn rank_table(base: usize) -> [i32; 8] {
    read(base + offsets::RANK_TABLE)
}

pub unsafe fn rank(n: Native) -> i32 {
    read(n.ai + 0xc0c)
}

unsafe fn set_rank(base: usize, n: Native, rank: i32, initialize: bool) {
    let call: unsafe extern "C" fn(usize, i32) = core::mem::transmute(base + offsets::AI_SET_RANK);
    call(n.ctrl, rank);
    if initialize {
        // set_rank returns early when the rank is unchanged; initialize the
        // slot's scripts explicitly, as the native 0-to-1 operation switch does.
        let flag = n.service + 0x80 + usize::from(n.slot & 7);
        let previous: u8 = read(flag);
        let reset: unsafe extern "C" fn(usize, u32) = core::mem::transmute(base + offsets::AI_RESET);
        write(flag, 1u8);
        reset(n.ai, 1);
        write(flag, previous);
    }
}

/// Arms P1's AI at `rank`. Returns the old rank (for `release`) and the
/// private stream the AI continues from.
pub unsafe fn arm(base: usize, n: Native, rank_value: u8) -> (i32, Stream) {
    let shared: Stream = read(n.random);
    let old = rank(n);
    set_rank(base, n, i32::from(rank_value), true);
    let private: Stream = read(n.random);
    write(n.random, shared);
    (old, private)
}

/// One AI decision on the private stream, as P1's mapped input. The
/// controller's input fields (`+0xc..+0x58`) and the shared stream are
/// restored before returning.
pub unsafe fn think(base: usize, n: Native, private: &mut Stream) -> MappedInputs {
    let controller: [u8; 0x4c] = read(n.ctrl + 0xc);
    let shared: Stream = read(n.random);
    write(n.random, *private);
    let call: unsafe extern "C" fn(usize) = core::mem::transmute(base + offsets::AI_THINK);
    call(n.ai);
    let decision = pad::from_ai(read(n.ctrl + 0xc), read(n.ctrl + 0x10), read(n.ctrl + 0x14));
    write(n.ctrl + 0xc, controller);
    *private = read(n.random);
    write(n.random, shared);
    decision
}

/// Restores the rank saved by `arm`, keeping the shared stream unchanged.
pub unsafe fn release(base: usize, n: Native, old_rank: i32) {
    let shared: Stream = read(n.random);
    set_rank(base, n, old_rank, false);
    write(n.random, shared);
}

/// The service's shared scalars: d0, the stage and the AI's counters.
const SERVICE_SCALARS: usize = 0xd0;
const SERVICE_SCALARS_SIZE: usize = 0x134;

/// The pilot's decision state while the game thinks for a partner itself, and
/// room for the game's own bytes during a call (`partner`).
pub struct Isolation {
    decision: AiImage,
    game: AiImage,
    service: [u8; SERVICE_SCALARS_SIZE],
}

impl Isolation {
    pub const fn new() -> Self {
        Self { decision: AiImage::new(), game: AiImage::new(), service: [0; SERVICE_SCALARS_SIZE] }
    }

    unsafe fn save(&mut self, n: Native) {
        ptr::copy_nonoverlapping(n.ai as *const u8, self.game.0.as_mut_ptr(), AI_SIZE);
        ptr::copy_nonoverlapping((n.service + SERVICE_SCALARS) as *const u8, self.service.as_mut_ptr(), SERVICE_SCALARS_SIZE);
    }

    /// Takes the decision out and puts the game's bytes back.
    unsafe fn restore(&mut self, n: Native) {
        ptr::copy_nonoverlapping(n.ai as *const u8, self.decision.0.as_mut_ptr(), AI_SIZE);
        put(n.ai, &self.game);
        ptr::copy_nonoverlapping(self.service.as_ptr(), (n.service + SERVICE_SCALARS) as *mut u8, SERVICE_SCALARS_SIZE);
    }
}

impl Default for Isolation {
    fn default() -> Self {
        Self::new()
    }
}

unsafe fn put(ai: usize, image: &AiImage) {
    ptr::copy_nonoverlapping(image.0.as_ptr().add(KEEP), (ai + KEEP) as *mut u8, AI_SIZE - KEEP);
}

/// `arm` with the game's AI object, its partner's and the service unchanged.
/// `set_rank` also gives the partner the rank, so she is unlinked for the call.
pub unsafe fn arm_isolated(base: usize, n: Native, rank_value: u8, isolation: &mut Isolation) -> Stream {
    isolation.save(n);
    write(n.ai + PARTNER, 0usize);
    let (_, private) = arm(base, n, rank_value);
    isolation.restore(n);
    private
}

/// `think` from the pilot's own decision state, with the game's AI object and
/// the service unchanged. There is nothing to restore when the pilot lets go.
pub unsafe fn think_isolated(base: usize, n: Native, private: &mut Stream, isolation: &mut Isolation) -> MappedInputs {
    isolation.save(n);
    isolation.decision.rebase(&isolation.game);
    put(n.ai, &isolation.decision);
    let decision = think(base, n, private);
    isolation.restore(n);
    decision
}
