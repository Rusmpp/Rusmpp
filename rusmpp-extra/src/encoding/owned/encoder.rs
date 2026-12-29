use rusmpp_core::{udhs::values::NationalLanguageIndicator, values::DataCoding};

/// A trait for encoding messages into byte vectors.
pub trait Encoder {
    /// The type of errors that can occur during encoding.
    type Error;

    /// Returns the [`DataCoding`] associated with this encoder.
    fn data_coding(&self) -> DataCoding;

    /// Encodes the given message into a vector of bytes.
    ///
    /// # Arguments
    ///
    /// * `message`: The message to encode.
    /// * `header_size`: The header size of the message.
    fn encode(
        &mut self,
        message: &str,
        header_size: usize,
    ) -> Result<alloc::vec::Vec<u8>, Self::Error>;

    /// Returns the National Language Single Shift.
    ///
    /// Only relevant for GSM 7-bit encoding.
    fn national_language_single_shift(&self) -> Option<NationalLanguageIndicator> {
        None
    }

    /// Returns the National Language Locking Shift.
    ///
    /// Only relevant for GSM 7-bit encoding.
    fn national_language_locking_shift(&self) -> Option<NationalLanguageIndicator> {
        None
    }
}
