//! Run with
//!
//! ```not_rust
//! cargo run -p rusmpp-extra --example submit_sm_multipart_decode --features="alloc"
//! ```

use std::collections::HashMap;

use itertools::Itertools;
use rusmpp_core::{
    encode::Length, pdus::owned::SubmitSm, udhs::owned::UdhDecodeError, values::DataCoding,
};
use rusmpp_extra::{
    encoding::{
        gsm7bit::{Gsm7BitDecodeError, Gsm7BitPackedDecoder, Gsm7BitUnpackedDecoder},
        latin1::{Latin1DecodeError, Latin1Decoder},
        owned::Decoder,
        ucs2::{Ucs2DecodeError, Ucs2Decoder},
    },
    sar::SarSegment,
    short_message::owned::SmExt,
};

// TODO: show to use the language indicators to decode the gsm7 messages.

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // c-spell: disable
    let gsm7bit_message = r##"Hello world!

@£$¥èéùìòÇØøÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !"#¤%&'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà

^{}\[~]|€Hello world!

@£$¥èéùìòÇØøÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !"#¤%&'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà

^{}\[~]|€"##;

    let ucs2_message = "Hello world! Hello world! Hello world! Hello world! Hello world! Hello world! Hello world! Hello world! Hello world! Hello world! Hello world!";

    let latin1_message = "Hello Latin1!";

    let unsupported_data_coding_message =
        "Hello world! This message has an unsupported data coding";
    // c-spell: enable

    // Normally we do not have to set the data coding manually, the multipart builder will set it for us,
    // but we are setting them here explicitly to differentiate between `GSM 7 bit unpacked` and `GSM 7 bit packed`,
    // since both of them would set the data codding to `DataCoding::McSpecific` by default.
    // `DataCoding::Other(0b1111111)` is just a made up value for `GSM 7 bit packed`.
    let gsm7bit_unpacked_data_coding = DataCoding::McSpecific;
    let gsm7bit_packed_data_coding = DataCoding::Other(0b1111111);
    let latin1_data_coding = DataCoding::Latin1;
    let ucs2_data_coding = DataCoding::Ucs2;
    let unsupported_data_coding = DataCoding::Cyrillic;

    let gsm7bit_unpacked_udh_multipart = SubmitSm::builder()
        .build()
        .short_message_builder()
        .gsm7bit_unpacked()
        .udh_multipart()
        .reference_u8(1)
        .build(gsm7bit_message)?
        .into_iter()
        .map(|sm| sm.with_data_coding(gsm7bit_unpacked_data_coding));

    let gsm7bit_unpacked_single = SubmitSm::builder()
        .build()
        .short_message_builder()
        .gsm7bit_unpacked()
        .udh_multipart()
        .reference_u8(2)
        .build("Hi, I am single. Are you? O_O")?
        .into_iter()
        .map(|sm| sm.with_data_coding(gsm7bit_unpacked_data_coding));

    let gsm7bit_packed_udh_multipart = SubmitSm::builder()
        .build()
        .short_message_builder()
        .gsm7bit_packed()
        .udh_multipart()
        .reference_u16(3)
        .build(gsm7bit_message)?
        .into_iter()
        .map(|sm| sm.with_data_coding(gsm7bit_packed_data_coding));

    let ucs2_sar_multipart = SubmitSm::builder()
        .build()
        .short_message_builder()
        .ucs2()
        .sar_multipart()
        .reference(4)
        .build(ucs2_message)?
        .into_iter()
        .map(|sm| sm.with_data_coding(ucs2_data_coding));

    let latin1_single = SubmitSm::builder()
        .build()
        .short_message_builder()
        .latin1()
        .sar_multipart()
        .reference(5)
        .build(latin1_message)?
        .into_iter()
        .map(|sm| sm.with_data_coding(latin1_data_coding));

    let unsupported_data_coding_single = SubmitSm::builder()
        .build()
        .short_message_builder()
        .gsm7bit_unpacked()
        .udh_multipart()
        .reference_u8(5)
        .build(unsupported_data_coding_message)?
        .into_iter()
        .map(|sm| sm.with_data_coding(unsupported_data_coding));

    // Interleave the messages to simulate receiving parts of different messages mixed together.
    let messages = gsm7bit_unpacked_udh_multipart
        .into_iter()
        .interleave(gsm7bit_packed_udh_multipart)
        .interleave(gsm7bit_unpacked_single)
        .interleave(ucs2_sar_multipart)
        .interleave(latin1_single)
        .interleave(unsupported_data_coding_single);

    fn decoder(data_coding: DataCoding) -> Option<SupportedDecoder> {
        match data_coding {
            DataCoding::McSpecific => Some(SupportedDecoder::Gsm7BitUnpacked(
                Gsm7BitUnpackedDecoder::new(),
            )),
            DataCoding::Other(0b1111111) => {
                Some(SupportedDecoder::Gsm7BitPacked(Gsm7BitPackedDecoder::new()))
            }
            DataCoding::Ucs2 => Some(SupportedDecoder::Ucs2(Ucs2Decoder::new())),
            DataCoding::Latin1 => Some(SupportedDecoder::Latin1(Latin1Decoder::new())),
            _ => None,
        }
    }

    let mut state: HashMap<u16, SupportedDecoder> = HashMap::new();

    for sm in messages {
        let Some(mut decoder) = decoder(sm.data_coding) else {
            println!("Unsupported data coding: {:?}", sm.data_coding);

            println!();
            println!("--------------------------------");
            println!();

            continue;
        };

        // Multipart information from the SAR TLVs
        let from_sar = sm
            .sar_segment()
            .transpose()?
            .map(|sar| {
                let (udh, bytes) = match sm.udh().transpose()? {
                    Some((udh, bytes)) => (Some(udh), bytes),
                    None => (None, sm.message_payload_or_short_message()),
                };

                Ok::<_, UdhDecodeError>((Segment::from(sar), udh, bytes))
            })
            .transpose()?;

        // Multipart information from the UDH
        let from_udh = sm.udh().transpose()?.and_then(|(udh, bytes)| {
            let segment = udh.concatenated_short_message().map(Segment::from)?;
            Some((segment, Some(udh), bytes))
        });

        match from_sar.or(from_udh) {
            Some((segment, udh, message)) => {
                let header_size = udh.map(|udh| udh.length()).unwrap_or_default();

                println!(
                    "Received multipart segment: data coding = {:?}, reference = {}, total_parts = {}, part_number = {}, header_size = {}, message_len = {}",
                    sm.data_coding,
                    segment.reference,
                    segment.total_parts,
                    segment.part_number,
                    header_size,
                    message.len()
                );

                if segment.is_first() {
                    state.insert(segment.reference, decoder);
                }

                if let Some(decoder) = state.get_mut(&segment.reference) {
                    decoder.feed(message, header_size)?;

                    println!(
                        "Decoded so far: data coding = {:?}, reference = {}, total_parts = {}, part_number = {}:",
                        sm.data_coding, segment.reference, segment.total_parts, segment.part_number,
                    );
                    println!("{}", decoder.peek());
                }

                if segment.is_last()
                    && let Some(decoder) = state.remove(&segment.reference)
                {
                    let decoded = decoder.finish()?;

                    println!(
                        "Decoded multipart message: data coding = {:?}, reference = {}, total_parts = {}, part_number = {}:",
                        sm.data_coding, segment.reference, segment.total_parts, segment.part_number
                    );
                    println!("{decoded}");
                }
            }
            None => {
                let (udh, message) = match sm.udh().transpose()? {
                    Some((udh, message)) => (Some(udh), message),
                    None => (None, sm.message_payload_or_short_message()),
                };

                let header_size = udh.map(|udh| udh.length()).unwrap_or_default();

                println!(
                    "Received single part message: data coding = {:?}, header_size = {}, message_len = {}",
                    sm.data_coding,
                    header_size,
                    message.len()
                );

                decoder.feed(message, header_size)?;

                let decoded = decoder.finish()?;

                println!(
                    "Decoded single part message: data coding = {:?}:",
                    sm.data_coding,
                );
                println!("{decoded}");
            }
        }

        println!();
        println!("--------------------------------");
        println!();
    }

    Ok(())
}

struct Segment {
    reference: u16,
    total_parts: u8,
    part_number: u8,
}

impl Segment {
    const fn is_first(&self) -> bool {
        self.part_number == 1
    }

    const fn is_last(&self) -> bool {
        self.part_number == self.total_parts
    }
}

impl From<rusmpp_core::udhs::values::ConcatenatedShortMessage> for Segment {
    fn from(value: rusmpp_core::udhs::values::ConcatenatedShortMessage) -> Self {
        Self {
            reference: value.reference(),
            total_parts: value.total_parts(),
            part_number: value.part_number(),
        }
    }
}

impl From<SarSegment> for Segment {
    fn from(value: SarSegment) -> Self {
        Self {
            reference: value.reference(),
            total_parts: value.total_parts(),
            part_number: value.part_number(),
        }
    }
}

/// A decoder that can handle multiple encoding types.
#[derive(Debug)]
enum SupportedDecoder {
    /// A decoder for GSM 7-bit unpacked encoding.
    Gsm7BitUnpacked(Gsm7BitUnpackedDecoder),
    /// A decoder for GSM 7-bit packed encoding.
    Gsm7BitPacked(Gsm7BitPackedDecoder),
    /// A decoder for UCS2 encoding.
    Ucs2(Ucs2Decoder),
    /// A decoder for Latin1 encoding.
    Latin1(Latin1Decoder),
}

/// Errors that can occur when decoding messages using a [`SupportedDecoder`].
#[derive(Debug, thiserror::Error)]
enum SupportedDecodeError {
    /// GSM 7-bit unpacked decoding error.
    #[error(transparent)]
    Gsm7BitUnpacked(Gsm7BitDecodeError),
    /// GSM 7-bit packed decoding error.
    #[error(transparent)]
    Gsm7BitPacked(Gsm7BitDecodeError),
    /// UCS2 decoding error.
    #[error(transparent)]
    Ucs2(Ucs2DecodeError),
    /// Latin1 decoding error.
    #[error(transparent)]
    Latin1(Latin1DecodeError),
}

impl Decoder for SupportedDecoder {
    type Error = SupportedDecodeError;

    fn feed(&mut self, input: &[u8], header_size: usize) -> Result<(), Self::Error> {
        match self {
            SupportedDecoder::Gsm7BitUnpacked(decoder) => decoder
                .feed(input, header_size)
                .map_err(SupportedDecodeError::Gsm7BitUnpacked),
            SupportedDecoder::Gsm7BitPacked(decoder) => decoder
                .feed(input, header_size)
                .map_err(SupportedDecodeError::Gsm7BitPacked),
            SupportedDecoder::Ucs2(decoder) => decoder
                .feed(input, header_size)
                .map_err(SupportedDecodeError::Ucs2),
            SupportedDecoder::Latin1(decoder) => decoder
                .feed(input, header_size)
                .map_err(SupportedDecodeError::Latin1),
        }
    }

    fn peek(&self) -> &str {
        match self {
            SupportedDecoder::Gsm7BitUnpacked(decoder) => decoder.peek(),
            SupportedDecoder::Gsm7BitPacked(decoder) => decoder.peek(),
            SupportedDecoder::Ucs2(decoder) => decoder.peek(),
            SupportedDecoder::Latin1(decoder) => decoder.peek(),
        }
    }

    fn finish(self) -> Result<String, Self::Error> {
        match self {
            SupportedDecoder::Gsm7BitUnpacked(decoder) => decoder
                .finish()
                .map_err(SupportedDecodeError::Gsm7BitUnpacked),
            SupportedDecoder::Gsm7BitPacked(decoder) => decoder
                .finish()
                .map_err(SupportedDecodeError::Gsm7BitPacked),
            SupportedDecoder::Ucs2(decoder) => decoder.finish().map_err(SupportedDecodeError::Ucs2),
            SupportedDecoder::Latin1(decoder) => {
                decoder.finish().map_err(SupportedDecodeError::Latin1)
            }
        }
    }
}
