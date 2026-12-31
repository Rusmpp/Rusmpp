//! Owned short message creation support.

use rusmpp_core::{
    decode::owned::DecodeWithLength,
    pdus::owned::{DeliverSm, SubmitMulti, SubmitSm},
    types::owned::OctetString,
    udhs::owned::{Udh, UdhDecodeError},
    values::{DataCoding, owned::MessagePayload},
};

mod short_message;
pub use short_message::{
    ShortMessageBuilder, ShortMessageSarMultipartBuilder, ShortMessageUdhMultipartBuilder,
};

use crate::{
    encoding::gsm7bit::Gsm7BitUnpackedEncoder,
    sar::{SarSegment, SarSegmentError},
};

impl crate::Sealed for SubmitSm {}
impl crate::Sealed for DeliverSm {}
impl crate::Sealed for SubmitMulti {}

/// An extension trait for [`Sm`].
pub trait SmExt: Sm + Sized {
    /// Creates a new [`ShortMessageBuilder`] with the default [`Gsm7BitUnpackedEncoder`] encoder.
    fn short_message_builder(self) -> ShortMessageBuilder<Self, Gsm7BitUnpackedEncoder> {
        ShortMessageBuilder::new_default(self)
    }

    /// Decodes the User Data Header [`Udh`] from the message content.
    ///
    /// The content is taken from the [`TlvValue::MessagePayload`](rusmpp_core::tlvs::owned::TlvValue::MessagePayload) TLV if present,
    /// and from the `short_message` field otherwise.
    ///
    /// # Returns
    ///
    /// - `None` if the [`Udh`] Indicator bit is not set
    ///   (see [`Sm::is_udh_indicator_set`]).
    /// - `Some(Ok((udh, data)))` if the [`Udh`] was decoded successfully, where
    ///   `data` is the content following the [`Udh`], taken from the same source
    ///   as the [`Udh`] itself.
    /// - `Some(Err(error))` if the [`Udh`] Indicator bit is set but the [`Udh`]
    ///   could not be decoded.
    ///
    /// # Errors
    ///
    /// The inner [`Result`] is a [`UdhDecodeError`] if the content does not
    /// start with a valid [`Udh`].
    ///
    /// # Note
    ///
    /// The returned data is raw bytes. It is not decoded according to the [`DataCoding`] of the PDU.
    fn udh(&self) -> Option<Result<(Udh, &[u8]), UdhDecodeError>> {
        self.is_udh_indicator_set().then(|| {
            let content: &[u8] = match self.message_payload() {
                Some(payload) => payload.as_ref(),
                None => self.short_message().as_ref(),
            };

            let mut slice = content;

            Udh::decode(&mut slice, content.len()).map(|(udh, size)| (udh, &content[size..]))
        })
    }

    // TODO: docs.
    fn sar_segment(&self) -> Option<Result<SarSegment, SarSegmentError>> {
        match (
            self.sar_msg_ref_num(),
            self.sar_segment_seqnum(),
            self.sar_total_segments(),
        ) {
            (Some(msg_ref_num), Some(segment_seqnum), Some(total_segments)) => {
                Some(SarSegment::new(msg_ref_num, total_segments, segment_seqnum))
            }
            _ => None,
        }
    }

    /// Returns the first value of [`TlvValue::MessagePayload`](rusmpp_core::tlvs::owned::TlvValue::MessagePayload) if present, if not returns the `short_message`.
    fn message_payload_or_short_message(&self) -> &[u8] {
        self.message_payload()
            .map(|bytes| bytes.as_ref())
            .unwrap_or_else(|| self.short_message().as_ref())
    }
}

impl<S: Sm + Sized> SmExt for S {}

/// A Trait representing `SMPP` Pdus that are involved with sending and receiving short messages.
pub trait Sm: crate::Sealed {
    /// Sets the UDH Indicator bit in the [`EsmClass::gsm_features`](rusmpp_core::values::EsmClass::gsm_features).
    fn with_udh_indicator(self) -> Self;

    /// Sets the [`DataCoding`].
    fn with_data_coding(self, data_coding: DataCoding) -> Self;

    /// Sets the [`TlvValue::SarMsgRefNum`](rusmpp_core::tlvs::owned::TlvValue::SarMsgRefNum) value, not replacing any existing value.
    fn with_sar_msg_ref_num(self, sar_msg_ref_num: u16) -> Self;

    /// Sets the [`TlvValue::SarSegmentSeqnum`](rusmpp_core::tlvs::owned::TlvValue::SarSegmentSeqnum) value, not replacing any existing value.
    fn with_sar_segment_seqnum(self, sar_segment_seqnum: u8) -> Self;

    /// Sets the [`TlvValue::SarTotalSegments`](rusmpp_core::tlvs::owned::TlvValue::SarTotalSegments) value, not replacing any existing value.
    fn with_sar_total_segments(self, sar_total_segments: u8) -> Self;

    /// Sets the `short_message` and `sm_length`.
    fn with_short_message(self, short_message: OctetString<0, 255>) -> Self;

    /// Sets the [`TlvValue::MessagePayload`](rusmpp_core::tlvs::owned::TlvValue::MessagePayload) value, not replacing any existing value.
    fn with_message_payload(self, message_payload: MessagePayload) -> Self;

    /// Checks wether the UDH Indicator bit is set in the GSM Features field of the [`EsmClass::gsm_features`](rusmpp_core::values::EsmClass::gsm_features).
    fn is_udh_indicator_set(&self) -> bool;

    /// Returns the first value of [`TlvValue::SarMsgRefNum`](rusmpp_core::tlvs::owned::TlvValue::SarMsgRefNum) if present.
    fn sar_msg_ref_num(&self) -> Option<u16>;

    /// Returns the first value of [`TlvValue::SarSegmentSeqnum`](rusmpp_core::tlvs::owned::TlvValue::SarSegmentSeqnum) if present.
    fn sar_segment_seqnum(&self) -> Option<u8>;

    /// Returns the first value of [`TlvValue::SarTotalSegments`](rusmpp_core::tlvs::owned::TlvValue::SarTotalSegments) if present.
    fn sar_total_segments(&self) -> Option<u8>;

    /// Returns the `short_message`.
    fn short_message(&self) -> &OctetString<0, 255>;

    /// Returns the first value of [`TlvValue::MessagePayload`](rusmpp_core::tlvs::owned::TlvValue::MessagePayload) if present.
    fn message_payload(&self) -> Option<&MessagePayload>;
}

impl Sm for SubmitSm {
    fn with_udh_indicator(self) -> Self {
        self.with_udh_indicator()
    }

    fn with_data_coding(self, data_coding: DataCoding) -> Self {
        self.with_data_coding(data_coding)
    }

    fn with_sar_msg_ref_num(self, sar_msg_ref_num: u16) -> Self {
        self.with_sar_msg_ref_num(sar_msg_ref_num)
    }

    fn with_sar_segment_seqnum(self, sar_segment_seqnum: u8) -> Self {
        self.with_sar_segment_seqnum(sar_segment_seqnum)
    }

    fn with_sar_total_segments(self, sar_total_segments: u8) -> Self {
        self.with_sar_total_segments(sar_total_segments)
    }

    fn with_short_message(self, short_message: OctetString<0, 255>) -> Self {
        self.with_short_message(short_message)
    }

    fn with_message_payload(self, message_payload: MessagePayload) -> Self {
        self.with_message_payload(message_payload)
    }

    fn is_udh_indicator_set(&self) -> bool {
        self.is_udh_indicator_set()
    }

    fn sar_msg_ref_num(&self) -> Option<u16> {
        self.sar_msg_ref_num()
    }

    fn sar_segment_seqnum(&self) -> Option<u8> {
        self.sar_segment_seqnum()
    }

    fn sar_total_segments(&self) -> Option<u8> {
        self.sar_total_segments()
    }

    fn short_message(&self) -> &OctetString<0, 255> {
        self.short_message()
    }

    fn message_payload(&self) -> Option<&MessagePayload> {
        self.message_payload()
    }
}

impl Sm for SubmitMulti {
    fn with_udh_indicator(self) -> Self {
        self.with_udh_indicator()
    }

    fn with_data_coding(self, data_coding: DataCoding) -> Self {
        self.with_data_coding(data_coding)
    }

    fn with_sar_msg_ref_num(self, sar_msg_ref_num: u16) -> Self {
        self.with_sar_msg_ref_num(sar_msg_ref_num)
    }

    fn with_sar_segment_seqnum(self, sar_segment_seqnum: u8) -> Self {
        self.with_sar_segment_seqnum(sar_segment_seqnum)
    }

    fn with_sar_total_segments(self, sar_total_segments: u8) -> Self {
        self.with_sar_total_segments(sar_total_segments)
    }

    fn with_short_message(self, short_message: OctetString<0, 255>) -> Self {
        self.with_short_message(short_message)
    }

    fn with_message_payload(self, message_payload: MessagePayload) -> Self {
        self.with_message_payload(message_payload)
    }

    fn is_udh_indicator_set(&self) -> bool {
        self.is_udh_indicator_set()
    }

    fn sar_msg_ref_num(&self) -> Option<u16> {
        self.sar_msg_ref_num()
    }

    fn sar_segment_seqnum(&self) -> Option<u8> {
        self.sar_segment_seqnum()
    }

    fn sar_total_segments(&self) -> Option<u8> {
        self.sar_total_segments()
    }

    fn short_message(&self) -> &OctetString<0, 255> {
        self.short_message()
    }

    fn message_payload(&self) -> Option<&MessagePayload> {
        self.message_payload()
    }
}

impl Sm for DeliverSm {
    fn with_udh_indicator(self) -> Self {
        self.with_udh_indicator()
    }

    fn with_data_coding(self, data_coding: DataCoding) -> Self {
        self.with_data_coding(data_coding)
    }

    fn with_sar_msg_ref_num(self, sar_msg_ref_num: u16) -> Self {
        self.with_sar_msg_ref_num(sar_msg_ref_num)
    }

    fn with_sar_segment_seqnum(self, sar_segment_seqnum: u8) -> Self {
        self.with_sar_segment_seqnum(sar_segment_seqnum)
    }

    fn with_sar_total_segments(self, sar_total_segments: u8) -> Self {
        self.with_sar_total_segments(sar_total_segments)
    }

    fn with_short_message(self, short_message: OctetString<0, 255>) -> Self {
        self.with_short_message(short_message)
    }

    fn with_message_payload(self, message_payload: MessagePayload) -> Self {
        self.with_message_payload(message_payload)
    }

    fn is_udh_indicator_set(&self) -> bool {
        self.is_udh_indicator_set()
    }

    fn sar_msg_ref_num(&self) -> Option<u16> {
        self.sar_msg_ref_num()
    }

    fn sar_segment_seqnum(&self) -> Option<u8> {
        self.sar_segment_seqnum()
    }

    fn sar_total_segments(&self) -> Option<u8> {
        self.sar_total_segments()
    }

    fn short_message(&self) -> &OctetString<0, 255> {
        self.short_message()
    }

    fn message_payload(&self) -> Option<&MessagePayload> {
        self.message_payload()
    }
}

#[cfg(test)]
mod tests;
