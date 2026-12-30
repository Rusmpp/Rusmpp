use super::{ConcatenatedShortMessage8Bit, ConcatenatedShortMessage16Bit};

/// Concatenated Short Message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ConcatenatedShortMessage {
    ConcatenatedShortMessage8Bit(ConcatenatedShortMessage8Bit),
    ConcatenatedShortMessage16Bit(ConcatenatedShortMessage16Bit),
}

impl ConcatenatedShortMessage {
    /// Reference number for the concatenated message.
    pub const fn reference(&self) -> u16 {
        match self {
            Self::ConcatenatedShortMessage8Bit(concatenation) => concatenation.reference() as u16,
            Self::ConcatenatedShortMessage16Bit(concatenation) => concatenation.reference(),
        }
    }

    /// Total number of parts in the concatenated message.
    pub const fn total_parts(&self) -> u8 {
        match self {
            Self::ConcatenatedShortMessage8Bit(concatenation) => concatenation.total_parts(),
            Self::ConcatenatedShortMessage16Bit(concatenation) => concatenation.total_parts(),
        }
    }

    /// Part number of this message.
    pub const fn part_number(&self) -> u8 {
        match self {
            Self::ConcatenatedShortMessage8Bit(concatenation) => concatenation.part_number(),
            Self::ConcatenatedShortMessage16Bit(concatenation) => concatenation.part_number(),
        }
    }
}
