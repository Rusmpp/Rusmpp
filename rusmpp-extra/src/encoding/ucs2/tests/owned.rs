use crate::{
    concatenation::{
        MAX_PARTS,
        owned::{Concatenation, Concatenator},
    },
    encoding::{
        owned::Encoder,
        ucs2::{Ucs2ConcatenateError, Ucs2EncodeError, Ucs2Encoder},
    },
};

mod encode {
    use super::*;

    mod error {
        use super::*;

        #[test]
        fn invalid_character() {
            let message = "Hi 😀";
            let header_size = 0;

            let mut encoder = Ucs2Encoder::new();

            let err = encoder.encode(message, header_size).unwrap_err();

            assert!(matches!(err, Ucs2EncodeError::InvalidCharacter('😀')))
        }
    }
}

mod concatenate {
    use super::*;

    mod error {
        use super::*;

        // We have to concatenate but the part size was zero
        #[test]
        fn zero_part_size() {
            let message = "1234567";
            let max_message_size = 6;
            let header_size = 0;
            let part_header_size = 6;

            let mut encoder = Ucs2Encoder::new();

            let err = encoder
                .concatenate(message, max_message_size, header_size, part_header_size)
                .unwrap_err();

            assert!(matches!(err, Ucs2ConcatenateError::PartCapacityExceeded))
        }

        #[test]
        fn zero_message_size() {
            let message = "1234567";
            let max_message_size = 0;
            let header_size = 0;
            let part_header_size = 6;

            let mut encoder = Ucs2Encoder::new();

            let err = encoder
                .concatenate(message, max_message_size, header_size, part_header_size)
                .unwrap_err();

            assert!(matches!(err, Ucs2ConcatenateError::PartCapacityExceeded))
        }

        #[test]
        fn parts_count_exceeded() {
            let message = "123".repeat(MAX_PARTS + 1);
            let max_message_size = 6;
            let header_size = 0;
            let part_header_size = 0;

            let mut encoder = Ucs2Encoder::new();

            let err = encoder
                .concatenate(&message, max_message_size, header_size, part_header_size)
                .unwrap_err();

            assert!(matches!(
                err,
                Ucs2ConcatenateError::PartsCountExceeded { actual: 256, .. }
            ))
        }

        mod no_split {
            use super::*;

            #[test]
            fn character_no_split() {
                // We would split at index 10 of encoded `5` but the part size is 1. so the char must be split
                let message = "12345";
                let max_message_size = 9;
                let header_size = 0;
                let part_header_size = 8;

                let mut encoder = Ucs2Encoder::new();

                let err = encoder
                    .concatenate(message, max_message_size, header_size, part_header_size)
                    .unwrap_err();

                assert!(matches!(err, Ucs2ConcatenateError::InvalidBoundary));
            }
        }

        mod split {
            use super::*;

            #[test]
            fn character_split() {
                // We would split at index 10 of encoded `5` but the part size is 1. But we allow splitting
                let message = "12345";
                let max_message_size = 9;
                let header_size = 0;
                let part_header_size = 8;

                let mut encoder = Ucs2Encoder::new().with_allow_split_character(true);

                let concatenation = encoder
                    .concatenate(message, max_message_size, header_size, part_header_size)
                    .expect("Concatenation failed");

                let Concatenation::Concatenated(parts) = concatenation else {
                    panic!("Expected concatenated message");
                };

                assert_eq!(parts.len(), 10);

                assert_eq!(parts[8], &[0x00]);
                assert_eq!(parts[9], &[0x35]);
            }
        }
    }

    #[test]
    fn cases() {
        struct TestCase {
            name: &'static str,
            message: &'static str,
            max_message_size: usize,
            part_header_size: usize,
            allow_split_character: bool,
            expected: Result<&'static [&'static [u8]], Ucs2ConcatenateError>,
        }

        let cases: &[TestCase] = &[
            TestCase {
                name: "empty_message",
                message: "",
                max_message_size: 16,
                part_header_size: 6,
                allow_split_character: false,
                expected: Ok(&[&[]]),
            },
            TestCase {
                name: "one_part",
                message: "12345",
                max_message_size: 16,
                part_header_size: 6,
                allow_split_character: false,
                expected: Ok(&[&[0x00, 0x31, 0x00, 0x32, 0x00, 0x33, 0x00, 0x34, 0x00, 0x35]]),
            },
            TestCase {
                name: "two_parts",
                message: "1234512345",
                max_message_size: 16,
                part_header_size: 6,
                allow_split_character: false,
                expected: Ok(&[
                    &[0x00, 0x31, 0x00, 0x32, 0x00, 0x33, 0x00, 0x34, 0x00, 0x35],
                    &[0x00, 0x31, 0x00, 0x32, 0x00, 0x33, 0x00, 0x34, 0x00, 0x35],
                ]),
            },
            TestCase {
                name: "concatenate_on_leading_surrogate_once_no_split",
                message: "1234512345",
                max_message_size: 16,
                part_header_size: 7,
                allow_split_character: false,
                expected: Ok(&[
                    &[0x00, 0x31, 0x00, 0x32, 0x00, 0x33, 0x00, 0x34],
                    &[0x00, 0x35, 0x00, 0x31, 0x00, 0x32, 0x00, 0x33],
                    &[0x00, 0x34, 0x00, 0x35],
                ]),
            },
            TestCase {
                name: "concatenate_on_leading_surrogate_once_split",
                message: "1234512345",
                max_message_size: 16,
                part_header_size: 7,
                allow_split_character: true,
                expected: Ok(&[
                    &[0x00, 0x31, 0x00, 0x32, 0x00, 0x33, 0x00, 0x34, 0x00],
                    &[0x35, 0x00, 0x31, 0x00, 0x32, 0x00, 0x33, 0x00, 0x34],
                    &[0x00, 0x35],
                ]),
            },
            TestCase {
                name: "concatenate_on_leading_surrogate_three_times_no_split",
                message: "123123123",
                max_message_size: 4,
                part_header_size: 1,
                allow_split_character: false,
                expected: Ok(&[
                    &[0x00, 0x31],
                    &[0x00, 0x32],
                    &[0x00, 0x33],
                    &[0x00, 0x31],
                    &[0x00, 0x32],
                    &[0x00, 0x33],
                    &[0x00, 0x31],
                    &[0x00, 0x32],
                    &[0x00, 0x33],
                ]),
            },
            TestCase {
                name: "concatenate_on_leading_surrogate_three_times_split",
                message: "123123123",
                max_message_size: 4,
                part_header_size: 1,
                allow_split_character: true,
                expected: Ok(&[
                    &[0x00, 0x31, 0x00],
                    &[0x32, 0x00, 0x33],
                    &[0x00, 0x31, 0x00],
                    &[0x32, 0x00, 0x33],
                    &[0x00, 0x31, 0x00],
                    &[0x32, 0x00, 0x33],
                ]),
            },
        ];

        for case in cases {
            let header_size = 0;

            let mut encoder =
                Ucs2Encoder::new().with_allow_split_character(case.allow_split_character);

            let result = encoder.concatenate(
                case.message,
                case.max_message_size,
                header_size,
                case.part_header_size,
            );

            match (result, &case.expected) {
                (Ok(concatenation), Ok(expected_parts)) => {
                    let parts = concatenation.collect().into_iter();

                    assert_eq!(
                        parts.len(),
                        expected_parts.len(),
                        "Test case '{}' failed: number of parts mismatch",
                        case.name
                    );

                    for (part, expected) in parts.zip(expected_parts.iter()) {
                        assert_eq!(
                            part.as_slice(),
                            *expected,
                            "Test case '{}' failed: part content mismatch",
                            case.name
                        );
                    }
                }
                (Err(err), Err(expected_err)) => {
                    assert_eq!(
                        &err, expected_err,
                        "Test case '{}' failed: error mismatch",
                        case.name
                    );
                }
                _ => panic!(
                    "Test case '{}' failed: result and expected do not match",
                    case.name
                ),
            }
        }
    }
}

mod decode {
    use crate::encoding::{owned::Decoder, ucs2::Ucs2Decoder};

    use super::*;

    mod error {
        use crate::encoding::{
            owned::Decoder,
            ucs2::{Ucs2DecodeError, Ucs2Decoder},
        };

        #[test]
        fn invalid_code_unit() {
            let mut decoder = Ucs2Decoder::new();

            let err = decoder.feed(&[0xD8, 0x00], 0).unwrap_err();

            assert!(matches!(err, Ucs2DecodeError::InvalidCodeUnit(0xD800)));
        }

        #[test]
        fn invalid_code_unit_across_feeds() {
            let mut decoder = Ucs2Decoder::new();

            decoder
                .feed(&[0xD8], 0)
                .expect("feeding just a high byte should not fail");

            let err = decoder.feed(&[0x00], 0).unwrap_err();

            assert!(matches!(err, Ucs2DecodeError::InvalidCodeUnit(0xD800)));
        }

        #[test]
        fn trailing_byte() {
            let mut decoder = Ucs2Decoder::new();

            decoder
                .feed(&[0x00], 0)
                .expect("feeding just a high byte should not fail");

            let err = decoder.finish().unwrap_err();

            assert!(matches!(err, Ucs2DecodeError::TrailingByte));
        }
    }

    #[test]
    fn cases() {
        struct TestCase {
            name: &'static str,
            message: &'static str,
            max_message_size: usize,
            part_header_size: usize,
            allow_split_character: bool,
        }

        let cases: &[TestCase] = &[
            TestCase {
                name: "empty_message",
                message: "",
                max_message_size: 16,
                part_header_size: 6,
                allow_split_character: false,
            },
            TestCase {
                name: "one_part",
                message: "12345",
                max_message_size: 16,
                part_header_size: 6,
                allow_split_character: false,
            },
            TestCase {
                name: "two_parts",
                message: "1234512345",
                max_message_size: 16,
                part_header_size: 6,
                allow_split_character: false,
            },
            TestCase {
                name: "concatenate_on_leading_surrogate_once_no_split",
                message: "1234512345",
                max_message_size: 16,
                part_header_size: 7,
                allow_split_character: false,
            },
            TestCase {
                name: "concatenate_on_leading_surrogate_once_split",
                message: "1234512345",
                max_message_size: 16,
                part_header_size: 7,
                allow_split_character: true,
            },
            TestCase {
                name: "concatenate_on_leading_surrogate_three_times_no_split",
                message: "123123123",
                max_message_size: 4,
                part_header_size: 1,
                allow_split_character: false,
            },
            TestCase {
                name: "concatenate_on_leading_surrogate_three_times_split",
                message: "123123123",
                max_message_size: 4,
                part_header_size: 1,
                allow_split_character: true,
            },
        ];

        for case in cases {
            let header_size = 0;

            let mut decoder = Ucs2Decoder::new();

            let mut encoder =
                Ucs2Encoder::new().with_allow_split_character(case.allow_split_character);

            let concatenation = encoder
                .concatenate(
                    case.message,
                    case.max_message_size,
                    header_size,
                    case.part_header_size,
                )
                .expect("Failed to encode message");

            for part in concatenation.collect().into_iter() {
                decoder
                    .feed(part.as_slice(), case.part_header_size)
                    .expect("Failed to decode part");
            }

            let decoded = decoder.finish().expect("Failed to finish decoding");

            assert!(
                decoded == case.message,
                "Test case '{}' failed: decoded message does not match original",
                case.name
            );
        }
    }
}
