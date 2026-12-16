//! What a refusal says, whole, and that it holds nothing of the text.

#[cfg(feature = "alloc")]
use ltr8_unicode_units::code_point_name;
use ltr8_unicode_units::{OutOfRange, Utf8Reason, decode_utf8, utf8_index};

#[test]
fn a_refusal_of_octets_says_what_and_where() {
    let cases: [(&[u8], &str, &str); 4] = [
        (
            &[0x61, 0x62, 0xFF],
            "the octets are not UTF-8: INVALID_START at octet 2",
            "Utf8Error { reason: InvalidStart, index: 2, subpart_len: 1 }",
        ),
        (
            &[0x61, 0xE2, 0x82, 0x41],
            "the octets are not UTF-8: INVALID_CONTINUATION at octet 1, a maximal subpart of length 2",
            "Utf8Error { reason: InvalidContinuation, index: 1, subpart_len: 2 }",
        ),
        (
            &[0xC3, 0xA9, 0xF0, 0x9F],
            "the octets are not UTF-8: TRUNCATED at octet 2, a maximal subpart of length 2",
            "Utf8Error { reason: Truncated, index: 2, subpart_len: 2 }",
        ),
        (
            &[0xED, 0xA0, 0x80],
            "the octets are not UTF-8: INVALID_CONTINUATION at octet 0, a maximal subpart of length 1",
            "Utf8Error { reason: InvalidContinuation, index: 0, subpart_len: 1 }",
        ),
    ];
    for (octets, message, debug) in cases {
        let refused = decode_utf8(octets).unwrap_err();
        assert_eq!(refused.to_string(), message);
        assert_eq!(format!("{refused:?}"), debug);
    }
}

#[test]
fn a_refusal_holds_nothing_of_the_text_whatever_it_is() {
    // The octets that are refused are a distinct word, and a distinct character beyond ASCII.
    let mut octets = b"password".to_vec();
    octets.extend_from_slice("\u{20AC}\u{1F600}".as_bytes());
    octets.push(0xFF);
    let refused = decode_utf8(&octets).unwrap_err();
    let shown = format!("{refused} {refused:?} {refused:#?}");
    for word in ["password", "20AC", "1F600", "\u{20AC}", "255", "FF"] {
        assert!(!shown.contains(word), "{word} in {shown}");
    }
    assert_eq!(
        shown,
        "the octets are not UTF-8: INVALID_START at octet 15 \
         Utf8Error { reason: InvalidStart, index: 15, subpart_len: 1 } \
         Utf8Error {\n    reason: InvalidStart,\n    index: 15,\n    subpart_len: 1,\n}"
    );
}

#[test]
fn a_value_out_of_range_says_so_and_holds_nothing() {
    let refused: OutOfRange = utf8_index("abc", 4).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "the index or the value is out of range"
    );
    assert_eq!(format!("{refused:?}"), "OutOfRange { _private: () }");
    #[cfg(feature = "alloc")]
    assert_eq!(code_point_name(0x11_0000), Err(refused));
    #[cfg(feature = "alloc")]
    for value in [
        0x11_0001,
        0x7FFF_FFFF,
        0x8000_0000,
        0x8000_0001,
        0xFFFF_0000,
        u32::MAX - 1,
        u32::MAX,
    ] {
        assert_eq!(code_point_name(value), Err(refused), "{value:#X}");
    }
    // A width and an alignment act on it as on a `String`.
    assert_eq!(format!("{refused:.7}"), "the ind");
}

#[test]
fn each_reason_is_written_as_the_contract_names_it_and_padded_as_a_string_is() {
    assert_eq!(Utf8Reason::InvalidStart.to_string(), "INVALID_START");
    assert_eq!(
        Utf8Reason::InvalidContinuation.to_string(),
        "INVALID_CONTINUATION"
    );
    assert_eq!(Utf8Reason::Truncated.to_string(), "TRUNCATED");
    assert_eq!(format!("{:>12}", Utf8Reason::Truncated), "   TRUNCATED");
    assert_eq!(format!("{:.4}", Utf8Reason::InvalidStart), "INVA");
}

#[test]
fn an_error_is_an_error_without_a_source() {
    use core::error::Error;
    let refused = decode_utf8(&[0x80]).unwrap_err();
    assert!(refused.source().is_none());
    assert!(utf8_index("", 1).unwrap_err().source().is_none());
}

/// A message states the length of the maximal subpart of `INVALID_CONTINUATION` and of `TRUNCATED`,
/// at each length that a subpart has, and compares whole.
#[test]
fn a_refusal_states_the_length_of_its_subpart_for_each_length() {
    let cases: [(&[u8], &str); 6] = [
        // The sequence is not continued: one octet, two and three of it have been read.
        (
            &[0xED, 0xA0, 0x80],
            "the octets are not UTF-8: INVALID_CONTINUATION at octet 0, a maximal subpart of length 1",
        ),
        (
            &[0x61, 0xE2, 0x82, 0x41],
            "the octets are not UTF-8: INVALID_CONTINUATION at octet 1, a maximal subpart of length 2",
        ),
        (
            &[0x61, 0x62, 0xF0, 0x9F, 0x98, 0x41],
            "the octets are not UTF-8: INVALID_CONTINUATION at octet 2, a maximal subpart of length 3",
        ),
        // The octets end inside a sequence.
        (
            &[0x61, 0x62, 0x63, 0xC3],
            "the octets are not UTF-8: TRUNCATED at octet 3, a maximal subpart of length 1",
        ),
        (
            &[0x61, 0xE2, 0x82],
            "the octets are not UTF-8: TRUNCATED at octet 1, a maximal subpart of length 2",
        ),
        (
            &[0xF0, 0x9F, 0x98],
            "the octets are not UTF-8: TRUNCATED at octet 0, a maximal subpart of length 3",
        ),
    ];
    for (octets, message) in cases {
        let refused = decode_utf8(octets).unwrap_err();
        assert_eq!(refused.to_string(), message, "{octets:02X?}");
    }
}
