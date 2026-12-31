// c-spell: disable
const GSM_7_BIT_UNPACKED_3_PARTS_MESSAGE: &str = r##"GSM 3 parts : Hello world!

@£$¥èéùìòÇØøÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !"#¤%&'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà

^{}\[~]|€Hello world!

@£$¥èéùìòÇØøÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !"#¤%&'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà

^{}\[~]|€"##;
// c-spell: enable

use bytes::BytesMut;
use rusmpp_core::{
    decode::owned::DecodeWithLength,
    encode::Length,
    pdus::owned::SubmitSm,
    udhs::owned::{Udh, UdhValue},
    values::{DataCoding, GsmFeatures},
};

use crate::short_message::owned::SmExt;

mod udh {
    use super::*;

    #[test]
    fn gsm7bit_unpacked_3_parts() {
        let multipart = SubmitSm::default()
            .short_message_builder()
            .gsm7bit_unpacked()
            .udh_multipart()
            .reference_u16(1)
            .build(GSM_7_BIT_UNPACKED_3_PARTS_MESSAGE)
            .expect("Failed to build multipart SubmitSm messages");

        assert_eq!(multipart.len(), 3);

        for (i, sm) in multipart.into_iter().enumerate() {
            assert!(matches!(
                sm.esm_class.gsm_features,
                GsmFeatures::UdhIndicator
            ));

            assert!(matches!(sm.data_coding, DataCoding::McSpecific));

            let short_message = sm.into_parts().short_message;
            let short_message_length = short_message.length();

            let mut buf = BytesMut::from(short_message.into_bytes());

            let (udh, _) = <Udh as DecodeWithLength>::decode(&mut buf, short_message_length)
                .expect("Failed to decode udh");

            let Some(UdhValue::ConcatenatedShortMessage16Bit(concatenated)) =
                udh.into_parts().elements.remove(0).into_parts().value
            else {
                panic!("UDH does not contain Concatenated Short Message 16-bit");
            };

            assert_eq!(concatenated.reference(), 1);
            assert_eq!(concatenated.part_number(), i as u8 + 1);
            assert_eq!(concatenated.total_parts(), 3);
        }
    }
}

mod sar {
    use super::*;

    #[test]
    fn gsm7bit_unpacked_3_parts() {
        let multipart = SubmitSm::default()
            .short_message_builder()
            .gsm7bit_unpacked()
            .sar_multipart()
            .reference(1)
            .build(GSM_7_BIT_UNPACKED_3_PARTS_MESSAGE)
            .expect("Failed to build multipart SubmitSm messages");

        assert_eq!(multipart.len(), 3);

        for (i, sm) in multipart.into_iter().enumerate() {
            assert!(matches!(sm.data_coding, DataCoding::McSpecific));

            let sar_msg_ref_num = sm
                .sar_msg_ref_num()
                .expect("SAR message reference number TLV is missing");
            let sar_segment_seqnum = sm
                .sar_segment_seqnum()
                .expect("SAR segment sequence number TLV is missing");
            let sar_total_segments = sm
                .sar_total_segments()
                .expect("SAR total segments TLV is missing");

            assert_eq!(sar_msg_ref_num, 1);
            assert_eq!(sar_segment_seqnum, i as u8 + 1);
            assert_eq!(sar_total_segments, 3);
        }
    }
}
