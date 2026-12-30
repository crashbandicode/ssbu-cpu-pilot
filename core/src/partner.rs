//! A fighter's AI object kept apart from the game's while a partner's AI plays.
//!
//! In a battle with Ice Climbers the game thinks for Nana on every console. She
//! reads her leader's AI object: the positions and buttons it recorded for her
//! to repeat, and its link to her. The pilot's thinking happens on one console
//! only, so nothing of it may stay in the object. The pilot therefore keeps its
//! decision state in an image of its own and puts it in only while it thinks.
//!
//! Offsets are 13.0.5's: the constructor `0x6b6f10` allocates 0xcd0 bytes, links
//! the partner at `0x6b7870`, and the leader's recording ends at `+0x158`.

/// Size of the AI object.
pub const AI_SIZE: usize = 0xcd0;
/// The first 16 bytes (context and controller pointers) are never written.
pub const KEEP: usize = 0x10;
/// Before this: pointers, the slot and the leader's recording. Always the
/// game's own. From here on: the AI's decision state.
pub const DECISION: usize = 0x198;
/// The leader's pointer to its partner's AI object, null without one.
pub const PARTNER: usize = 0x980;
/// Flag word with the game's "this AI is active" bit.
pub const FLAGS: usize = 0xc44;
pub const ACTIVE: u32 = 0x8000;

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct AiImage(pub [u8; AI_SIZE]);

impl AiImage {
    pub const fn new() -> Self {
        Self([0; AI_SIZE])
    }

    pub fn flags(&self) -> u32 {
        let mut word = [0; 4];
        word.copy_from_slice(&self.0[FLAGS..FLAGS + 4]);
        u32::from_le_bytes(word)
    }

    /// Makes this decision image fit the game's object of this frame: the
    /// game's pointers, recording, partner link and active bit, and the
    /// pilot's own decision state.
    pub fn rebase(&mut self, game: &AiImage) {
        self.0[..DECISION].copy_from_slice(&game.0[..DECISION]);
        self.0[PARTNER..PARTNER + 8].copy_from_slice(&game.0[PARTNER..PARTNER + 8]);
        let flags = (self.flags() & !ACTIVE) | (game.flags() & ACTIVE);
        self.0[FLAGS..FLAGS + 4].copy_from_slice(&flags.to_le_bytes());
    }
}

impl Default for AiImage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(byte: u8) -> AiImage {
        AiImage([byte; AI_SIZE])
    }

    #[test]
    fn a_decision_image_keeps_only_its_decision() {
        let mut game = filled(0x11);
        game.0[FLAGS..FLAGS + 4].copy_from_slice(&ACTIVE.to_le_bytes());
        let mut own = filled(0xee);
        own.0[FLAGS..FLAGS + 4].copy_from_slice(&0x4003u32.to_le_bytes());
        own.rebase(&game);
        for (at, &byte) in own.0.iter().enumerate() {
            let expected = match at {
                0..DECISION => 0x11,
                PARTNER..0x988 => 0x11,
                FLAGS..0xc48 => continue,
                _ => 0xee,
            };
            assert_eq!(byte, expected, "offset {at:#x}");
        }
        // The active bit follows the game, the rest is the pilot's.
        assert_eq!(own.flags(), 0x4003 | ACTIVE);
        own.rebase(&filled(0));
        assert_eq!(own.flags(), 0x4003);
    }

    #[test]
    fn the_leaders_recording_is_never_the_pilots() {
        // Positions +0x10, buttons +0x110, index +0x150, held +0x154.
        const { assert!(KEEP == 0x10 && DECISION >= 0x158 && DECISION <= PARTNER) };
        const { assert!(PARTNER.is_multiple_of(8) && FLAGS + 4 <= AI_SIZE) };
    }
}
