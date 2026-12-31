//! Online admission and local-pad ownership. Entry indices are not pad slots.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Offline,
    /// The practice in Quickplay's (and Elite Smash's) waiting room while
    /// matchmaking runs. P1 is driven there as in Training (`route`); the
    /// battle a found match starts is `Online1v1`.
    WaitingPractice,
    Online1v1,
    Unsupported,
    LocalWireless,
}

/// What the final-input-mapping hook does with one controller slot's mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// Not P1's mapping in a scope where only P1 is driven: left alone.
    Skip,
    /// P1 (FighterEntry 0 on controller slot 0) and its native AI, as in Training.
    LocalP1,
    /// The online battle: local slot election, then the analysis lease.
    Online,
    /// The pilot never drives here (it still releases an armed session).
    Off,
}

pub const fn route(scope: Scope, slot: u8) -> Route {
    match scope {
        Scope::Offline | Scope::WaitingPractice => {
            if slot == 0 {
                Route::LocalP1
            } else {
                Route::Skip
            }
        }
        Scope::Online1v1 | Scope::LocalWireless => Route::Online,
        Scope::Unsupported => Route::Off,
    }
}

/// An armed pilot belongs to the scope it armed in: it keeps driving, or
/// restores the rank of, the objects it armed only while the scope is the
/// same. When a match is found the waiting practice is torn down and the
/// battle (`Online1v1`) arms afresh on its own objects; the practice's are
/// never touched again, whatever their addresses.
pub const fn same_scene(armed_in: Scope, now: Scope) -> bool {
    armed_in as u8 == now as u8
}

/// Whether the network mapping may run after site installation and, on a
/// translated client, observation of the two callbacks.
pub const fn network_ready(installed: bool, translated: bool, confirmed: bool) -> bool {
    installed && (!translated || confirmed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Native {
    pub ctrl: usize,
    pub ai: usize,
    pub service: usize,
    pub random: usize,
    pub slot: u8,
}

impl Native {
    /// Identity check between the armed frame and this frame, in one scope.
    pub fn same_binding(self, other: Self, scope: Scope) -> bool {
        match scope {
            Scope::Online1v1 | Scope::LocalWireless => self == other,
            _ => self.ctrl == other.ctrl && self.ai == other.ai,
        }
    }
}

/// Quickplay's mode word (`0x53050f0`).
pub const QUICKPLAY_MODE: u32 = 0x0701_0101;
/// Elite Smash: the game promotes the Quickplay mode word to this value.
pub const ELITE_MODE: u32 = 0x0701_0400;
/// The melee byte (`0x52c51b0`) of a Quickplay or Elite battle: `0x0e` in
/// Eden's Quickplay battles, `0x10` in Elite battles on a Switch
/// (2026-11-02). Either is admitted in either mode.
pub const ONLINE_BATTLE_MELEE: [u8; 2] = [0x0e, 0x10];
/// The waiting practice before a Quickplay or local-wireless match (the
/// shared PracticeScene setup), in any mode. Only Quickplay's and Elite's
/// are `Scope::WaitingPractice`.
pub const WAITING_PRACTICE_MELEE: u8 = 0x0d;
/// A local-wireless (LDN) battle: the Training Modpack's 13.0.5 trace. Local
/// Smash on one console is melee `0x00` in the same mode (Eden p01).
pub const LOCAL_WIRELESS_BATTLE: (u8, u32) = (0x01, 0x0201_0000);

/// A Battle Arena battle: melee `0x14` in the arena sequence's mode word
/// (Eden, 2026-12-18, run `ssc-r166-arena-toggle-yg-01`: the arena room reads
/// melee `0x00` in the same mode, the battle `0x14`). Until 0.2.7 no rule
/// named it, so the pilot never armed in an arena match.
pub const ARENA_BATTLE: (u8, u32) = (0x14, 0x0701_0200);

/// The audited online battle scope (a Quickplay, Elite or Battle Arena battle)
/// and the waiting practice of Quickplay and Elite. Local Wireless battles have
/// their own scope; their waiting practice, the arena room, other online modes
/// and uninitialized modes stay off.
/// The mode's top bit is ignored: any `0x07xxxxxx` mode is online and never
/// offline.
pub const fn scope(initialized: bool, melee: u8, mode: u32) -> Scope {
    let mode = mode & 0x7fff_ffff;
    let battle = melee == ONLINE_BATTLE_MELEE[0] || melee == ONLINE_BATTLE_MELEE[1];
    let quickplay = mode == QUICKPLAY_MODE || mode == ELITE_MODE;
    let arena = melee == ARENA_BATTLE.0 && mode == ARENA_BATTLE.1;
    if !initialized {
        Scope::Unsupported
    } else if melee == LOCAL_WIRELESS_BATTLE.0 && mode == LOCAL_WIRELESS_BATTLE.1 {
        Scope::LocalWireless
    } else if (battle && quickplay) || arena {
        Scope::Online1v1
    } else if melee == WAITING_PRACTICE_MELEE && quickplay {
        Scope::WaitingPractice
    } else if melee == ONLINE_BATTLE_MELEE[0]
        || melee == WAITING_PRACTICE_MELEE
        || mode >> 24 == 7
    {
        Scope::Unsupported
    } else {
        Scope::Offline
    }
}

/// At the network producer's call, x30 still names the instruction after BL.
pub const PRODUCER_RETURN: usize = 0x1755254;
/// Ordinary bulk mapping, which passes through silently.
pub const BULK_RETURN: usize = 0x17546f8;

/// Only the station-owned mapping may reach the pilot in a Local Wireless battle.
pub fn caller_allowed(scope: Scope, caller: Option<usize>) -> bool {
    scope != Scope::LocalWireless || caller == Some(PRODUCER_RETURN)
}

pub fn local_slot(mask: u8) -> Option<u8> {
    (mask.count_ones() == 1).then(|| mask.trailing_zeros() as u8)
}

/// Keep the two-player contract for callers that do not specify a battle scope.
pub fn local_entry(mask: u8, slots: &[Option<u8>; 8]) -> Option<usize> {
    select_entry(mask, slots, 2..=2)
}

/// The runtime validates a loaded human controller for every occupied entry.
/// Quickplay, Elite and Battle Arenas share the historical Online1v1 scope
/// (two to four entries). A Local Wireless room holds up to eight fighters.
pub fn battle_entry(scope: Scope, mask: u8, slots: &[Option<u8>; 8]) -> Option<usize> {
    match scope {
        Scope::Online1v1 => select_entry(mask, slots, 2..=4),
        Scope::LocalWireless => select_entry(mask, slots, 2..=8),
        _ => None,
    }
}

/// One occupied FighterEntry of an online battle as the runtime read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    /// The controller slot (`ctrl+8`), below 8.
    pub slot: u8,
    /// The game plays the entry (`plays_itself`): it hands a departed or
    /// inactive player's fighter to a CPU.
    pub native_ai: bool,
    /// The full local qualification (`native::resolve` and `leads_itself`).
    /// Only the local entry needs it.
    pub qualified: bool,
}

/// The AI marks of one entry's controller, as `native::online_entry` read them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntryAi {
    /// An operation CPU: the flag of the controller, of the fighter
    /// information or of the service's slot.
    pub operation_cpu: bool,
    /// The controller itself follows a leader (`ctrl+0x60`).
    pub follower: bool,
    /// The entry's AI leads a partner with an AI of its own (`ai+0x980`):
    /// Popo leads Nana. The player still plays the entry.
    pub partner: bool,
}

/// Whether the game, not a player, plays this entry. A partner's own AI does
/// not make her leader's entry a CPU.
pub const fn plays_itself(ai: EntryAi) -> bool {
    ai.operation_cpu || ai.follower
}

/// Who runs the stage analysis the AI needs in an online battle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Analysis {
    /// Only humans: the game skips it, so the pilot leases it (`Stage`).
    Leased,
    /// The game runs it on every console, because a partner's AI needs it.
    Native,
}

/// `d0` is the game's own mark that an AI plays in this battle.
pub const fn analysis(partner: bool, d0: u8) -> Option<Analysis> {
    if d0 & 1 != 0 {
        Some(Analysis::Native)
    } else if partner {
        None
    } else {
        Some(Analysis::Leased)
    }
}

/// A previous lease cannot authorize a frame that no longer qualifies.
pub const fn analysis_owned(current: Option<Analysis>, ready_lease: bool) -> bool {
    match current {
        Some(Analysis::Native) => true,
        Some(Analysis::Leased) => ready_lease,
        None => false,
    }
}

/// set_rank also writes through a newly linked partner. Never carry a rank
/// restoration into the game's own analysis.
pub const fn restore_rank(armed_isolated: bool, now_isolated: bool) -> bool {
    !armed_isolated && !now_isolated
}

/// Why an online battle binding was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No single local slot, no entry on it, a duplicate slot or a bad count.
    Slots,
    /// The game plays an entry of this battle itself. That fighter, ours
    /// included, is no longer a player's, so nothing is driven.
    NativeAi,
    /// The local entry is no live, loaded human with a single AI (for example
    /// eliminated, or handed to a CPU).
    Local,
}

/// Quickplay, Elite and Battle Arena binding since 0.2.10. Peers only count
/// for slot accounting and native AI. A peer that left (entry gone or
/// controller removed with CPU flags clear) or was eliminated does not
/// end the binding while the local entry stays a qualified human. One to four
/// entries, because peers may leave mid-battle.
pub fn online_bind(mask: u8, seats: &[Option<Seat>; 8]) -> Result<usize, Refusal> {
    if seats.iter().flatten().any(|seat| seat.native_ai) {
        return Err(Refusal::NativeAi);
    }
    let slots = seats.map(|seat| seat.map(|seat| seat.slot));
    let index = select_entry(mask, &slots, 1..=4).ok_or(Refusal::Slots)?;
    match seats[index] {
        Some(seat) if seat.qualified => Ok(index),
        _ => Err(Refusal::Local),
    }
}

/// How many times one battle scene may take its analysis lease after the
/// first. A dropped lease (native CPU presence, a changed singleton) is
/// retaken only when its conditions hold again; this bounds flapping.
pub const LEASE_RETAKES: u8 = 4;

fn select_entry(mask: u8, slots: &[Option<u8>; 8], players: core::ops::RangeInclusive<usize>) -> Option<usize> {
    let local = local_slot(mask)?;
    let mut occupied = 0u8;
    let mut found = None;
    for (index, &entry) in slots.iter().enumerate() {
        let Some(slot) = entry else { continue };
        if slot >= 8 || occupied & (1 << slot) != 0 {
            return None;
        }
        occupied |= 1 << slot;
        if slot == local {
            found = Some(index);
        }
    }
    if players.contains(&(occupied.count_ones() as usize)) { found } else { None }
}

/// The controller slots mapped in one battle scene, by who asked for them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pads {
    /// Mapped for the network: the game asks only for the slots its session
    /// gave this console (`0x16d7730`, returning to `PRODUCER_RETURN`).
    station: u8,
    /// Mapped for any pad on this console, on whatever slot the pad sits.
    pad: u8,
}

impl Pads {
    pub const fn new() -> Self {
        Self { station: 0, pad: 0 }
    }

    /// True when the slot is seen for the first time from this caller.
    pub fn note(&mut self, station: bool, slot: u8) -> bool {
        let seen = if station { &mut self.station } else { &mut self.pad };
        let before = *seen;
        *seen |= 1 << (slot & 7);
        *seen != before
    }

    /// No mapping reached the pilot for a second: another battle may follow,
    /// where our fighter can sit on another slot. The next calls show it.
    pub fn after_pause(&mut self) {
        *self = Self::new();
    }

    /// The slots that can be this console's fighters. Once the network asked,
    /// only its slots, whatever pads are assigned on this console.
    pub const fn own(self) -> u8 {
        if self.station != 0 { self.station } else { self.pad }
    }

    /// Whether this caller's mapping may be driven.
    pub const fn counts(self, station: bool) -> bool {
        station || self.station == 0
    }
}

/// Whether a call may drive, given `Pads::note` for it. The call that shows a
/// slot for the first time never does: a second local player's slot follows
/// later in the same frame.
pub const fn may_drive(first: bool) -> bool {
    !first
}

/// After such a pause: another battle, not a stall inside one. The game keeps
/// the scope and the fighter manager from one online battle to the next. A
/// battle starts before GO with the stage analysis at phase 1.
pub const fn new_battle(ready_go: bool, phase: i32) -> bool {
    !ready_go || phase == 1
}

/// More than one mapped slot makes ownership ambiguous. This observation
/// alone cannot identify the network transport.
pub fn several_local(mask: u8) -> bool {
    mask.count_ones() > 1
}

/// A manager lease is scene-wide, not pilot-wide: after successful analysis,
/// turning the pilot off cannot undo the native phase transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Pending(u8),
    Ready,
    Stopped,
}

impl Stage {
    pub fn start(wanted: bool, human_only: bool, phase: i32, d0: u8) -> Option<Self> {
        (wanted && human_only && phase == 1 && d0 & 1 == 0).then_some(Self::Pending(0))
    }

    /// Retake after a dropped lease: analysis already reached phase 2 in this
    /// scene (by an earlier lease or natively), and again no native AI runs
    /// the manager. Phase 1 starts a bounded attempt as `start` does.
    pub fn retake(wanted: bool, human_only: bool, phase: i32, d0: u8) -> Option<Self> {
        if !(wanted && human_only && d0 & 1 == 0) {
            return None;
        }
        match phase {
            1 => Some(Self::Pending(0)),
            2 => Some(Self::Ready),
            _ => None,
        }
    }

    /// True means isolate this entire manager call and temporarily supply d0.
    pub fn before(&mut self, wanted: bool) -> bool {
        match *self {
            Self::Ready => true,
            Self::Pending(frames) if wanted && frames < 120 => {
                *self = Self::Pending(frames + 1);
                true
            }
            _ => {
                *self = Self::Stopped;
                false
            }
        }
    }

    pub fn after(&mut self, phase: i32) {
        if phase == 2 {
            *self = Self::Ready;
        } else if matches!(self, Self::Pending(120)) {
            *self = Self::Stopped;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{Action, Frame, Session};

    #[test]
    fn scope_excludes_waiting_and_other_online_modes() {
        assert_eq!(scope(true, 0x0e, 0x07010101), Scope::Online1v1);
        assert_eq!(scope(false, 0x0e, 0x07010101), Scope::Unsupported);
        assert_eq!(scope(true, 0x0e, 0x07010102), Scope::Unsupported);
        assert_eq!(scope(true, 0x0c, 0x07010101), Scope::Unsupported);
        assert_eq!(scope(true, 0x0c, 0x01010101), Scope::Offline);
    }

    #[test]
    fn elite_and_quickplay_battles_are_online_but_their_waiting_practice_is_not() {
        // A Switch in Elite Smash, 2026-11-02: waiting practice melee 0x0d,
        // then the battle at melee 0x10, both in mode 0x07010400.
        assert_eq!(scope(true, 0x10, 0x07010400), Scope::Online1v1);
        assert_eq!(scope(true, 0x10, 0x87010400), Scope::Online1v1);
        assert_eq!(scope(false, 0x10, 0x07010400), Scope::Unsupported);
        // Since 0.2.3 the waiting practice is its own scope, never Online1v1.
        assert_eq!(scope(true, 0x0d, 0x07010400), Scope::WaitingPractice);
        assert_eq!(scope(true, 0x00, 0x07010400), Scope::Unsupported);
        // Either battle melee in either mode is the same Quickplay battle.
        assert_eq!(scope(true, 0x0e, 0x07010400), Scope::Online1v1);
        assert_eq!(scope(true, 0x10, 0x07010101), Scope::Online1v1);
        // Other Quickplay/online mode words are not.
        assert_eq!(scope(true, 0x10, 0x07010100), Scope::Unsupported);
        assert_eq!(scope(true, 0x10, 0x07020000), Scope::Unsupported);
    }

    #[test]
    fn an_arena_battle_is_the_online_battle_scope() {
        // Eden, 2026-12-18 (`ssc-r166-arena-toggle-yg-01`): the battle of a
        // Battle Arena reads melee 0x14 in mode 0x07010200.
        assert_eq!(scope(true, 0x14, 0x07010200), Scope::Online1v1);
        assert_eq!(scope(true, 0x14, 0x87010200), Scope::Online1v1);
        assert_eq!(scope(true, 0x14, 0x07010200), scope(true, 0x0e, 0x07010101));
        // One table: an arena battle routes every slot as a Quickplay battle does.
        for slot in 0..=u8::MAX {
            assert_eq!(
                route(scope(true, 0x14, 0x07010200), slot),
                route(scope(true, 0x0e, 0x07010101), slot),
                "slot {slot}"
            );
            assert_eq!(route(scope(true, 0x14, 0x07010200), slot), Route::Online);
        }
        // Not before the mode is initialized; not the arena room (melee 0x00
        // there, or the last battle's melee under another mode word).
        assert_eq!(scope(false, 0x14, 0x07010200), Scope::Unsupported);
        assert_eq!(scope(true, 0x00, 0x07010200), Scope::Unsupported);
        assert_eq!(scope(true, 0x14, 0x01000000), Scope::Offline);
        // The pair is exact: neither half admits another mode's battle.
        assert_eq!(scope(true, 0x0e, 0x07010200), Scope::Unsupported);
        assert_eq!(scope(true, 0x10, 0x07010200), Scope::Unsupported);
        assert_eq!(scope(true, 0x0d, 0x07010200), Scope::Unsupported);
        assert_eq!(scope(true, 0x14, 0x07010101), Scope::Unsupported);
        assert_eq!(scope(true, 0x14, 0x07010400), Scope::Unsupported);
        assert_eq!(scope(true, 0x14, 0x07010201), Scope::Unsupported);
        assert_eq!(scope(true, 0x14, 0x07010300), Scope::Unsupported);
        assert_eq!(scope(true, 0x14, 0x07020000), Scope::Unsupported);
    }

    #[test]
    fn local_wireless_battles_and_waiting_practice_are_never_offline() {
        // Local wireless (LDN): waiting practice melee 0x0d, battle melee 0x01,
        // both in mode 0x02010000; local Smash on one console is melee 0x00.
        assert_eq!(scope(true, 0x01, 0x02010000), Scope::LocalWireless);
        assert_eq!(scope(true, 0x0d, 0x02010000), Scope::Unsupported);
        assert_eq!(scope(true, 0x00, 0x02010000), Scope::Offline);
        // Training (melee 0x20, mode 0x04040000) stays offline.
        assert_eq!(scope(true, 0x20, 0x04040000), Scope::Offline);
    }

    #[test]
    fn an_online_mode_with_its_top_bit_set_is_never_offline() {
        for mode in [0x87010101, 0x87010400, 0x87020000] {
            for melee in [0x00, 0x01, 0x0c, 0x0d, 0x0e, 0x10, 0x20] {
                assert_ne!(scope(true, melee, mode), Scope::Offline, "melee {melee:#x} mode {mode:#x}");
            }
        }
        assert_eq!(scope(true, 0x00, 0x82010000), Scope::Offline);
    }

    const SCOPES: [Scope; 5] = [Scope::Offline, Scope::WaitingPractice, Scope::Online1v1, Scope::Unsupported, Scope::LocalWireless];

    #[test]
    fn local_wireless_caller_is_station_owned() {
        for scope in SCOPES {
            for caller in [Some(PRODUCER_RETURN), Some(BULK_RETURN), Some(0), None] {
                assert_eq!(caller_allowed(scope, caller), scope != Scope::LocalWireless || caller == Some(0x1755254));
            }
        }
    }

    #[test]
    fn local_wireless_uses_network_route() {
        assert_eq!(scope(false, 1, 0x02010000), Scope::Unsupported);
        for mode in [0x02010000, 0x82010000] {
            let wireless = scope(true, 1, mode);
            assert_eq!(wireless, Scope::LocalWireless);
            for slot in 0..=u8::MAX {
                assert_eq!(route(wireless, slot), route(Scope::Online1v1, slot));
            }
        }
    }

    #[test]
    fn the_waiting_practice_is_its_own_scope() {
        // Quickplay's waiting room, and Elite Smash's (the Switch, 2026-11-02).
        assert_eq!(scope(true, 0x0d, 0x07010101), Scope::WaitingPractice);
        assert_eq!(scope(true, 0x0d, 0x07010400), Scope::WaitingPractice);
        assert_eq!(scope(true, 0x0d, 0x87010101), Scope::WaitingPractice);
        assert_eq!(scope(true, 0x0d, 0x87010400), Scope::WaitingPractice);
        // Not before the game mode is initialized, not local wireless, not
        // other online or offline modes.
        assert_eq!(scope(false, 0x0d, 0x07010101), Scope::Unsupported);
        assert_eq!(scope(true, 0x0d, 0x02010000), Scope::Unsupported);
        assert_eq!(scope(true, 0x0d, 0x07010100), Scope::Unsupported);
        assert_eq!(scope(true, 0x0d, 0x07010102), Scope::Unsupported);
        assert_eq!(scope(true, 0x0d, 0x07020000), Scope::Unsupported);
        assert_eq!(scope(true, 0x0d, 0x01010101), Scope::Unsupported);
        assert_eq!(scope(true, 0x0d, 0x04040000), Scope::Unsupported);
        // The battle a found match starts stays Online1v1.
        assert_eq!(scope(true, 0x0e, 0x07010101), Scope::Online1v1);
        assert_eq!(scope(true, 0x10, 0x07010400), Scope::Online1v1);
    }

    #[test]
    fn the_waiting_practice_drives_p1_like_training() {
        // One table: Training (melee 0x20, mode 0x04040000), local Smash and
        // the two waiting rooms take the same route for every slot.
        let training = scope(true, 0x20, 0x04040000);
        let local = scope(true, 0x00, 0x02010000);
        assert_eq!(training, Scope::Offline);
        assert_eq!(local, Scope::Offline);
        for waiting in [scope(true, 0x0d, 0x07010101), scope(true, 0x0d, 0x07010400)] {
            for slot in 0..=u8::MAX {
                assert_eq!(route(waiting, slot), route(training, slot), "slot {slot}");
                assert_eq!(route(waiting, slot), route(local, slot), "slot {slot}");
            }
            assert_eq!(route(waiting, 0), Route::LocalP1);
            for slot in 1..8 {
                assert_eq!(route(waiting, slot), Route::Skip);
            }
        }
    }

    #[test]
    fn online_routes_are_unchanged() {
        for slot in 0..=u8::MAX {
            assert_eq!(route(Scope::Online1v1, slot), Route::Online);
            assert_eq!(route(Scope::Unsupported, slot), Route::Off);
        }
        // Battles, local wireless and other online modes: as in 0.2.2.
        for (melee, mode, wanted) in [
            (0x0e, 0x07010101, Route::Online),
            (0x10, 0x07010400, Route::Online),
            (0x0e, 0x87010400, Route::Online),
            (0x01, 0x02010000, Route::Online),
            (0x0d, 0x02010000, Route::Off),
            (0x0e, 0x07010102, Route::Off),
            (0x0c, 0x07010101, Route::Off),
            (0x00, 0x07010400, Route::Off),
        ] {
            for slot in 0..8 {
                assert_eq!(route(scope(true, melee, mode), slot), wanted, "melee {melee:#x} mode {mode:#x}");
            }
        }
    }

    #[test]
    fn armed_objects_are_never_touched_in_another_scope() {
        for armed_in in SCOPES {
            for now in SCOPES {
                assert_eq!(same_scene(armed_in, now), armed_in == now, "{armed_in:?} -> {now:?}");
            }
        }
    }

    /// The runtime's frame (`pilot_frame`): identity is the same objects in
    /// the same scope, and a release restores the rank only on those.
    fn frame(armed_in: Scope, now: Scope, same_objects: bool, think: bool) -> (Frame, bool) {
        let same = same_objects && same_scene(armed_in, now);
        let f = Frame {
            desired: Some(3),
            in_battle: true,
            same_identity: same,
            can_think: think,
        };
        (f, same)
    }

    #[test]
    fn the_waiting_practice_hands_over_to_the_battle() {
        let mut session = Session::new();
        let practice = scope(true, 0x0d, 0x07010101);
        let battle = scope(true, 0x0e, 0x07010101);
        let (f, _) = frame(practice, practice, true, true);
        assert_eq!(session.step(f), Action::Arm(3));
        let (f, _) = frame(practice, practice, true, true);
        assert_eq!(session.step(f), Action::Think);
        // The first battle frame, even if the battle's objects sit at the
        // practice's addresses: released, and the old objects not restored.
        for same_objects in [false, true] {
            let mut s = session;
            let (f, restores) = frame(practice, battle, same_objects, false);
            assert_eq!(s.step(f), Action::Release);
            assert!(!restores);
            assert_eq!(s.armed(), None);
            // The battle then arms afresh once its own path is ready.
            let (f, _) = frame(battle, battle, true, false);
            assert_eq!(s.step(f), Action::None);
            let (f, _) = frame(battle, battle, true, true);
            assert_eq!(s.step(f), Action::Arm(3));
        }
        // Back in the waiting practice after the battle: the same again.
        let mut s = Session::new();
        let (f, _) = frame(battle, battle, true, true);
        assert_eq!(s.step(f), Action::Arm(3));
        let (f, restores) = frame(battle, practice, true, true);
        assert_eq!(s.step(f), Action::Release);
        assert!(!restores);
    }

    #[test]
    fn every_mask_elects_only_one_slot() {
        for mask in 0..=u8::MAX {
            let selected = local_slot(mask);
            assert_eq!(selected.is_some(), mask.count_ones() == 1);
            if let Some(slot) = selected {
                assert_eq!(mask, 1 << slot);
            }
        }
    }

    #[test]
    fn slot_is_not_entry_index_and_pair_must_be_unique() {
        let mut slots = [None; 8];
        slots[1] = Some(5);
        slots[6] = Some(2);
        assert_eq!(local_entry(1 << 5, &slots), Some(1));
        assert_eq!(local_entry(1 << 2, &slots), Some(6));
        assert_eq!(local_entry(1, &slots), None);
        assert_eq!(local_entry((1 << 2) | (1 << 5), &slots), None);
        // The original two-player selector stays strict.
        slots[0] = Some(0);
        assert_eq!(local_entry(1 << 5, &slots), None);
        slots[0] = None;
        slots[6] = Some(5);
        assert_eq!(local_entry(1 << 5, &slots), None);
        slots[6] = None;
        assert_eq!(local_entry(1 << 5, &slots), None);
    }

    #[test]
    fn three_and_four_player_battles_find_the_local_entry() {
        // R534 session 3: a public Quickplay with 2 other players' games.
        let mut slots = [None; 8];
        slots[0] = Some(0);
        slots[1] = Some(1);
        slots[2] = Some(2);
        assert_eq!(battle_entry(Scope::Online1v1, 1 << 1, &slots), Some(1));
        slots[3] = Some(3);
        assert_eq!(battle_entry(Scope::Online1v1, 1 << 3, &slots), Some(3));
        assert_eq!(battle_entry(Scope::Online1v1, 1 << 0, &slots), Some(0));
        // Five or more is no online battle; one is no pair.
        slots[4] = Some(4);
        assert_eq!(battle_entry(Scope::Online1v1, 1 << 0, &slots), None);
        let mut one = [None; 8];
        one[0] = Some(0);
        assert_eq!(battle_entry(Scope::Online1v1, 1, &one), None);
        // Still exactly one local slot, and it must be one of the entries.
        let mut four = [None; 8];
        for (i, s) in four.iter_mut().take(4).enumerate() {
            *s = Some(i as u8);
        }
        assert_eq!(battle_entry(Scope::Online1v1, (1 << 1) | (1 << 2), &four), None);
        assert_eq!(battle_entry(Scope::Online1v1, 1 << 6, &four), None);
        // Two entries on one slot stay refused.
        four[3] = Some(1);
        assert_eq!(battle_entry(Scope::Online1v1, 1 << 1, &four), None);
    }

    #[test]
    fn local_wireless_selects_only_the_station_slot() {
        let mut slots = [None; 8];
        for (entry, slot) in [(0, 3), (2, 0), (4, 5), (6, 7)] {
            slots[entry] = Some(slot);
            if entry == 0 {
                assert_eq!(battle_entry(Scope::LocalWireless, 1 << slot, &slots), None);
                continue;
            }
            for (index, owned) in slots.iter().enumerate() {
                if let Some(owned) = owned {
                    assert_eq!(battle_entry(Scope::LocalWireless, 1 << owned, &slots), Some(index));
                }
            }
            assert_eq!(battle_entry(Scope::LocalWireless, 0b1001, &slots), None);
            assert_eq!(battle_entry(Scope::LocalWireless, 1 << 1, &slots), None);
        }
        // A fifth fighter is accepted in Local Wireless (up to eight).
        slots[7] = Some(2);
        assert_eq!(battle_entry(Scope::LocalWireless, 1, &slots), Some(2));
        slots[7] = None;
        slots[6] = Some(5);
        assert_eq!(battle_entry(Scope::LocalWireless, 1, &slots), None);
    }

    #[test]
    fn local_wireless_accepts_two_to_eight_entries_and_online_stays_at_four() {
        // n entries: entry i on slot 7 - i, so entry 0 is always on slot 7.
        let room = |n: usize| {
            let mut slots = [None; 8];
            for (index, s) in slots.iter_mut().take(n).enumerate() {
                *s = Some(7 - index as u8);
            }
            slots
        };
        for n in 1..=8 {
            let slots = room(n);
            let lw = (2..=8).contains(&n);
            let online = (2..=4).contains(&n);
            for index in 0..n {
                let mask = 1 << (7 - index);
                assert_eq!(battle_entry(Scope::LocalWireless, mask, &slots), lw.then_some(index), "lw n={n}");
                assert_eq!(battle_entry(Scope::Online1v1, mask, &slots), online.then_some(index), "online n={n}");
            }
        }
        // Five and eight accepted, with the console's own fighter on slot 7.
        assert_eq!(battle_entry(Scope::LocalWireless, 1 << 7, &room(5)), Some(0));
        assert_eq!(battle_entry(Scope::LocalWireless, 1 << 7, &room(8)), Some(0));
        assert_eq!(battle_entry(Scope::Online1v1, 1 << 7, &room(5)), None);
        // One entry: no peer.
        assert_eq!(battle_entry(Scope::LocalWireless, 1 << 7, &room(1)), None);
        // A ninth fighter cannot be distinct: eight entries already use every
        // slot, and a ninth controller slot (8) is out of bounds.
        let mut nine = room(8);
        nine[7] = Some(8);
        assert_eq!(battle_entry(Scope::LocalWireless, 1 << 7, &nine), None);
        nine[7] = Some(7);
        assert_eq!(battle_entry(Scope::LocalWireless, 1 << 7, &nine), None);
        // Still exactly one local slot, and it must be one of the entries.
        assert_eq!(battle_entry(Scope::LocalWireless, (1 << 7) | (1 << 6), &room(8)), None);
        assert_eq!(battle_entry(Scope::LocalWireless, 1 << 0, &room(5)), None);
    }

    #[test]
    fn duplicate_remote_slots_are_not_distinct_fighters() {
        let mut slots = [None; 8];
        slots[1] = Some(5);
        slots[4] = Some(0);
        slots[7] = Some(5);
        assert_eq!(battle_entry(Scope::Online1v1, 1, &slots), None);
        slots[7] = Some(7);
        assert_eq!(battle_entry(Scope::Online1v1, 1, &slots), Some(4));
    }

    #[test]
    fn a_new_battle_forgets_the_slot_of_the_last_one() {
        // The XPS seat, 2026-12-30: P1 on slot 0 in a Quickplay match, then P2
        // on slot 1 in an arena (pilot-online/ARENA.md, local_pads for the
        // whole fight). The first match had ended with the connection, without
        // a results screen, on the same fighter manager. Both directions.
        let seats = [human(0), human(1), None, None, None, None, None, None];
        for (before, now) in [(0, 1), (1, 0)] {
            let mut pads = Pads::new();
            pads.note(false, before);
            pads.note(true, before);
            assert_eq!(online_bind(pads.own(), &seats), Ok(usize::from(before)));
            pads.after_pause();
            assert!(pads.counts(false), "the loading's pad mapping counts again");
            pads.note(false, now);
            assert!(!several_local(pads.own()));
            pads.note(true, now);
            assert_eq!(online_bind(pads.own(), &seats), Ok(usize::from(now)));
        }
    }

    #[test]
    fn every_battle_of_an_arena_gets_its_own_leases() {
        // Before GO, or at GO with the analysis not started: another battle.
        assert!(new_battle(false, 2) && new_battle(false, 1) && new_battle(true, 1));
        // A network stall of more than a second inside a fight keeps its lease.
        assert!(!new_battle(true, 2));
        // Ten arena matches in a row: the retakes of one never use up another's.
        let mut taken = 0;
        for battle in 0..10 {
            if new_battle(false, 2) {
                taken = 0;
            }
            assert!(taken <= LEASE_RETAKES, "battle {battle} would stay on analysis");
            taken += 1;
        }
    }

    #[test]
    fn the_network_slot_decides_over_a_pads_slot() {
        let mut pads = Pads::new();
        assert!(pads.note(false, 0) && !pads.note(false, 0));
        assert!(pads.note(true, 1));
        let seats = [human(0), human(1), None, None, None, None, None, None];
        assert_eq!(online_bind(pads.own(), &seats), Ok(1), "never the host's fighter");
        // The other slot can be another player's: its mapping is left alone.
        assert!(pads.counts(true) && !pads.counts(false));
    }

    #[test]
    fn several_pads_and_one_network_player_are_one_local_player() {
        let mut pads = Pads::new();
        for slot in [0, 1, 4] {
            pads.note(false, slot);
        }
        // Before the network asks, or on a client that never does, several
        // pads stay ambiguous and one pad decides as before.
        assert!(several_local(pads.own()) && pads.counts(false));
        let mut one = Pads::new();
        one.note(false, 1);
        assert_eq!(one.own(), 1 << 1);
        assert!(one.counts(false));
        pads.note(true, 1);
        assert_eq!(pads.own(), 1 << 1);
    }

    #[test]
    fn two_network_players_on_one_console_stay_ambiguous() {
        let mut pads = Pads::new();
        pads.note(false, 0);
        pads.note(true, 2);
        assert_eq!(pads.own(), 1 << 2);
        pads.note(true, 3);
        assert!(several_local(pads.own()));
        assert_eq!(online_bind(pads.own(), &four_humans()), Err(Refusal::Slots));
    }

    /// One frame of the network's calls: the slots that are driven.
    fn driven(pads: &mut Pads, slots: &[u8]) -> Vec<u8> {
        let call = |&slot: &u8| {
            let first = pads.note(true, slot);
            online_bind(pads.own(), &four_humans()).is_ok() && may_drive(first)
        };
        slots.iter().copied().filter(call).collect()
    }

    #[test]
    fn a_second_local_player_is_counted_before_the_first_is_driven() {
        // Beside Ice Climbers the game runs the analysis, so no lease delays
        // the first call. The network asks for one slot after the other in a
        // frame: at GO, and again after a stall of more than a second.
        let mut pads = Pads::new();
        for start in ["GO", "stall"] {
            for frame in 0..3 {
                assert!(driven(&mut pads, &[0, 2]).is_empty(), "{start}, frame {frame}");
            }
            pads.after_pause();
        }
        // One local player waits for a single frame.
        let mut one = Pads::new();
        assert!(driven(&mut one, &[2]).is_empty());
        assert_eq!(driven(&mut one, &[2]), [2]);
    }

    #[test]
    fn several_mapped_slots_are_ambiguous() {
        assert!(!several_local(0));
        for slot in 0..8 {
            assert!(!several_local(1 << slot));
        }
        assert!(several_local(0b11));
        assert!(several_local(0b1010));
        assert!(several_local(0xff));
    }

    #[test]
    fn stage_needs_intent_and_no_existing_cpu() {
        assert_eq!(Stage::start(true, true, 1, 0), Some(Stage::Pending(0)));
        assert_eq!(Stage::start(false, true, 1, 0), None);
        assert_eq!(Stage::start(true, false, 1, 0), None);
        assert_eq!(Stage::start(true, true, 2, 0), None);
        assert_eq!(Stage::start(true, true, 1, 1), None);
    }

    #[test]
    fn successful_stage_keeps_rng_lease_after_pilot_off() {
        let mut stage = Stage::Pending(0);
        assert!(stage.before(true));
        stage.after(2);
        assert!(stage.before(false));
        assert_eq!(stage, Stage::Ready);
        // Online d1 rechecks stage analysis; keep the lease on a regression.
        stage.after(1);
        assert!(stage.before(false));
    }

    fn human(slot: u8) -> Option<Seat> {
        Some(Seat { slot, native_ai: false, qualified: true })
    }

    fn four_humans() -> [Option<Seat>; 8] {
        let mut seats = [None; 8];
        for (index, seat) in seats.iter_mut().take(4).enumerate() {
            *seat = human(index as u8);
        }
        seats
    }

    #[test]
    fn a_peer_leaving_mid_battle_keeps_the_binding() {
        // R537 session 2 shape: four entries, the local player on slot 0.
        let mut seats = four_humans();
        assert_eq!(online_bind(1, &seats), Ok(0));
        // 4 -> 3 -> 2 -> 1: departed peers have no entry (or a removed controller with CPU flags clear).
        for gone in [3, 2, 1] {
            seats[gone] = None;
            assert_eq!(online_bind(1, &seats), Ok(0), "after entry {gone} left");
        }
        // The local entry may sit at any index and slot.
        let mut seats = four_humans();
        seats[2] = human(6);
        seats[1] = None;
        assert_eq!(online_bind(1 << 6, &seats), Ok(2));
    }

    #[test]
    fn an_eliminated_peer_keeps_the_binding() {
        let mut seats = four_humans();
        // Out of stocks: still an entry, no longer a loaded, qualified human.
        seats[3] = Some(Seat { slot: 3, native_ai: false, qualified: false });
        assert_eq!(online_bind(1, &seats), Ok(0));
        seats[2] = Some(Seat { slot: 2, native_ai: false, qualified: false });
        assert_eq!(online_bind(1, &seats), Ok(0));
    }

    #[test]
    fn a_peer_handed_to_a_cpu_refuses_the_binding() {
        // R537 session 2, frame 162440: peer entry 3 turned `is_operation_cpu`.
        let mut seats = four_humans();
        seats[3] = Some(Seat { slot: 3, native_ai: true, qualified: false });
        assert_eq!(online_bind(1, &seats), Err(Refusal::NativeAi));
        // The same for a peer on another slot.
        let mut seats = four_humans();
        seats[1] = Some(Seat { slot: 1, native_ai: true, qualified: true });
        assert_eq!(online_bind(1, &seats), Err(Refusal::NativeAi));
        // Once that entry is gone, the binding holds again.
        seats[1] = None;
        assert_eq!(online_bind(1, &seats), Ok(0));
    }

    const POPO: EntryAi = EntryAi { operation_cpu: false, follower: false, partner: true };

    fn seat(slot: u8, ai: EntryAi) -> Option<Seat> {
        Some(Seat { slot, native_ai: plays_itself(ai), qualified: true })
    }

    #[test]
    fn ice_climbers_on_either_side_keep_the_binding() {
        // SSC 2de72f4 against OpenSmash 0.6.5, run2 (2026-12-30): entry 0 Ice
        // Climbers, entry 1 Cloud. Both pilots read native_cpu from the load on.
        let mut seats = [None; 8];
        seats[0] = seat(0, POPO);
        seats[1] = seat(1, EntryAi::default());
        assert_eq!(online_bind(1 << 0, &seats), Ok(0), "our own Ice Climbers");
        assert_eq!(online_bind(1 << 1, &seats), Ok(1), "the other player's Ice Climbers");
        seats[1] = seat(1, POPO);
        assert_eq!(online_bind(1 << 1, &seats), Ok(1), "both");
    }

    #[test]
    fn an_entry_the_game_plays_is_never_bound() {
        // The same battle after the game's inactivity takeover, and a peer
        // handed to a CPU: with or without a partner.
        for partner in [false, true] {
            for (operation_cpu, follower) in [(true, false), (false, true), (true, true)] {
                let cpu = EntryAi { operation_cpu, follower, partner };
                assert!(plays_itself(cpu));
                let mut seats = [None; 8];
                seats[0] = seat(0, cpu);
                seats[1] = seat(1, EntryAi::default());
                assert_eq!(online_bind(1 << 0, &seats), Err(Refusal::NativeAi));
                assert_eq!(online_bind(1 << 1, &seats), Err(Refusal::NativeAi));
            }
        }
        assert!(!plays_itself(EntryAi::default()));
    }

    #[test]
    fn the_game_runs_the_analysis_itself_beside_a_partner() {
        // Only humans: leased, as before.
        assert_eq!(analysis(false, 0), Some(Analysis::Leased));
        // A partner sets d0 on every console. A lease would hide her draws.
        assert_eq!(analysis(true, 1), Some(Analysis::Native));
        // d0 stays set when her player leaves a match of three or four.
        assert_eq!(analysis(false, 1), Some(Analysis::Native));
        // A partner the game has not announced: neither is safe.
        assert_eq!(analysis(true, 0), None);
    }

    #[test]
    fn online_needs_both_manager_sites_and_the_mode_guard() {
        for mode_ok in [true, false] {
            for begin in [true, false] {
                for end in [true, false] {
                    let installed = mode_ok && begin && end;
                    assert_eq!(network_ready(installed, false, false), installed, "native branch");
                    assert_eq!(network_ready(installed, true, true), installed, "translated branch");
                    assert!(!network_ready(installed, true, false));
                }
            }
        }
    }

    #[test]
    fn a_ready_lease_does_not_authorize_an_unannounced_partner() {
        assert!(analysis_owned(analysis(false, 0), true));
        assert!(!analysis_owned(analysis(false, 0), false));
        assert!(analysis_owned(analysis(true, 1), false));
        assert!(!analysis_owned(analysis(true, 0), true));
    }

    #[test]
    fn a_rank_restore_must_not_follow_a_new_partner_link() {
        assert!(restore_rank(false, false));
        assert!(!restore_rank(false, true));
        assert!(!restore_rank(true, true));
        assert!(!restore_rank(true, false));
    }

    #[test]
    fn an_isolated_decision_never_reuses_an_old_service_or_random_stream() {
        let armed = Native { ctrl: 8, ai: 16, service: 24, random: 32, slot: 0 };
        for scope in [Scope::LocalWireless, Scope::Online1v1] {
            for current in [Native { service: 48, ..armed }, Native { random: 56, ..armed }, Native { slot: 1, ..armed }] {
                let mut session = Session::new();
                let f = |now| frame(scope, scope, armed.same_binding(now, scope), true).0;
                assert_eq!(session.step(f(armed)), Action::Arm(3));
                assert_eq!(session.step(f(current)), Action::Release);
                assert_eq!(session.step(f(current)), Action::Arm(3));
            }
        }
        for scope in [Scope::Offline, Scope::WaitingPractice] {
            assert!(armed.same_binding(Native { service: 48, ..armed }, scope));
            assert!(!armed.same_binding(Native { ai: 56, ..armed }, scope));
        }
    }

    #[test]
    fn the_local_fighter_eliminated_or_handed_to_a_cpu_releases() {
        let mut seats = four_humans();
        seats[0] = Some(Seat { slot: 0, native_ai: false, qualified: false });
        assert_eq!(online_bind(1, &seats), Err(Refusal::Local));
        seats[0] = Some(Seat { slot: 0, native_ai: true, qualified: false });
        assert_eq!(online_bind(1, &seats), Err(Refusal::NativeAi));
        // No local entry at all (its fighter is gone).
        seats[0] = None;
        assert_eq!(online_bind(1, &seats), Err(Refusal::Slots));
    }

    #[test]
    fn online_bind_keeps_slot_accounting_strict() {
        let mut seats = four_humans();
        // Duplicate or reused slot, local or remote.
        seats[3] = human(1);
        assert_eq!(online_bind(1, &seats), Err(Refusal::Slots));
        assert_eq!(online_bind(1 << 1, &seats), Err(Refusal::Slots));
        // A reused slot after its first owner left is one fighter again.
        seats[1] = None;
        assert_eq!(online_bind(1 << 1, &seats), Ok(3));
        // Several or no local slots; a local slot without an entry.
        let seats = four_humans();
        assert_eq!(online_bind(0b11, &seats), Err(Refusal::Slots));
        assert_eq!(online_bind(0, &seats), Err(Refusal::Slots));
        assert_eq!(online_bind(1 << 6, &seats), Err(Refusal::Slots));
        // Five entries is no online battle.
        let mut five = four_humans();
        five[4] = human(4);
        assert_eq!(online_bind(1, &five), Err(Refusal::Slots));
    }

    #[test]
    fn local_wireless_requires_a_peer_even_when_online_bind_can_continue() {
        let mut seats = [None; 8];
        seats[0] = Some(Seat { slot: 0, native_ai: false, qualified: true });
        let slots = seats.map(|seat| seat.map(|s| s.slot));
        assert_eq!(online_bind(1, &seats), Ok(0));
        assert_eq!(battle_entry(Scope::LocalWireless, 1, &slots), None);
    }

    #[test]
    fn a_dropped_lease_is_retaken_only_without_native_ai() {
        assert_eq!(Stage::retake(true, true, 2, 0), Some(Stage::Ready));
        assert_eq!(Stage::retake(true, true, 1, 0), Some(Stage::Pending(0)));
        assert_eq!(Stage::retake(true, true, 0, 0), None);
        assert_eq!(Stage::retake(true, true, 2, 1), None);
        assert_eq!(Stage::retake(true, false, 2, 0), None);
        assert_eq!(Stage::retake(false, true, 2, 0), None);
        // A first lease still needs phase 1.
        assert_eq!(Stage::start(true, true, 2, 0), None);
        const { assert!(LEASE_RETAKES > 0 && LEASE_RETAKES < 16) };
    }

    #[test]
    fn stage_attempts_are_bounded_and_cancellation_is_terminal() {
        let mut stage = Stage::Pending(0);
        for _ in 0..120 {
            assert!(stage.before(true));
            stage.after(1);
        }
        assert_eq!(stage, Stage::Stopped);
        assert!(!stage.before(true));
        let mut stage = Stage::Pending(0);
        assert!(!stage.before(false));
        assert!(!stage.before(true));
        let mut stage = Stage::Pending(119);
        assert!(stage.before(true));
        stage.after(2);
        assert_eq!(stage, Stage::Ready);
    }
}
