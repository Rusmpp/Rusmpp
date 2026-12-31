//! Run with
//!
//! ```not_rust
//! cargo run -p rusmpp-extra --example submit_sm_gsm_languages --features="alloc"
//! ```

use rusmpp_core::{encode::Length, pdus::owned::SubmitSm};
use rusmpp_extra::{
    encoding::{
        gsm7bit::{Gsm7BitAlphabet, Gsm7BitUnpackedDecoder, Gsm7BitUnpackedEncoder},
        owned::Decoder,
    },
    short_message::owned::SmExt,
};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // c-spell: disable
    let default_message = r"Hello world! @£$¥èéùìòÇØøÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ ^{}\[~]|€";
    let turkish_message = "Pijamalı hasta yağız şoföre çabucak güvendi. İĞŞ €";
    let spanish_message = "¡Hola! El pingüino añoraba el frío. ¿Sí? ÁÍÓÚáíóúç €";
    let arabic_message = "مرحبا بالعالم";
    // c-spell: enable

    // Default alphabet, no national language indicators.
    let default_encoder = Gsm7BitUnpackedEncoder::new();

    // Turkish locking shift and single shift.
    let turkish_encoder = Gsm7BitUnpackedEncoder::new().with_alphabet(Gsm7BitAlphabet::turkish());

    // Spanish only defines a single shift table.
    let spanish_encoder = Gsm7BitUnpackedEncoder::new().with_alphabet(Gsm7BitAlphabet::spanish());

    // Urdu locking shift and single shift, which cover some Arabic text.
    let urdu_encoder = Gsm7BitUnpackedEncoder::new().with_alphabet(Gsm7BitAlphabet::urdu());

    let default_sm = SubmitSm::builder()
        .build()
        .short_message_builder()
        .encoder(default_encoder)
        .encode(default_message)?;

    let turkish_sm = SubmitSm::builder()
        .build()
        .short_message_builder()
        .encoder(turkish_encoder)
        .encode(turkish_message)?;

    let spanish_sm = SubmitSm::builder()
        .build()
        .short_message_builder()
        .encoder(spanish_encoder)
        .encode(spanish_message)?;

    let arabic_sm = SubmitSm::builder()
        .build()
        .short_message_builder()
        .encoder(urdu_encoder)
        .encode(arabic_message)?;

    for sm in [default_sm, turkish_sm, spanish_sm, arabic_sm] {
        let (udh, message) = match sm.udh().transpose()? {
            Some((udh, message)) => (Some(udh), message),
            None => (None, sm.message_payload_or_short_message()),
        };

        let locking_shift = udh
            .as_ref()
            .and_then(|udh| udh.national_language_locking_shift());

        let single_shift = udh
            .as_ref()
            .and_then(|udh| udh.national_language_single_shift());

        let header_size = udh.as_ref().map(|udh| udh.length()).unwrap_or_default();

        let mut decoder =
            Gsm7BitUnpackedDecoder::from_language_indicators(locking_shift, single_shift)
                .ok_or("Unsupported national language")?;

        decoder.feed(message, header_size)?;

        println!("Locking shift: {locking_shift:?}, single shift: {single_shift:?}");
        println!("{}", decoder.finish()?);
        println!("--------------------------------");
    }

    Ok(())
}
