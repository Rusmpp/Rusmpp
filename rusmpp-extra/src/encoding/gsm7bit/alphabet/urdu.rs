use rusmpp_core::udhs::values::NationalLanguageIndicator;

use crate::encoding::gsm7bit::alphabet::macros::{decode, encode};

use super::Encoded;

/// Urdu GSM 7-bit alphabet.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct Gsm7BitUrduAlphabet;

impl Default for Gsm7BitUrduAlphabet {
    fn default() -> Self {
        Self::new()
    }
}

impl Gsm7BitUrduAlphabet {
    /// Creates a new [`Gsm7BitUrduAlphabet`].
    pub const fn new() -> Self {
        Self
    }
}

impl Gsm7BitUrduAlphabet {
    /// Encodes the given character into a `urdu` GSM 7-bit encoded byte using the standard character set.
    pub const fn encode_standard(&self, ch: char) -> Option<u8> {
        Standard::encode(ch)
    }

    /// Encodes the given character into a `urdu` GSM 7-bit encoded byte using the extended character set.
    pub const fn encode_extended(&self, ch: char) -> Option<u8> {
        Extended::encode(ch)
    }

    /// Decodes the given `urdu` GSM 7-bit encoded byte into a character.
    ///
    /// # Returns
    ///
    /// - `Some(char)` if the byte is found in the GSM 7-bit tables.
    /// - `None` if the byte is not found.
    pub const fn decode(&self, encoded: Encoded) -> Option<char> {
        match encoded {
            Encoded::Standard(byte) => Standard::decode(byte),
            Encoded::Extended(byte) => Extended::decode(byte),
        }
    }

    /// Returns the standard `urdu` GSM 7-bit character set.
    pub const fn standard() -> &'static [(char, u8)] {
        STANDARD
    }

    /// Returns the extended `urdu` GSM 7-bit character set.
    pub const fn extended() -> &'static [(char, u8)] {
        EXTENDED
    }

    /// Returns the standard [`NationalLanguageIndicator`] for the `urdu` GSM 7-bit alphabet.
    pub const fn standard_national_language_indicator() -> Option<NationalLanguageIndicator> {
        Some(NationalLanguageIndicator::Urdu)
    }

    /// Returns the extended [`NationalLanguageIndicator`] for the `urdu` GSM 7-bit alphabet.
    pub const fn extended_national_language_indicator() -> Option<NationalLanguageIndicator> {
        Some(NationalLanguageIndicator::Urdu)
    }
}

pub(super) struct Standard;

struct Extended;

impl Standard {
    pub(super) const fn encode(ch: char) -> Option<u8> {
        encode!(ch, STANDARD)
    }

    pub(super) const fn decode(byte: u8) -> Option<char> {
        decode!(byte, STANDARD)
    }
}

impl Extended {
    const fn encode(ch: char) -> Option<u8> {
        encode!(ch, EXTENDED)
    }

    const fn decode(byte: u8) -> Option<char> {
        decode!(byte, EXTENDED)
    }
}

static STANDARD: &[(char, u8)] = &[
    ('\u{0627}', 0x00),
    ('\u{0622}', 0x01),
    ('\u{0628}', 0x02),
    ('\u{067B}', 0x03),
    ('\u{0680}', 0x04),
    ('\u{067E}', 0x05),
    ('\u{06A6}', 0x06),
    ('\u{062A}', 0x07),
    ('\u{06C2}', 0x08),
    ('\u{067F}', 0x09),
    ('\n', 0x0A),
    ('\u{0679}', 0x0B),
    ('\u{067D}', 0x0C),
    ('\r', 0x0D),
    ('\u{067A}', 0x0E),
    ('\u{067C}', 0x0F),
    ('\u{062B}', 0x10),
    ('\u{062C}', 0x11),
    ('\u{0681}', 0x12),
    ('\u{0684}', 0x13),
    ('\u{0683}', 0x14),
    ('\u{0685}', 0x15),
    ('\u{0686}', 0x16),
    ('\u{0687}', 0x17),
    ('\u{062D}', 0x18),
    ('\u{062E}', 0x19),
    ('\u{062F}', 0x1A),
    ('\u{068C}', 0x1C),
    ('\u{0688}', 0x1D),
    ('\u{0689}', 0x1E),
    ('\u{068A}', 0x1F),
    (' ', 0x20),
    ('!', 0x21),
    ('\u{068F}', 0x22),
    ('\u{068D}', 0x23),
    ('\u{0630}', 0x24),
    ('\u{0631}', 0x25),
    ('\u{0691}', 0x26),
    ('\u{0693}', 0x27),
    (')', 0x28),
    ('(', 0x29),
    ('\u{0699}', 0x2A),
    ('\u{0632}', 0x2B),
    (',', 0x2C),
    ('\u{0696}', 0x2D),
    ('.', 0x2E),
    ('\u{0698}', 0x2F),
    ('0', 0x30),
    ('1', 0x31),
    ('2', 0x32),
    ('3', 0x33),
    ('4', 0x34),
    ('5', 0x35),
    ('6', 0x36),
    ('7', 0x37),
    ('8', 0x38),
    ('9', 0x39),
    (':', 0x3A),
    (';', 0x3B),
    ('\u{069A}', 0x3C),
    ('\u{0633}', 0x3D),
    ('\u{0634}', 0x3E),
    ('?', 0x3F),
    ('\u{0635}', 0x40),
    ('\u{0636}', 0x41),
    ('\u{0637}', 0x42),
    ('\u{0638}', 0x43),
    ('\u{0639}', 0x44),
    ('\u{0641}', 0x45),
    ('\u{0642}', 0x46),
    ('\u{06A9}', 0x47),
    ('\u{06AA}', 0x48),
    ('\u{06AB}', 0x49),
    ('\u{06AF}', 0x4A),
    ('\u{06B3}', 0x4B),
    ('\u{06B1}', 0x4C),
    ('\u{0644}', 0x4D),
    ('\u{0645}', 0x4E),
    ('\u{0646}', 0x4F),
    ('\u{06BA}', 0x50),
    ('\u{06BB}', 0x51),
    ('\u{06BC}', 0x52),
    ('\u{0648}', 0x53),
    ('\u{06C4}', 0x54),
    ('\u{06D5}', 0x55),
    ('\u{06C1}', 0x56),
    ('\u{06BE}', 0x57),
    ('\u{0621}', 0x58),
    ('\u{06CC}', 0x59),
    ('\u{06D0}', 0x5A),
    ('\u{06D2}', 0x5B),
    ('\u{064D}', 0x5C),
    ('\u{0650}', 0x5D),
    ('\u{064F}', 0x5E),
    ('\u{0657}', 0x5F),
    ('\u{0654}', 0x60),
    ('a', 0x61),
    ('b', 0x62),
    ('c', 0x63),
    ('d', 0x64),
    ('e', 0x65),
    ('f', 0x66),
    ('g', 0x67),
    ('h', 0x68),
    ('i', 0x69),
    ('j', 0x6A),
    ('k', 0x6B),
    ('l', 0x6C),
    ('m', 0x6D),
    ('n', 0x6E),
    ('o', 0x6F),
    ('p', 0x70),
    ('q', 0x71),
    ('r', 0x72),
    ('s', 0x73),
    ('t', 0x74),
    ('u', 0x75),
    ('v', 0x76),
    ('w', 0x77),
    ('x', 0x78),
    ('y', 0x79),
    ('z', 0x7A),
    ('\u{0655}', 0x7B),
    ('\u{0651}', 0x7C),
    ('\u{0653}', 0x7D),
    ('\u{0656}', 0x7E),
    ('\u{0670}', 0x7F),
];

static EXTENDED: &[(char, u8)] = &[
    ('@', 0x00),
    ('£', 0x01),
    ('$', 0x02),
    ('¥', 0x03),
    ('¿', 0x04),
    ('"', 0x05),
    ('¤', 0x06),
    ('%', 0x07),
    ('&', 0x08),
    ('\'', 0x09),
    ('\u{000C}', 0x0A),
    ('*', 0x0B),
    ('+', 0x0C),
    ('-', 0x0E),
    ('/', 0x0F),
    ('<', 0x10),
    ('=', 0x11),
    ('>', 0x12),
    ('¡', 0x13),
    ('^', 0x14),
    ('¡', 0x15),
    ('_', 0x16),
    ('#', 0x17),
    ('*', 0x18),
    ('\u{0600}', 0x19),
    ('\u{0601}', 0x1A),
    ('\u{06F0}', 0x1C),
    ('\u{06F1}', 0x1D),
    ('\u{06F2}', 0x1E),
    ('\u{06F3}', 0x1F),
    ('\u{06F4}', 0x20),
    ('\u{06F5}', 0x21),
    ('\u{06F6}', 0x22),
    ('\u{06F7}', 0x23),
    ('\u{06F8}', 0x24),
    ('\u{06F9}', 0x25),
    ('\u{060C}', 0x26),
    ('\u{060D}', 0x27),
    ('{', 0x28),
    ('}', 0x29),
    ('\u{060E}', 0x2A),
    ('\u{060F}', 0x2B),
    ('\u{0610}', 0x2C),
    ('\u{0611}', 0x2D),
    ('\u{0612}', 0x2E),
    ('\\', 0x2F),
    ('\u{0613}', 0x30),
    ('\u{0614}', 0x31),
    ('\u{061B}', 0x32),
    ('\u{061F}', 0x33),
    ('\u{0640}', 0x34),
    ('\u{0652}', 0x35),
    ('\u{0658}', 0x36),
    ('\u{066B}', 0x37),
    ('\u{066C}', 0x38),
    ('\u{0672}', 0x39),
    ('\u{0673}', 0x3A),
    ('\u{06CD}', 0x3B),
    ('[', 0x3C),
    ('~', 0x3D),
    (']', 0x3E),
    ('\u{06D4}', 0x3F),
    ('|', 0x40),
    ('A', 0x41),
    ('B', 0x42),
    ('C', 0x43),
    ('D', 0x44),
    ('E', 0x45),
    ('F', 0x46),
    ('G', 0x47),
    ('H', 0x48),
    ('I', 0x49),
    ('J', 0x4A),
    ('K', 0x4B),
    ('L', 0x4C),
    ('M', 0x4D),
    ('N', 0x4E),
    ('O', 0x4F),
    ('P', 0x50),
    ('Q', 0x51),
    ('R', 0x52),
    ('S', 0x53),
    ('T', 0x54),
    ('U', 0x55),
    ('V', 0x56),
    ('W', 0x57),
    ('X', 0x58),
    ('Y', 0x59),
    ('Z', 0x5A),
    ('€', 0x65),
];
