//! Why the pilot is not driving: one byte in `PilotStateV1` (0.2.7), so a
//! reader sees the cause without a diagnostic build. The values are an ABI:
//! they are appended, never renumbered.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Reason {
    /// Not reported: a pilot older than 0.2.7 leaves the byte 0.
    Unreported = 0,
    /// The CPU drove the pad on the last mapped frame.
    Driving = 1,
    /// The setting says the player drives.
    Player = 2,
    /// No final input mapping reached the pilot in the last second (menus,
    /// results, a scene without a battle).
    NoBattleFrames = 3,
    /// The scene's mode is outside the admitted scopes (`online::scope`).
    UnsupportedScope = 4,
    /// No fighter manager, or the results are showing.
    NoBattle = 5,
    /// The fighter count, slot assignment or native controller/AI check failed.
    Binding = 6,
    /// The battle has not reached "GO!".
    NotReadyGo = 7,
    /// Online: the stage-analysis lease is not owned and ready.
    Analysis = 8,
    /// The native AI may not think this frame (pause, inactive record).
    AiNotReady = 9,
    /// A translated host has not confirmed the network hooks yet.
    Unconfirmed = 10,
    /// Local Wireless: the mapping did not come from the verified producer.
    Producer = 11,
    /// Several slots of this online battle can be ours (0.2.9): the network
    /// asked for more than one, or it asked for none and several pads are
    /// mapped. The pilot cannot tell which fighter to drive.
    LocalPads = 12,
    /// Online (0.2.10): the game itself plays a fighter of this battle, for
    /// example one it took from a departed or inactive player (ours included).
    /// Ice Climbers' partner does not count.
    NativeCpu = 13,
}

impl Reason {
    pub const ALL: [Self; 14] = [
        Self::Unreported,
        Self::Driving,
        Self::Player,
        Self::NoBattleFrames,
        Self::UnsupportedScope,
        Self::NoBattle,
        Self::Binding,
        Self::NotReadyGo,
        Self::Analysis,
        Self::AiNotReady,
        Self::Unconfirmed,
        Self::Producer,
        Self::LocalPads,
        Self::NativeCpu,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Unreported => "unreported",
            Self::Driving => "driving",
            Self::Player => "player",
            Self::NoBattleFrames => "no_battle_frames",
            Self::UnsupportedScope => "unsupported_scope",
            Self::NoBattle => "no_battle",
            Self::Binding => "binding",
            Self::NotReadyGo => "not_ready_go",
            Self::Analysis => "analysis",
            Self::AiNotReady => "ai_not_ready",
            Self::Unconfirmed => "unconfirmed",
            Self::Producer => "producer",
            Self::LocalPads => "local_pads",
            Self::NativeCpu => "native_cpu",
        }
    }

    pub fn from_u8(value: u8) -> Option<Self> {
        Self::ALL.get(usize::from(value)).copied()
    }
}

/// What one mapped frame reports: driving wins, then the setting, then what
/// the frame's observation found in the way.
pub const fn frame(cpu_wanted: bool, drove: bool, observed: Reason) -> Reason {
    if drove {
        Reason::Driving
    } else if !cpu_wanted {
        Reason::Player
    } else {
        observed
    }
}

/// What a reader is told: the last frame's reason while mapped frames keep
/// coming, otherwise (and before the first one of a boot) that there are none.
pub const fn reported(stored: Reason, ticks_since_frame: u64, stale_ticks: u64) -> Reason {
    if ticks_since_frame <= stale_ticks {
        stored
    } else {
        Reason::NoBattleFrames
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_values_are_stable_and_distinct() {
        for (index, reason) in Reason::ALL.iter().enumerate() {
            assert_eq!(*reason as u8, index as u8);
            assert_eq!(Reason::from_u8(index as u8), Some(*reason));
        }
        assert_eq!(Reason::from_u8(Reason::ALL.len() as u8), None);
        assert_eq!(Reason::UnsupportedScope as u8, 4);
        assert_eq!(Reason::Producer as u8, 11);
        assert_eq!(Reason::LocalPads as u8, 12);
        assert_eq!(Reason::NativeCpu as u8, 13);
        let mut names: Vec<_> = Reason::ALL.iter().map(|r| r.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Reason::ALL.len());
    }

    #[test]
    fn a_frame_reports_driving_then_the_setting_then_the_observation() {
        for observed in Reason::ALL {
            assert_eq!(frame(true, true, observed), Reason::Driving);
            assert_eq!(frame(false, false, observed), Reason::Player);
            assert_eq!(frame(true, false, observed), observed);
        }
    }

    #[test]
    fn a_reader_sees_stopped_frames_and_never_a_stale_cause() {
        let stale = 19_200_000;
        let scope = Reason::UnsupportedScope;
        assert_eq!(reported(scope, 0, stale), scope);
        assert_eq!(reported(scope, stale, stale), scope);
        assert_eq!(reported(scope, stale + 1, stale), Reason::NoBattleFrames);
        assert_eq!(reported(Reason::Driving, stale + 1, stale), Reason::NoBattleFrames);
        // Before the first mapped frame of a boot: never 0, which is what a
        // pilot older than 0.2.7 leaves in the byte.
        assert_eq!(reported(Reason::NoBattleFrames, u64::MAX, stale), Reason::NoBattleFrames);
        assert_ne!(Reason::NoBattleFrames as u8, 0);
    }
}
