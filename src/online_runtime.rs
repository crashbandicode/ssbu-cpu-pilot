//! Online binding and the scene-wide native analysis lease. All state below
//! belongs to the game thread, just like PILOT. No fighter input is written here.
use super::*;
use ssbu_cpu_pilot_core::online::{self, Analysis, Pads, Route, Scope, Stage};

struct Lease {
    scope: Scope,
    manager: usize,
    slot: u8,
    service: usize,
    random: usize,
    stage_id: i32,
    stream: Stream,
    progress: Stage,
}

static SCENE: Owned<Option<(Scope, usize)>> = Owned(UnsafeCell::new(None));
static PADS: Owned<Pads> = Owned(UnsafeCell::new(Pads::new()));
/// The last mapping of an online battle, ours or not, and whether one came
/// after a pause and `observe` has not yet told a new battle from a stall.
static MAPPED: Owned<u64> = Owned(UnsafeCell::new(0));
static PAUSED: Owned<bool> = Owned(UnsafeCell::new(false));
static LEASE: Owned<Option<Lease>> = Owned(UnsafeCell::new(None));
// x29 identifies the enclosing native frame, so a nested call cannot end it.
static CALL: Owned<Option<(u64, native::StageCall)>> = Owned(UnsafeCell::new(None));

/// Lease retakes used in the current scene (`online::LEASE_RETAKES`).
static RETAKES: Owned<u8> = Owned(UnsafeCell::new(0));

/// Resolve the local human entry for this scope by its controller slot.
/// Quickplay, Elite and Battle Arenas (since 0.2.10): only the local entry
/// must qualify; peers count for slots and CPUs (`online::online_bind`).
/// The flag says whether any fighter leads a partner with an AI of its own.
unsafe fn pair(scope: Scope, manager: usize, mask: u8) -> Result<(Native, bool), (&'static str, Reason)> {
    if scope != Scope::Online1v1 {
        return pair_strict(scope, manager, mask).map_err(|gate| (gate, Reason::Binding));
    }
    let service = native::service(base()).ok_or(("service", Reason::Binding))?;
    let mut seats = [None; 8];
    let mut natives = [None; 8];
    let mut partner = false;
    for index in 0..8 {
        let entry = fighter_entry(manager, index as i32);
        let Some(peer) = native::online_entry(base(), entry, service)? else { continue };
        let slot = peer.slot;
        let native_ai = online::plays_itself(peer.ai);
        partner |= peer.ai.partner;
        let n = if !native_ai && mask == 1 << slot {
            native::resolve(base(), peer.ctrl, peer.info, slot).ok().filter(|&n| native::leads_itself(n))
        } else {
            None
        };
        seats[index] = Some(online::Seat { slot, native_ai, qualified: n.is_some() });
        natives[index] = n;
    }
    match online::online_bind(mask, &seats) {
        Ok(index) => natives[index].map(|n| (n, partner)).ok_or(("online_local_entry", Reason::Binding)),
        Err(online::Refusal::NativeAi) => Err(("online_native_ai", Reason::NativeCpu)),
        Err(online::Refusal::Local) => Err(("online_local_not_human", Reason::Binding)),
        Err(online::Refusal::Slots) => Err(("online_pair_or_slot", Reason::Binding)),
    }
}

/// Any native AI among the manager's entries (Online1v1 lease isolation).
/// Unreadable or out-of-range entries count as present: the lease is dropped.
unsafe fn native_ai_present(manager: usize) -> bool {
    let Some(service) = native::service(base()) else { return true };
    (0..8).any(|index| match native::online_entry(base(), fighter_entry(manager, index), service) {
        Ok(Some(peer)) => online::plays_itself(peer.ai) || peer.ai.partner,
        Ok(None) => false,
        Err(_) => true,
    })
}

/// Every occupied Local Wireless entry must qualify as a loaded human.
unsafe fn pair_strict(scope: Scope, manager: usize, mask: u8) -> Result<(Native, bool), &'static str> {
    let mut slots = [None; 8];
    let mut natives = [None; 8];
    for index in 0..8 {
        let entry = fighter_entry(manager, index as i32);
        if entry == 0 {
            continue;
        }
        if entry % 8 != 0 {
            return Err("online_entry_alignment");
        }
        let (ctrl, info) = native::controller(base(), entry)?;
        let slot = read_u32(ctrl + 8);
        if slot >= 8 {
            return Err("online_slot_bounds");
        }
        let n = native::resolve(base(), ctrl, info, slot as u8)?;
        if !native::leads_itself(n) {
            return Err("online_subfighter_ai");
        }
        slots[index] = Some(n.slot);
        natives[index] = Some(n);
    }
    let index = online::battle_entry(scope, mask, &slots).ok_or("online_pair_or_slot")?;
    let n = natives[index].ok_or("online_local_entry")?;
    if natives.iter().flatten().any(|peer| peer.service != n.service || peer.random != n.random) {
        return Err("online_pair_service");
    }
    Ok((n, natives.iter().flatten().any(|&peer| native::has_partner(peer))))
}

/// Every mapping of an online battle, before anything decides on its slot.
pub(super) unsafe fn mapping(scope: Scope, now: u64) {
    if !matches!(scope, Scope::Online1v1 | Scope::LocalWireless) {
        return;
    }
    if now.saturating_sub(core::mem::replace(&mut *MAPPED.0.get(), now)) > STALE_TICKS {
        (*PADS.0.get()).after_pause();
        *PAUSED.0.get() = true;
    }
}

/// A pad's mapping in an online battle whose network slot is known: it is not
/// sent, and its slot can be another player's. Nothing is driven or reported.
pub(super) unsafe fn foreign_pad(station: bool, scope: Scope) -> bool {
    let current = manager().map(|m| (scope, m));
    scope == Scope::Online1v1 && current.is_some() && *SCENE.0.get() == current && !(*PADS.0.get()).counts(station)
}

pub(super) unsafe fn observe(slot: u8, scope: Scope, station: bool) -> Seen {
    let none = |gate, why| Seen { native: None, in_battle: false, can_think: false, gate, why, scope, isolated: false };
    let current = manager().filter(|&m| !call_bool(&IS_RESULT_MODE, m));
    let scene = current.map(|m| (scope, m));
    if *SCENE.0.get() != scene {
        *SCENE.0.get() = scene;
        *PADS.0.get() = Pads::new();
        *LEASE.0.get() = None;
        *RETAKES.0.get() = 0;
        if scene.is_some() {
            diag_event(format_args!("scene scope={scope:?} slot={slot}"));
        }
    }
    let Some(manager) = current else {
        return none("online_no_battle", Reason::NoBattle);
    };
    match online::route(scope, slot) {
        // Training, local battles and the waiting practice.
        Route::LocalP1 => return super::observe(scope),
        Route::Online => {}
        Route::Skip | Route::Off => return none("unsupported_scope", Reason::UnsupportedScope),
    }
    let first = (*PADS.0.get()).note(station, slot);
    if first {
        diag_event(format_args!("mapped slot={slot} network={station}"));
    }
    let own = (*PADS.0.get()).own();
    if scope == Scope::Online1v1 && online::several_local(own) {
        return none("online_local_pads", Reason::LocalPads);
    }
    let (n, partner) = match pair(scope, manager, own) {
        Ok(found) => found,
        Err((gate, why)) => return none(gate, why),
    };
    let ready_go = call_bool(&IS_READY_GO, manager);
    let (phase, d0, _) = native::stage_state(n.service);
    if core::mem::take(&mut *PAUSED.0.get()) && online::new_battle(ready_go, phase) {
        *LEASE.0.get() = None;
        *RETAKES.0.get() = 0;
        diag_event(format_args!("new battle slot={slot}"));
    }
    let analysis = online::analysis(partner, d0);
    let isolated = analysis == Some(Analysis::Native);
    if ready_go && analysis == Some(Analysis::Leased) && (*LEASE.0.get()).is_none() {
        let (phase, d0, stage_id) = native::stage_state(n.service);
        // The first lease of a scene starts at phase 1 (as before). Online1v1
        // since 0.2.10: a dropped lease is retaken at most LEASE_RETAKES
        // times, once no native AI runs (`pair` just checked every entry) and
        // d0 is clear again. Local Wireless is unchanged.
        let wanted = SETTINGS.load().pilot;
        let taken = &mut *RETAKES.0.get();
        let progress = if scope != Scope::Online1v1 || *taken == 0 {
            Stage::start(wanted, true, phase, d0)
        } else if *taken <= online::LEASE_RETAKES {
            Stage::retake(wanted, true, phase, d0)
        } else {
            None
        };
        if stage_id != -1 && stage_id != 0x138 {
            if let Some(progress) = progress {
                *taken = taken.saturating_add(1);
                *LEASE.0.get() = Some(Lease {
                    scope,
                    manager,
                    slot: n.slot,
                    service: n.service,
                    random: n.random,
                    stage_id,
                    stream: native::stream_copy(n.random),
                    progress,
                });
                diag_event(format_args!("online stage_start slot={} stage={stage_id} phase={phase}", n.slot));
            }
        }
    }
    // The game's own analysis needs no lease: `ready` waits for its phase 2.
    let ready_lease = (*LEASE.0.get()).as_ref().is_some_and(|lease| {
        lease.service == n.service && lease.random == n.random && lease.progress == Stage::Ready
    });
    let owned = online::analysis_owned(analysis, ready_lease);
    let ready = if owned { native::ready(n) } else { Err("online_analysis_not_owned") };
    Seen {
        // A partner without d0 is not ours to touch, even to restore a previous rank.
        native: analysis.map(|_| n),
        in_battle: true,
        can_think: ready_go && ready.is_ok() && online::may_drive(first),
        gate: if !ready_go { "not_ready_go" } else { ready.err().unwrap_or("online_ready") },
        why: if !ready_go {
            Reason::NotReadyGo
        } else if owned {
            Reason::AiNotReady
        } else {
            Reason::Analysis
        },
        scope,
        isolated,
    }
}

/// process_begin +0x60, beyond Training Modpack's entry and body guard.
pub(super) unsafe extern "C" fn begin(ctx: &mut InlineCtx) {
    if !ACTIVE.load(Ordering::Acquire) || (*CALL.0.get()).is_some() {
        return;
    }
    let Some(lease) = &mut *LEASE.0.get() else { return };
    let owner = ctx.registers[19].x() as usize;
    // Validate every borrowed singleton before touching it. A lease survives
    // pilot Off and stock loss, but never the scene/service that owns its data.
    if native::scope(base()) != lease.scope
        || manager() != Some(lease.manager)
        || call_bool(&IS_RESULT_MODE, lease.manager)
        || read_usize(base() + native::offsets::AI_SERVICE) != owner
        || native::service(base()) != Some(lease.service)
        || native::ai_stream(base()) != Some(lease.random)
    {
        *LEASE.0.get() = None;
        return;
    }
    let (_, d0, stage_id) = native::stage_state(lease.service);
    if stage_id != lease.stage_id || d0 & 1 != 0 {
        *LEASE.0.get() = None;
        return;
    }
    // Online1v1 (0.2.10): a peer handed to a CPU, or any secondary AI, may
    // appear mid-battle without d0 set yet; isolating the manager call would
    // then hide or change that native AI's draws on this console only.
    if lease.scope == Scope::Online1v1 && native_ai_present(lease.manager) {
        *LEASE.0.get() = None;
        return;
    }
    // Once phase 2 was reached, a transient unloaded fighter/stock transition
    // must not expose the additional native manager draws. d0 above still
    // relinquishes the lease if a real CPU/subfighter takes over this service.
    // Pending initialization, unlike Ready isolation, needs a live local pair.
    if lease.progress != Stage::Ready {
        if online::local_slot((*PADS.0.get()).own()) != Some(lease.slot)
            || !matches!(pair(lease.scope, lease.manager, 1 << lease.slot), Ok((_, false)))
        {
            lease.progress = Stage::Stopped;
            return;
        }
    }
    if !lease.progress.before(SETTINGS.load().pilot) {
        return;
    }
    let call = native::stage_begin(lease.service, lease.random, lease.stream);
    *CALL.0.get() = Some((ctx.registers[29].x(), call));
}

/// The single native epilogue, including every early exit of process_begin.
pub(super) unsafe extern "C" fn end(ctx: &mut InlineCtx) {
    if !(*CALL.0.get()).as_ref().is_some_and(|(frame, _)| *frame == ctx.registers[29].x()) {
        return;
    }
    let Some((_, call)) = (*CALL.0.get()).take() else { return };
    let Some((stream, phase)) = native::stage_end(base(), call) else {
        *LEASE.0.get() = None;
        return;
    };
    if let Some(lease) = &mut *LEASE.0.get() {
        let before = lease.progress;
        lease.stream = stream;
        lease.progress.after(phase);
        if before != lease.progress && !matches!(lease.progress, Stage::Pending(_)) {
            diag_event(format_args!("online stage={:?} phase={phase} rng_restored=1 d0_restored=1", lease.progress));
        }
    }
}
