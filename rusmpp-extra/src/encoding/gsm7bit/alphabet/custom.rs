use rusmpp_core::udhs::values::NationalLanguageIndicator;

use crate::encoding::gsm7bit::alphabet::macros::{decode, encode};

use super::Encoded;

/// Custom GSM 7-bit alphabet.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct Gsm7BitCustomAlphabet {
    standard: &'static [(char, u8)],
    extended: &'static [(char, u8)],
    standard_national_language_indicator: Option<NationalLanguageIndicator>,
    extended_national_language_indicator: Option<NationalLanguageIndicator>,
}

impl Gsm7BitCustomAlphabet {
    /// Creates a new [`Gsm7BitCustomAlphabet`].
    pub const fn new(
        standard: &'static [(char, u8)],
        extended: &'static [(char, u8)],
        standard_national_language_indicator: Option<NationalLanguageIndicator>,
        extended_national_language_indicator: Option<NationalLanguageIndicator>,
    ) -> Self {
        Self {
            standard,
            extended,
            standard_national_language_indicator,
            extended_national_language_indicator,
        }
    }

    /// Encodes the given character into a `custom` GSM 7-bit encoded byte using the standard character set.   
    pub const fn encode_standard(&self, ch: char) -> Option<u8> {
        encode!(ch, self.standard)
    }

    /// Encodes the given character into a `custom` GSM 7-bit encoded byte using the extended character set.
    pub const fn encode_extended(&self, ch: char) -> Option<u8> {
        encode!(ch, self.extended)
    }

    /// Decodes the given `custom` GSM 7-bit encoded byte into a character.
    ///
    /// # Returns
    ///
    /// - `Some(char)` if the byte is found in the GSM 7-bit tables.
    /// - `None` if the byte is not found.
    pub const fn decode(&self, encoded: Encoded) -> Option<char> {
        match encoded {
            Encoded::Standard(byte) => decode!(byte, self.standard),
            Encoded::Extended(byte) => decode!(byte, self.extended),
        }
    }

    /// Returns the standard `custom` GSM 7-bit character set.
    pub const fn standard(&self) -> &'static [(char, u8)] {
        self.standard
    }

    /// Returns the extended `custom` GSM 7-bit character set.
    pub const fn extended(&self) -> &'static [(char, u8)] {
        self.extended
    }

    /// Returns the standard [`NationalLanguageIndicator`] for the `custom` GSM 7-bit alphabet.
    pub const fn standard_national_language_indicator(&self) -> Option<NationalLanguageIndicator> {
        self.standard_national_language_indicator
    }

    /// Returns the extended [`NationalLanguageIndicator`] for the `custom` GSM 7-bit alphabet.
    pub const fn extended_national_language_indicator(&self) -> Option<NationalLanguageIndicator> {
        self.extended_national_language_indicator
    }
}
