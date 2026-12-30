use alloc::vec;
use alloc::vec::Vec;

use bytes::{Bytes, BytesMut};
use rusmpp_core::{
    encode::{Length, owned::Encode},
    pdus::owned::SubmitSm,
    types::owned::OctetString,
    udhs::{
        owned::{Udh, UdhElement, UdhValue},
        values::{ConcatenatedShortMessage8Bit, ConcatenatedShortMessage16Bit},
    },
};

use crate::{
    concatenation::{
        MAX_PARTS, MIN_PARTS,
        owned::{Concatenation, Concatenator},
    },
    encoding::{
        gsm7bit::{Gsm7BitPackedEncoder, Gsm7BitUnpackedEncoder},
        latin1::Latin1Encoder,
        owned::Encoder,
        ucs2::Ucs2Encoder,
    },
    short_message::{EncodeError, MultipartError, owned::Sm},
};

// TODO: add support for encoding, and support for choosing where the message should be encoded into (short_message or message_payload) for both encoding and concatenation.

/// Builder for creating [`SubmitSm`](rusmpp_core::pdus::owned::SubmitSm), [`DeliverSm`](rusmpp_core::pdus::owned::DeliverSm) and [`SubmitMulti`](rusmpp_core::pdus::owned::SubmitMulti) messages.
///
/// Created using [`SmExt::short_message_builder`](super::SmExt::short_message_builder).
#[derive(Debug, Clone)]
pub struct ShortMessageBuilder<S, E> {
    max_short_message_size: usize,
    sm: S,
    encoder: E,
    udh: Option<Udh>,
}

impl<S> ShortMessageBuilder<S, Gsm7BitUnpackedEncoder> {
    /// Creates a new default [`ShortMessageBuilder`].
    pub(super) const fn new_default(sm: S) -> Self {
        Self {
            sm,
            max_short_message_size: SubmitSm::default_max_short_message_size(),
            encoder: Gsm7BitUnpackedEncoder::new(),
            udh: None,
        }
    }
}

impl<S, E> ShortMessageBuilder<S, E> {
    /// Overrides the default max short message size.
    ///
    /// See [`SubmitSm::default_max_short_message_size`].
    pub const fn max_short_message_size(mut self, size: usize) -> Self {
        self.max_short_message_size = size;
        self
    }

    /// Sets the User Data Header [`Udh`].
    pub fn udh(mut self, udh: Udh) -> Self {
        self.udh = Some(udh);
        self
    }

    /// Pushes a [`UdhElement`] to the existing [`Udh`].
    ///
    /// If the [`Udh`] is not set, an empty [`Udh`] is created.
    pub fn push_udh_element(mut self, element: UdhElement) -> Self {
        match self.udh {
            Some(ref mut udh) => udh.push_element(element),
            None => self.udh = Some(Udh::new(vec![element])),
        }

        self
    }

    /// Sets a custom encoder.
    pub fn encoder<U>(self, encoder: U) -> ShortMessageBuilder<S, U> {
        ShortMessageBuilder {
            max_short_message_size: self.max_short_message_size,
            sm: self.sm,
            udh: self.udh,
            encoder,
        }
    }

    /// Sets the [`Gsm7BitUnpackedEncoder`] encoder.
    pub fn gsm7bit_unpacked(self) -> ShortMessageBuilder<S, Gsm7BitUnpackedEncoder> {
        self.encoder(Gsm7BitUnpackedEncoder::new())
    }

    /// Sets the [`Gsm7BitPackedEncoder`] encoder.
    pub fn gsm7bit_packed(self) -> ShortMessageBuilder<S, Gsm7BitPackedEncoder> {
        self.encoder(Gsm7BitPackedEncoder::new())
    }

    /// Sets the [`Ucs2Encoder`] encoder.
    pub fn ucs2(self) -> ShortMessageBuilder<S, Ucs2Encoder> {
        self.encoder(Ucs2Encoder::new())
    }

    /// Sets the [`Latin1Encoder`] encoder.
    pub fn latin1(self) -> ShortMessageBuilder<S, Latin1Encoder> {
        self.encoder(Latin1Encoder::new())
    }

    /// Consumes the [`ShortMessageBuilder`] and creates a [`ShortMessageUdhMultipartBuilder`] for SAR multipart messages.
    pub fn udh_multipart(self) -> ShortMessageUdhMultipartBuilder<S, E> {
        ShortMessageUdhMultipartBuilder {
            builder: self,
            reference: UdhReferenceNumber::EightBit(0),
        }
    }

    /// Consumes the [`ShortMessageBuilder`] and creates a [`ShortMessageSarMultipartBuilder`] for UDH multipart messages.
    pub fn sar_multipart(self) -> ShortMessageSarMultipartBuilder<S, E> {
        ShortMessageSarMultipartBuilder {
            builder: self,
            reference: 0,
        }
    }
}

impl<S, E> ShortMessageBuilder<S, E> {
    /// Adds UDH elements for national language locking shift and single shift indicators if they exist in the encoder in [`Self::udh`] returning the updated [`Self::udh`].
    fn add_udh_alphabet_indicators(&self) -> Option<Udh>
    where
        E: Encoder,
    {
        let mut udh = self.udh.clone();

        if let Some(element) = self
            .encoder
            .national_language_locking_shift()
            .map(UdhValue::NationalLanguageLockingShift)
            .map(UdhElement::new)
        {
            match udh {
                Some(ref mut udh) => udh.push_element(element),
                None => udh = Some(Udh::new(vec![element])),
            }
        }

        if let Some(element) = self
            .encoder
            .national_language_single_shift()
            .map(UdhValue::NationalLanguageSingleShift)
            .map(UdhElement::new)
        {
            match udh {
                Some(ref mut udh) => udh.push_element(element),
                None => udh = Some(Udh::new(vec![element])),
            }
        }

        udh
    }

    pub fn encode(mut self, short_message: &str) -> Result<S, EncodeError<<E as Encoder>::Error>>
    where
        S: Sm,
        E: Encoder,
    {
        let udh = self.add_udh_alphabet_indicators();
        let header_length = udh.as_ref().map(|udh| udh.length()).unwrap_or(0);

        let encoded = self
            .encoder
            .encode(short_message, header_length)
            .map_err(EncodeError::encode)?;

        let data_coding = self.encoder.data_coding();

        match udh {
            Some(udh) => {
                let mut udh_bytes = BytesMut::with_capacity(udh.length());

                udh.encode(&mut udh_bytes);

                let mut payload = Vec::with_capacity(udh.length() + encoded.len());

                payload.extend_from_slice(&udh_bytes);
                payload.extend_from_slice(&encoded);

                let short_message = OctetString::from_vec(payload)?;

                let sm = self
                    .sm
                    .with_udh_indicator()
                    .with_short_message(short_message)
                    .with_data_coding(data_coding);

                Ok(sm)
            }
            None => {
                let short_message = OctetString::from_vec(encoded)?;

                let sm = self
                    .sm
                    .with_short_message(short_message)
                    .with_data_coding(data_coding);

                Ok(sm)
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum UdhReferenceNumber {
    EightBit(u8),
    SixteenBit(u16),
}

impl UdhReferenceNumber {
    /// Returns the length of the concatenation UDH element for this reference number type.
    ///
    /// - Eight bit reference numbers have a length of 5 bytes.
    /// - Sixteen bit reference numbers have a length of 6 bytes.
    ///
    /// See [`ConcatenatedShortMessage8Bit`] and [`ConcatenatedShortMessage16Bit`] for more information.
    const fn concatenation_udh_element_length(&self) -> usize {
        match self {
            UdhReferenceNumber::EightBit(_) => 5,
            UdhReferenceNumber::SixteenBit(_) => 6,
        }
    }

    fn concatenated_short_message_udh_element_unchecked(
        self,
        total_parts: u8,
        part_number: u8,
    ) -> UdhElement {
        match self {
            UdhReferenceNumber::EightBit(reference) => UdhElement::new(
                ConcatenatedShortMessage8Bit::new_unchecked(reference, total_parts, part_number),
            ),
            UdhReferenceNumber::SixteenBit(reference) => UdhElement::new(
                ConcatenatedShortMessage16Bit::new_unchecked(reference, total_parts, part_number),
            ),
        }
    }
}

/// Builder for creating UDH multipart [`SubmitSm`](rusmpp_core::pdus::owned::SubmitSm), [`DeliverSm`](rusmpp_core::pdus::owned::DeliverSm) and [`SubmitMulti`](rusmpp_core::pdus::owned::SubmitMulti) messages.
///
/// Created using [`ShortMessageBuilder::udh_multipart`].
#[derive(Debug, Clone)]
pub struct ShortMessageUdhMultipartBuilder<S, E> {
    builder: ShortMessageBuilder<S, E>,
    reference: UdhReferenceNumber,
}

impl<S: Sm + Clone, E> ShortMessageUdhMultipartBuilder<S, E> {
    /// Sets the reference number for the concatenated short message as [`u8`].
    pub const fn reference_u8(mut self, reference: u8) -> Self {
        self.reference = UdhReferenceNumber::EightBit(reference);
        self
    }

    /// Sets the reference number for the concatenated short message as [`u16`].
    pub const fn reference_u16(mut self, reference: u16) -> Self {
        self.reference = UdhReferenceNumber::SixteenBit(reference);
        self
    }

    /// Consumes the [`ShortMessageUdhMultipartBuilder`] and creates the concatenated messages.
    ///
    /// # Notes
    ///
    /// - [`EsmClass::gsm_features`](rusmpp_core::values::EsmClass::gsm_features) will be updated with UDH indicator if the UDH is set.
    /// - [`DataCoding`](rusmpp_core::values::DataCoding) will be overridden by encoder's [`DataCoding`](rusmpp_core::values::DataCoding).
    /// - `short_message` will be overridden by `short_message` of the builder.
    pub fn build(
        mut self,
        short_message: &str,
    ) -> Result<Vec<S>, MultipartError<<E as Concatenator>::Error>>
    where
        E: Concatenator,
    {
        let udh = self.builder.add_udh_alphabet_indicators();

        // This is used if the encoder wants to concatenate the message.
        let concatenation_udh_element_length = self.reference.concatenation_udh_element_length();

        // This is the header length of the message if it is not multipart. (i.e., the length of the udh if it exists, or 0 if it does not exist)
        let header_length = udh.as_ref().map(|udh| udh.length()).unwrap_or(0);

        // XXX: This is the header length of a single part of the message if it is multipart. (i.e., the length of the udh if it exists, or 1 if it does not exist) + the length of the concatenation udh element.
        // 1 is assumed because when we add the concatenation udh element, we will have to add a new udh with a length field of 1 byte. (the length field is the first byte of the udh)
        let part_header_length =
            udh.as_ref().map(|udh| udh.length()).unwrap_or(1) + concatenation_udh_element_length;

        let concatenation = self
            .builder
            .encoder
            .concatenate(
                short_message,
                self.builder.max_short_message_size,
                header_length,
                part_header_length,
            )
            .map_err(MultipartError::concatenation)?;

        let data_coding = self.builder.encoder.data_coding();

        match concatenation {
            Concatenation::Single(bytes) => match udh {
                Some(udh) => {
                    let mut udh_bytes = BytesMut::with_capacity(udh.length());

                    udh.encode(&mut udh_bytes);

                    let mut payload = Vec::with_capacity(udh.length() + bytes.len());

                    payload.extend_from_slice(&udh_bytes);
                    payload.extend_from_slice(&bytes);

                    let short_message = OctetString::from_vec(payload)?;

                    let sm = self
                        .builder
                        .sm
                        .with_udh_indicator()
                        .with_short_message(short_message)
                        .with_data_coding(data_coding);

                    Ok(alloc::vec![sm])
                }
                None => {
                    let short_message = OctetString::from_vec(bytes)?;

                    let sm = self
                        .builder
                        .sm
                        .with_short_message(short_message)
                        .with_data_coding(data_coding);

                    Ok(alloc::vec![sm])
                }
            },
            Concatenation::Concatenated(parts) => {
                if parts.len() < MIN_PARTS {
                    return Err(MultipartError::min_part_count(parts.len()));
                }

                if parts.len() > MAX_PARTS {
                    return Err(MultipartError::max_parts_count(parts.len()));
                }

                let total_parts = parts.len() as u8;

                parts
                    .into_iter()
                    .enumerate()
                    .map(|(index, part)| {
                        let concatenation_udh_element = self
                            .reference
                            /*
                               Correctness:
                               - total_parts is at least 2 due to the earlier check.
                               - total_parts is at most 255 due to the earlier check.
                               - part_number (index + 1) is at least 1.
                               - part_number (index + 1) is at most total_parts due to the earlier check.
                            */
                            .concatenated_short_message_udh_element_unchecked(
                                total_parts,
                                index as u8 + 1,
                            );

                        let mut udh = udh.clone().unwrap_or_default();

                        udh.push_element(concatenation_udh_element);

                        let mut udh_bytes = BytesMut::with_capacity(udh.length());

                        udh.encode(&mut udh_bytes);

                        let mut payload = Vec::with_capacity(udh.length() + part.len());

                        payload.extend_from_slice(&udh_bytes);
                        payload.extend_from_slice(&part);

                        let short_message = OctetString::from_vec(payload)?;

                        let sm = self
                            .builder
                            .sm
                            .clone()
                            .with_udh_indicator()
                            .with_short_message(short_message)
                            .with_data_coding(data_coding);

                        Ok(sm)
                    })
                    .collect()
            }
        }
    }
}

/// Builder for creating SAR multipart [`SubmitSm`](rusmpp_core::pdus::owned::SubmitSm), [`DeliverSm`](rusmpp_core::pdus::owned::DeliverSm) and [`SubmitMulti`](rusmpp_core::pdus::owned::SubmitMulti) messages.
///
/// Created using [`ShortMessageBuilder::sar_multipart`].
#[derive(Debug, Clone)]
pub struct ShortMessageSarMultipartBuilder<S, E> {
    builder: ShortMessageBuilder<S, E>,
    reference: u16,
}

impl<S: Sm + Clone, E> ShortMessageSarMultipartBuilder<S, E> {
    /// Sets the reference number for the concatenated short message.
    pub const fn reference(mut self, reference: u16) -> Self {
        self.reference = reference;
        self
    }

    /// Consumes the [`ShortMessageSarMultipartBuilder`] and creates the concatenated messages.
    ///
    /// # Notes
    ///
    /// - [`EsmClass::gsm_features`](rusmpp_core::values::EsmClass::gsm_features) will be updated with UDH indicator if the UDH is set.
    /// - [`DataCoding`](rusmpp_core::values::DataCoding) will be overridden by encoder's [`DataCoding`](rusmpp_core::values::DataCoding).
    /// - `short_message` will be overridden by `short_message` of the builder.
    pub fn build(
        mut self,
        short_message: &str,
    ) -> Result<Vec<S>, MultipartError<<E as Concatenator>::Error>>
    where
        E: Concatenator,
    {
        let udh = self.builder.add_udh_alphabet_indicators();

        // This is the header length of the message if it multipart or not.
        let header_length = udh.as_ref().map(|udh| udh.length()).unwrap_or(0);
        let part_header_length = header_length;

        let concatenation = self
            .builder
            .encoder
            .concatenate(
                short_message,
                self.builder.max_short_message_size,
                header_length,
                part_header_length,
            )
            .map_err(MultipartError::concatenation)?;

        let data_coding = self.builder.encoder.data_coding();

        match concatenation {
            Concatenation::Single(bytes) => match udh {
                Some(udh) => {
                    let mut udh_bytes = BytesMut::with_capacity(udh.length());

                    udh.encode(&mut udh_bytes);

                    let mut payload = Vec::with_capacity(udh.length() + bytes.len());

                    payload.extend_from_slice(&udh_bytes);
                    payload.extend_from_slice(&bytes);

                    let short_message = OctetString::from_vec(payload)?;

                    let sm = self
                        .builder
                        .sm
                        .with_udh_indicator()
                        .with_short_message(short_message)
                        .with_data_coding(data_coding);

                    Ok(alloc::vec![sm])
                }
                None => {
                    let short_message = OctetString::from_vec(bytes)?;

                    let sm = self
                        .builder
                        .sm
                        .with_short_message(short_message)
                        .with_data_coding(data_coding);

                    Ok(alloc::vec![sm])
                }
            },
            Concatenation::Concatenated(parts) => {
                if parts.len() < MIN_PARTS {
                    return Err(MultipartError::min_part_count(parts.len()));
                }

                if parts.len() > MAX_PARTS {
                    return Err(MultipartError::max_parts_count(parts.len()));
                }

                let sar_total_segments = parts.len() as u8;

                parts
                    .into_iter()
                    .enumerate()
                    .map(|(index, part)| {
                        let sar_segment_seqnum = index as u8 + 1;

                        let sm = match udh.clone() {
                            Some(udh) => {
                                let mut udh_bytes = BytesMut::with_capacity(udh.length());

                                udh.encode(&mut udh_bytes);

                                let mut payload = Vec::with_capacity(udh.length() + part.len());

                                payload.extend_from_slice(&udh_bytes);
                                payload.extend_from_slice(&part);

                                let short_message = OctetString::from_vec(payload)?;

                                self.builder
                                    .sm
                                    .clone()
                                    .with_udh_indicator()
                                    .with_short_message(short_message)
                                    .with_data_coding(data_coding)
                                    .with_sar_msg_ref_num(self.reference)
                                    .with_sar_total_segments(sar_total_segments)
                                    .with_sar_segment_seqnum(sar_segment_seqnum)
                            }
                            None => {
                                let short_message = OctetString::from_vec(part)?;

                                self.builder
                                    .sm
                                    .clone()
                                    .with_short_message(short_message)
                                    .with_data_coding(data_coding)
                                    .with_sar_msg_ref_num(self.reference)
                                    .with_sar_total_segments(sar_total_segments)
                                    .with_sar_segment_seqnum(sar_segment_seqnum)
                            }
                        };

                        Ok(sm)
                    })
                    .collect()
            }
        }
    }
}

fn merge(udh: Udh, payload: Vec<u8>) -> Bytes {
    let mut bytes = BytesMut::with_capacity(udh.length() + payload.len());

    udh.encode(&mut bytes);

    bytes.extend_from_slice(&payload);

    bytes.freeze()
}
