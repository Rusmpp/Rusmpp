mod custom;
mod default;
mod macros;
mod spanish;
mod turkish;
mod urdu;

pub use custom::Gsm7BitCustomAlphabet;
pub use default::Gsm7BitDefaultAlphabet;
pub use spanish::Gsm7BitSpanishAlphabet;
pub use turkish::Gsm7BitTurkishAlphabet;
pub use urdu::Gsm7BitUrduAlphabet;

use rusmpp_core::udhs::values::NationalLanguageIndicator;

/// GSM 7-bit escape character.
pub const ESCAPE_CHARACTER: u8 = 0x1B;

/// GSM 7-bit alphabet.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Gsm7BitAlphabet {
    /// Default GSM 7-bit alphabet.
    Default(Gsm7BitDefaultAlphabet),
    /// Spanish GSM 7-bit alphabet.
    Spanish(Gsm7BitSpanishAlphabet),
    /// Turkish GSM 7-bit alphabet.
    Turkish(Gsm7BitTurkishAlphabet),
    /// Urdu GSM 7-bit alphabet.
    Urdu(Gsm7BitUrduAlphabet),
    /// Custom GSM 7-bit alphabet.
    Custom(Gsm7BitCustomAlphabet),
}

impl Default for Gsm7BitAlphabet {
    fn default() -> Self {
        Self::default()
    }
}

impl Gsm7BitAlphabet {
    /// Returns the GSM 7-bit escape character `0x1B` ([`ESCAPE_CHARACTER`]).
    pub const fn escape_character() -> u8 {
        ESCAPE_CHARACTER
    }

    /// Creates a new [`Gsm7BitAlphabet`] with the [`Gsm7BitDefaultAlphabet`].
    pub const fn default() -> Self {
        Self::Default(Gsm7BitDefaultAlphabet::new())
    }

    /// Creates a new [`Gsm7BitAlphabet`] with the [`Gsm7BitSpanishAlphabet`].
    pub const fn spanish() -> Self {
        Self::Spanish(Gsm7BitSpanishAlphabet::new())
    }

    /// Creates a new [`Gsm7BitAlphabet`] with the [`Gsm7BitTurkishAlphabet`].
    pub const fn turkish() -> Self {
        Self::Turkish(Gsm7BitTurkishAlphabet::new())
    }

    /// Creates a new [`Gsm7BitAlphabet`] with the [`Gsm7BitUrduAlphabet`].
    pub const fn urdu() -> Self {
        Self::Urdu(Gsm7BitUrduAlphabet::new())
    }

    /// Creates a new [`Gsm7BitAlphabet`] with a [`Gsm7BitCustomAlphabet`].
    pub const fn custom(
        standard: &'static [(char, u8)],
        extended: &'static [(char, u8)],
        standard_national_language_indicator: Option<NationalLanguageIndicator>,
        extended_national_language_indicator: Option<NationalLanguageIndicator>,
    ) -> Self {
        Self::Custom(Gsm7BitCustomAlphabet::new(
            standard,
            extended,
            standard_national_language_indicator,
            extended_national_language_indicator,
        ))
    }

    /// Creates a [`Gsm7BitAlphabet`] from national language indicators.
    ///
    /// `None` selects the default table.
    ///
    /// Returns `None` if a requested table is not supported.
    pub const fn from_language_indicators(
        standard_national_language_indicator: Option<NationalLanguageIndicator>,
        extended_national_language_indicator: Option<NationalLanguageIndicator>,
    ) -> Option<Self> {
        use NationalLanguageIndicator::{Spanish, Turkish, Urdu};

        // Locking shift table
        let standard = match standard_national_language_indicator {
            None => Gsm7BitDefaultAlphabet::standard(),
            Some(Turkish) => Gsm7BitTurkishAlphabet::standard(),
            Some(Urdu) => Gsm7BitUrduAlphabet::standard(),
            _ => return None,
        };

        // Single shift table
        let extended = match extended_national_language_indicator {
            None => Gsm7BitDefaultAlphabet::extended(),
            Some(Spanish) => Gsm7BitSpanishAlphabet::extended(),
            Some(Turkish) => Gsm7BitTurkishAlphabet::extended(),
            Some(Urdu) => Gsm7BitUrduAlphabet::extended(),
            _ => return None,
        };

        Some(
            match (
                standard_national_language_indicator,
                extended_national_language_indicator,
            ) {
                (None, None) => Self::default(),
                (None, Some(Spanish)) => Self::spanish(),
                (Some(Turkish), Some(Turkish)) => Self::turkish(),
                (Some(Urdu), Some(Urdu)) => Self::urdu(),
                _ => Self::custom(
                    standard,
                    extended,
                    standard_national_language_indicator,
                    extended_national_language_indicator,
                ),
            },
        )
    }

    /// Returns the standard GSM 7-bit character set.
    pub const fn standard(&self) -> &'static [(char, u8)] {
        match self {
            Self::Default(_) => Gsm7BitDefaultAlphabet::standard(),
            Self::Spanish(_) => Gsm7BitSpanishAlphabet::standard(),
            Self::Turkish(_) => Gsm7BitTurkishAlphabet::standard(),
            Self::Urdu(_) => Gsm7BitUrduAlphabet::standard(),
            Self::Custom(alphabet) => alphabet.standard(),
        }
    }

    /// Returns the extended GSM 7-bit character set.
    pub const fn extended(&self) -> &'static [(char, u8)] {
        match self {
            Self::Default(_) => Gsm7BitDefaultAlphabet::extended(),
            Self::Spanish(_) => Gsm7BitSpanishAlphabet::extended(),
            Self::Turkish(_) => Gsm7BitTurkishAlphabet::extended(),
            Self::Urdu(_) => Gsm7BitUrduAlphabet::extended(),
            Self::Custom(alphabet) => alphabet.extended(),
        }
    }

    /// Returns the standard [`NationalLanguageIndicator`].
    pub const fn standard_national_language_indicator(&self) -> Option<NationalLanguageIndicator> {
        match self {
            Self::Default(_) => Gsm7BitDefaultAlphabet::standard_national_language_indicator(),
            Self::Spanish(_) => Gsm7BitSpanishAlphabet::standard_national_language_indicator(),
            Self::Turkish(_) => Gsm7BitTurkishAlphabet::standard_national_language_indicator(),
            Self::Urdu(_) => Gsm7BitUrduAlphabet::standard_national_language_indicator(),
            Self::Custom(alphabet) => alphabet.standard_national_language_indicator(),
        }
    }

    /// Returns the extended [`NationalLanguageIndicator`].
    pub const fn extended_national_language_indicator(&self) -> Option<NationalLanguageIndicator> {
        match self {
            Self::Default(_) => Gsm7BitDefaultAlphabet::extended_national_language_indicator(),
            Self::Spanish(_) => Gsm7BitSpanishAlphabet::extended_national_language_indicator(),
            Self::Turkish(_) => Gsm7BitTurkishAlphabet::extended_national_language_indicator(),
            Self::Urdu(_) => Gsm7BitUrduAlphabet::extended_national_language_indicator(),
            Self::Custom(alphabet) => alphabet.extended_national_language_indicator(),
        }
    }

    /// Encodes the given character into a GSM 7-bit encoded byte using the standard character set.   
    pub const fn encode_standard(&self, ch: char) -> Option<u8> {
        match self {
            Self::Default(alphabet) => alphabet.encode_standard(ch),
            Self::Spanish(alphabet) => alphabet.encode_standard(ch),
            Self::Turkish(alphabet) => alphabet.encode_standard(ch),
            Self::Urdu(alphabet) => alphabet.encode_standard(ch),
            Self::Custom(alphabet) => alphabet.encode_standard(ch),
        }
    }

    /// Encodes the given character into a GSM 7-bit encoded byte using the extended character set.
    pub const fn encode_extended(&self, ch: char) -> Option<u8> {
        match self {
            Self::Default(alphabet) => alphabet.encode_extended(ch),
            Self::Spanish(alphabet) => alphabet.encode_extended(ch),
            Self::Turkish(alphabet) => alphabet.encode_extended(ch),
            Self::Urdu(alphabet) => alphabet.encode_extended(ch),
            Self::Custom(alphabet) => alphabet.encode_extended(ch),
        }
    }

    /// Decodes the given GSM 7-bit encoded byte into a character.
    ///
    /// # Returns
    ///
    /// - `Some(char)` if the byte is found in the GSM 7-bit tables.
    /// - `None` if the byte is not found.
    pub const fn decode(&self, encoded: Encoded) -> Option<char> {
        match self {
            Self::Default(alphabet) => alphabet.decode(encoded),
            Self::Spanish(alphabet) => alphabet.decode(encoded),
            Self::Turkish(alphabet) => alphabet.decode(encoded),
            Self::Urdu(alphabet) => alphabet.decode(encoded),
            Self::Custom(alphabet) => alphabet.decode(encoded),
        }
    }

    /// Encodes the given message into a vector of GSM 7-bit encoded bytes.
    ///
    /// # Errors
    ///
    /// - Returns `Err(char)` if a character in the message cannot be encoded.
    #[cfg(any(test, feature = "alloc"))]
    #[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
    pub(crate) fn encode_to_vec(
        standard: &Self,
        extended: &Self,
        message: &str,
    ) -> Result<alloc::vec::Vec<u8>, char> {
        // We double the amount of `bytes` we have in the worst case.
        //
        // If the amount of `bytes` is equals to the amount of `chars`
        //      (str = `[[[`, chars = [`[`, `[`, `[`] bytes = `[[[`)
        //      => we have 6 bytes of space, which is enough for standard/extended chars.
        //
        // If the amount of `bytes` is more than the amount of `chars`
        //      (str = `Ä`, , chars = [`Ä`], bytes = [195, 132])
        //      => we have 4 bytes of space, which is enough for standard/extended chars.
        let mut encoded = alloc::vec::Vec::with_capacity(message.len() * 2);

        for ch in message.chars() {
            match standard.encode_standard(ch) {
                Some(byte) => encoded.push(byte),
                None => match extended.encode_extended(ch) {
                    Some(byte) => {
                        encoded.push(ESCAPE_CHARACTER);
                        encoded.push(byte);
                    }
                    None => return Err(ch),
                },
            }
        }

        encoded.truncate(encoded.len());

        Ok(encoded)
    }
}

/// Encoded GSM 7-bit character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoded {
    /// Standard GSM 7-bit character.
    Standard(u8),
    /// Extended GSM 7-bit character.
    ///
    /// Requires the escape character `0x1B` ([`ESCAPE_CHARACTER`]) before the value.
    Extended(u8),
}
