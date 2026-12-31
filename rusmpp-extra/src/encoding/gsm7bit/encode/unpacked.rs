use rusmpp_core::{udhs::values::NationalLanguageIndicator, values::DataCoding};

use crate::encoding::gsm7bit::alphabet::Gsm7BitAlphabet;

/// GSM 7-bit unpacked encoder.
#[non_exhaustive]
#[derive(Debug)]
pub struct Gsm7BitUnpackedEncoder {
    /// The GSM 7-bit alphabet to use for standard encoding.
    standard_alphabet: Gsm7BitAlphabet,
    /// The GSM 7-bit alphabet to use for extended encoding.
    extended_alphabet: Gsm7BitAlphabet,
    /// Whether to allow splitting extended characters across message parts.
    allow_split_extended_character: bool,
}

impl Default for Gsm7BitUnpackedEncoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Gsm7BitUnpackedEncoder {
    /// Creates a new [`Gsm7BitUnpackedEncoder`] with [`Gsm7BitAlphabet::Default`].
    ///
    /// # Defaults
    ///
    /// - `standard_alphabet`: [`Gsm7BitAlphabet::Default`]
    /// - `extended_alphabet`: [`Gsm7BitAlphabet::Default`]
    /// - `allow_split_extended_character`: `false`
    pub const fn new() -> Self {
        Self {
            standard_alphabet: Gsm7BitAlphabet::default(),
            extended_alphabet: Gsm7BitAlphabet::default(),
            allow_split_extended_character: false,
        }
    }

    /// Creates a [`Gsm7BitUnpackedEncoder`] from national language indicators.
    ///
    /// Returns `None` if a requested table is not supported.
    ///
    /// Uses [`Gsm7BitUnpackedEncoder::new`] to create the [`Gsm7BitUnpackedEncoder`].
    pub const fn from_language_indicators(
        standard_national_language_indicator: Option<NationalLanguageIndicator>,
        extended_national_language_indicator: Option<NationalLanguageIndicator>,
    ) -> Option<Self> {
        match Gsm7BitAlphabet::from_language_indicators(
            standard_national_language_indicator,
            extended_national_language_indicator,
        ) {
            Some(alphabet) => Some(Self::new().with_alphabet(alphabet)),
            None => None,
        }
    }

    /// Sets both the standard and extended [`Gsm7BitAlphabet`] for the encoder.
    pub const fn with_alphabet(mut self, alphabet: Gsm7BitAlphabet) -> Self {
        self.standard_alphabet = alphabet;
        self.extended_alphabet = alphabet;
        self
    }

    /// Sets the standard [`Gsm7BitAlphabet`] for the encoder.
    pub const fn with_standard_alphabet(mut self, alphabet: Gsm7BitAlphabet) -> Self {
        self.standard_alphabet = alphabet;
        self
    }

    /// Sets the extended [`Gsm7BitAlphabet`] for the encoder.
    pub const fn with_extended_alphabet(mut self, alphabet: Gsm7BitAlphabet) -> Self {
        self.extended_alphabet = alphabet;
        self
    }

    /// Returns whether splitting extended characters is allowed.
    pub const fn allow_split_extended_character(&self) -> bool {
        self.allow_split_extended_character
    }

    /// Sets whether to allow splitting extended characters across message parts.
    pub const fn with_allow_split_extended_character(mut self, allow: bool) -> Self {
        self.allow_split_extended_character = allow;
        self
    }

    /// Returns the associated standard [`Gsm7BitAlphabet`].
    pub const fn standard_alphabet(&self) -> &Gsm7BitAlphabet {
        &self.standard_alphabet
    }

    /// Returns the associated extended [`Gsm7BitAlphabet`].
    pub const fn extended_alphabet(&self) -> &Gsm7BitAlphabet {
        &self.extended_alphabet
    }

    /// Returns the National Language Single Shift.
    pub const fn national_language_single_shift(&self) -> Option<NationalLanguageIndicator> {
        self.extended_alphabet
            .extended_national_language_indicator()
    }

    /// Returns the National Language Locking Shift.
    pub const fn national_language_locking_shift(&self) -> Option<NationalLanguageIndicator> {
        self.standard_alphabet
            .standard_national_language_indicator()
    }

    /// Returns the associated [`DataCoding`].
    pub const fn data_coding(&self) -> DataCoding {
        DataCoding::McSpecific
    }
}

#[cfg(any(test, feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
mod impl_owned {
    use alloc::vec::Vec;

    use crate::{
        concatenation::{
            MAX_PARTS,
            owned::{Concatenation, Concatenator},
        },
        encoding::{
            gsm7bit::{
                alphabet::ESCAPE_CHARACTER,
                errors::{Gsm7BitConcatenateError, Gsm7BitEncodeError},
            },
            owned::Encoder,
        },
    };

    use super::*;

    impl Gsm7BitUnpackedEncoder {
        /// Encodes the given message into a vector of bytes.
        pub fn encode_to_vec(&self, input: &str) -> Result<Vec<u8>, Gsm7BitEncodeError> {
            Gsm7BitAlphabet::encode_to_vec(&self.standard_alphabet, &self.extended_alphabet, input)
                .map_err(Gsm7BitEncodeError::InvalidCharacter)
        }
    }

    impl Encoder for Gsm7BitUnpackedEncoder {
        type Error = Gsm7BitEncodeError;

        fn data_coding(&self) -> DataCoding {
            self.data_coding()
        }

        fn encode(&mut self, message: &str, _header_size: usize) -> Result<Vec<u8>, Self::Error> {
            self.encode_to_vec(message)
        }

        fn national_language_locking_shift(&self) -> Option<NationalLanguageIndicator> {
            self.national_language_locking_shift()
        }

        fn national_language_single_shift(&self) -> Option<NationalLanguageIndicator> {
            self.national_language_single_shift()
        }
    }

    impl Concatenator for Gsm7BitUnpackedEncoder {
        type Error = Gsm7BitConcatenateError;

        fn concatenate(
            &mut self,
            message: &str,
            max_message_size: usize,
            header_size: usize,
            part_header_size: usize,
        ) -> Result<Concatenation, <Self as Concatenator>::Error> {
            let encoded = self.encode_to_vec(message)?;

            let total = encoded.len();

            if total <= max_message_size.saturating_sub(header_size) {
                return Ok(Concatenation::single(encoded));
            }

            let part_payload_size = max_message_size.saturating_sub(part_header_size);

            if part_payload_size == 0 {
                return Err(Gsm7BitConcatenateError::PartCapacityExceeded);
            }

            let mut parts: Vec<Vec<u8>> = Vec::new();
            let mut i = 0;

            while i < total {
                let mut end = (i + part_payload_size).min(total);

                // avoid splitting extended characters unless allow_split_extended_character == true
                if !self.allow_split_extended_character {
                    // If not last part AND the last byte of this part is 0x1B,
                    // we must shrink the part to avoid splitting ESC + next byte.
                    if end < total && encoded[end - 1] == ESCAPE_CHARACTER {
                        end -= 1;

                        // If shrinking removed the entire part -> impossible
                        if end == i {
                            return Err(Gsm7BitConcatenateError::InvalidBoundary);
                        }
                    }
                }

                parts.push(encoded[i..end].to_vec());

                i = end;
            }

            if parts.len() > MAX_PARTS {
                return Err(Gsm7BitConcatenateError::parts_count_exceeded(parts.len()));
            }

            Ok(Concatenation::concatenated(parts))
        }
    }
}
