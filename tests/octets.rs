//! Every answer about octets agrees with a second reading that knows no line of the library, over
//! every short sequence of octets, every leading octet with every second octet, and the octets at
//! the edge of each range of Table 3-7 in every place.
//!
//! The octets are judged by `utf8_chunks` of the standard library, and this is the differential
//! test that holds it, on each version of Rust the CI runs, to the rows of the table.

mod second_reading;

use ltr8_unicode_units::{
    Utf8Reason, code_point_index, code_point_length, decode_utf8, is_longer_than_code_points,
    is_longer_than_code_points_bytes, is_shorter_than_code_points,
    is_shorter_than_code_points_bytes, utf8_index, utf16_length,
};
#[cfg(feature = "alloc")]
use ltr8_unicode_units::{escape, quote};
#[cfg(feature = "alloc")]
use second_reading::text_of;
use second_reading::{Kind, first_fault, read, utf16};

/// What every question about the octets answers, held to the second reading. `heavy` adds the
/// questions that make a `String`, and the conversions of every index.
fn check(octets: &[u8], heavy: bool) {
    let elements = read(octets);
    let count = elements.len();
    assert_eq!(code_point_length(octets), count, "{octets:02X?}");
    assert_eq!(utf16_length(octets), utf16(&elements), "{octets:02X?}");
    let fault = first_fault(&elements);
    let host = core::str::from_utf8(octets);
    assert_eq!(host.is_ok(), fault.is_none(), "the host, {octets:02X?}");
    match (decode_utf8(octets), fault) {
        (Ok(text), None) => assert_eq!(text.as_bytes(), octets),
        (Err(refused), Some(first)) => {
            let Kind::Subpart(reason) = first.kind else {
                unreachable!()
            };
            let said = match refused.reason() {
                Utf8Reason::InvalidStart => "INVALID_START",
                Utf8Reason::InvalidContinuation => "INVALID_CONTINUATION",
                Utf8Reason::Truncated => "TRUNCATED",
                _ => unreachable!(),
            };
            assert_eq!(said, reason, "{octets:02X?}");
            assert_eq!(refused.index(), first.start, "{octets:02X?}");
            assert_eq!(refused.subpart_len(), first.len, "{octets:02X?}");
            assert_eq!(host.unwrap_err().valid_up_to(), first.start);
        }
        (other, fault) => panic!("{octets:02X?}: {other:?} against {fault:?}"),
    }
    // Each bound at the count and either side, and at the limits the length alone settles.
    for limit in [
        0,
        count.saturating_sub(1),
        count,
        count + 1,
        octets.len(),
        4 * octets.len() + 1,
    ] {
        assert_eq!(
            is_longer_than_code_points_bytes(octets, limit),
            count > limit,
            "longer than {limit}, {octets:02X?}"
        );
        assert_eq!(
            is_shorter_than_code_points_bytes(octets, limit),
            count < limit,
            "shorter than {limit}, {octets:02X?}"
        );
        // A text of valid octets is a `str`, whose forms answer alike.
        if let Ok(text) = host {
            assert_eq!(
                is_longer_than_code_points(text, limit),
                count > limit,
                "{octets:02X?}"
            );
            assert_eq!(
                is_shorter_than_code_points(text, limit),
                count < limit,
                "{octets:02X?}"
            );
        }
    }
    assert!(!is_longer_than_code_points_bytes(octets, usize::MAX));
    assert!(is_shorter_than_code_points_bytes(octets, usize::MAX));
    if !heavy {
        return;
    }
    #[cfg(feature = "alloc")]
    {
        let points = text_of(&elements);
        assert_eq!(
            escape(octets),
            second_reading::escape(&points),
            "{octets:02X?}"
        );
        assert_eq!(
            quote(octets),
            second_reading::quote(&points),
            "{octets:02X?}"
        );
    }
    for (index, element) in elements.iter().enumerate() {
        assert_eq!(utf8_index(octets, index), Ok(element.start));
        for inside in element.start..element.start + element.len {
            assert_eq!(
                code_point_index(octets, inside),
                Ok(index),
                "{octets:02X?} at {inside}"
            );
        }
    }
    assert_eq!(utf8_index(octets, count), Ok(octets.len()));
    assert!(utf8_index(octets, count + 1).is_err());
    assert_eq!(code_point_index(octets, octets.len()), Ok(count));
    assert!(code_point_index(octets, octets.len() + 1).is_err());
}

/// The octets at each edge of each range of Table 3-7, and either side of it, and the rest.
const EDGES: [u8; 14] = [
    0x00, 0x41, 0x7F, 0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xBF, 0xC0, 0xC2, 0xE0, 0xF4, 0xFF,
];

#[test]
fn every_sequence_of_one_and_two_octets_is_read_as_the_table_reads_it() {
    for first in 0..=255u8 {
        check(&[first], true);
        for second in 0..=255u8 {
            check(&[first, second], true);
        }
    }
}

#[test]
fn every_sequence_of_three_octets_led_by_80_or_more_is_read_as_the_table_reads_it() {
    for first in 0x80..=255u8 {
        for second in 0..=255u8 {
            for third in 0..=255u8 {
                check(&[first, second, third], false);
            }
        }
    }
}

#[test]
fn the_edges_of_every_row_are_read_as_the_table_reads_them_in_every_place() {
    // A sequence of three octets led by 80 or more, and the edges of its third, heavily.
    for first in 0x80..=255u8 {
        for second in 0..=255u8 {
            for third in EDGES {
                check(&[first, second, third], true);
            }
        }
    }
    // Four octets, led by the octets that begin a row of three and four, with every second octet
    // and the edges of the others.
    for first in [0xE0, 0xED, 0xEF, 0xF0, 0xF1, 0xF4, 0xF5] {
        for second in 0..=255u8 {
            for third in EDGES {
                for fourth in EDGES {
                    check(&[first, second, third, fourth], false);
                }
            }
        }
    }
    // The same, held to the questions that make a String, for a lead of each kind of row.
    for first in [0xE0, 0xED, 0xF0, 0xF4] {
        for second in EDGES {
            for third in EDGES {
                for fourth in EDGES {
                    check(&[first, second, third, fourth], true);
                }
            }
        }
    }
}

#[test]
fn a_fault_after_characters_of_each_width_is_read_where_it_stands() {
    let widths: [&[u8]; 4] = [
        b"a",
        "\u{E9}".as_bytes(),
        "\u{20AC}".as_bytes(),
        "\u{1F600}".as_bytes(),
    ];
    let faults: [&[u8]; 8] = [
        &[0x80],
        &[0xC0, 0xAF],
        &[0xE2, 0x82],
        &[0xE2, 0x82, 0x41],
        &[0xED, 0xA0, 0x80],
        &[0xF0, 0x9F, 0x98],
        &[0xF0, 0x80, 0x80, 0x80],
        &[0xFF],
    ];
    for a in widths {
        for b in widths {
            for fault in faults {
                for after in [&b""[..], b"z", "\u{E9}".as_bytes()] {
                    let octets: Vec<u8> = [a, b, fault, after].concat();
                    check(&octets, true);
                }
            }
        }
    }
}

#[cfg(feature = "alloc")]
#[test]
fn every_code_point_is_counted_escaped_and_quoted_as_the_second_reading_does() {
    let mut buffer = [0u8; 4];
    for point in (0..=0x10FFFFu32).filter_map(char::from_u32) {
        let octets = point.encode_utf8(&mut buffer).as_bytes();
        let elements = read(octets);
        assert_eq!(elements[0].kind, Kind::Valid(u32::from(point)));
        assert_eq!(code_point_length(octets), 1);
        assert_eq!(utf16_length(octets), point.len_utf16());
        let points = [u32::from(point)];
        assert_eq!(escape(octets), second_reading::escape(&points), "{point:?}");
        assert_eq!(quote(octets), second_reading::quote(&points), "{point:?}");
    }
}

/// A xorshift generator of a fixed seed, so that a failure is the same on every run.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Octets longer than any window, of the octets that begin, continue and break a sequence, are read
/// as the table reads them and bounded at every limit: a walk that reads a window at a time, and
/// defers a sequence that the window cuts, is held where the windows meet.
#[test]
fn long_octets_are_bounded_at_every_limit_as_the_table_reads_them() {
    const ALPHABET: [u8; 22] = [
        0x00, 0x41, 0x7F, 0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xBF, 0xC0, 0xC2, 0xDF, 0xE0, 0xE1, 0xED,
        0xEF, 0xF0, 0xF1, 0xF4, 0xF5, 0xFF, 0x61,
    ];
    let chars = ['a', '\u{E9}', '\u{20AC}', '\u{1F600}'];
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    for round in 0..40_000 {
        let length = 1 + (random.next() % 90) as usize;
        let mut octets = Vec::new();
        // Half are made of whole characters with a fault or two among them, the others of any.
        if round % 2 == 0 {
            while octets.len() < length {
                if random.next() % 8 == 0 {
                    octets.push(ALPHABET[(random.next() % 22) as usize]);
                } else {
                    let mut buffer = [0u8; 4];
                    let c = chars[(random.next() % 4) as usize];
                    octets.extend_from_slice(c.encode_utf8(&mut buffer).as_bytes());
                }
            }
        } else {
            octets.extend((0..length).map(|_| ALPHABET[(random.next() % 22) as usize]));
        }
        let count = read(&octets).len();
        for limit in 0..=count + 1 {
            assert_eq!(
                is_longer_than_code_points_bytes(&octets, limit),
                count > limit,
                "longer than {limit}, {octets:02X?}"
            );
            assert_eq!(
                is_shorter_than_code_points_bytes(&octets, limit),
                count < limit,
                "shorter than {limit}, {octets:02X?}"
            );
            if limit <= count {
                let at = if limit == 0 {
                    0
                } else {
                    read(&octets)[limit - 1].start + read(&octets)[limit - 1].len
                };
                assert_eq!(utf8_index(&octets, limit), Ok(at), "{octets:02X?}");
            }
        }
        check(&octets, true);
    }
}
