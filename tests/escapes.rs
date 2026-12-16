//! The set a quotation escapes is frozen, and held here from three sides: the hub's own list of
//! ranges, the standard library's `escape_debug`, and the form of each escape.
//!
//! The library's table is generated from the hub's README (`scripts/generate-escapes.py`, which CI
//! runs with `--check`), and `scripts/check-escapes.py` holds it to the General_Category of the
//! Unicode that the runner's Python has.

// What these test is made by the `alloc` feature.
#![cfg(feature = "alloc")]

mod second_reading;

use ltr8_unicode_units::{escape, quote};
use second_reading::{ESCAPED, is_escaped};

/// A code point as the library escapes it, or as itself.
fn written(point: char) -> String {
    let mut buffer = [0u8; 4];
    escape(point.encode_utf8(&mut buffer).as_bytes())
}

#[test]
fn every_code_point_is_escaped_where_the_hubs_set_says() {
    let mut escaped = 0;
    for point in (0..=0x10FFFFu32).filter_map(char::from_u32) {
        let said = written(point);
        if is_escaped(u32::from(point)) {
            escaped += 1;
            assert!(said.starts_with("\\u"), "{point:?} is written {said}");
            let digits = &said[2..];
            if u32::from(point) <= 0xFFFF {
                assert_eq!(digits, format!("{:04X}", u32::from(point)));
            } else {
                assert_eq!(digits, format!("{{{:X}}}", u32::from(point)));
            }
        } else {
            assert_eq!(said, point.to_string(), "{point:?} is written as itself");
        }
    }
    // The set's 6,323 code points, less the 2,048 surrogates that no `char` is.
    assert_eq!(escaped, 4_275);
}

#[test]
fn the_hubs_list_of_ranges_is_escaped_at_each_end_and_the_surrogates_are_among_them() {
    // The hub's list is of ranges in order that touch no other, and its README states no count.
    // The library, not the list, is asked where a range begins and ends.
    let library_escapes = |point: u32| char::from_u32(point).map(|c| written(c) != c.to_string());
    let mut before = None;
    for &(first, last) in &ESCAPED {
        assert!(first <= last, "{first:#X}");
        assert!(
            before.is_none_or(|end| first > end),
            "{first:#X} follows {before:?}"
        );
        before = Some(last);
        for end in [first, last] {
            assert!(library_escapes(end).unwrap_or(true), "{end:#X}");
        }
        for outside in [first.wrapping_sub(1), last + 1] {
            let in_a_range = ESCAPED.iter().any(|&(a, b)| (a..=b).contains(&outside));
            if let Some(escaped) = library_escapes(outside) {
                assert_eq!(escaped, in_a_range, "{outside:#X}");
            }
        }
    }
    assert!(is_escaped(0xD800) && is_escaped(0xDFFF));
    // A lone surrogate is three octets that are no UTF-8, and each is a U+FFFD, written as itself.
    assert_eq!(escape(&[0xED, 0xA0, 0x80]), "\u{FFFD}\u{FFFD}\u{FFFD}");
}

/// Everything the set escapes that the host's `escape_debug` does not is one of four: the Hangul
/// fillers and the two beside them, which Rust 1.85 writes as themselves.
#[test]
fn the_host_escapes_what_the_set_does_but_for_four_code_points() {
    let host_leaves_out: Vec<u32> = (0..=0x10FFFFu32)
        .filter_map(char::from_u32)
        .filter(|&point| is_escaped(u32::from(point)))
        .filter(|point| point.escape_debug().count() == 1 && *point != '\\' && *point != '"')
        .map(u32::from)
        .collect();
    // `escape_debug` of a `char` writes `"` as itself, and `\` as two characters.
    let allowed = [0x22u32, 0x115F, 0x1160, 0x3164, 0xFFA0];
    for point in &host_leaves_out {
        assert!(
            allowed.contains(point),
            "U+{point:04X} is escaped here and not by the host"
        );
    }
}

#[test]
fn the_form_of_an_escape_is_four_digits_to_ffff_and_none_beyond_without_leading_zeros() {
    assert_eq!(escape("\u{0}"), "\\u0000");
    assert_eq!(escape("\u{1F}"), "\\u001F");
    assert_eq!(escape("\u{FEFF}"), "\\uFEFF");
    assert_eq!(escape("\u{110BD}"), "\\u{110BD}");
    assert_eq!(escape("\u{E0020}"), "\\u{E0020}");
    assert_eq!(escape("\u{E0FFF}"), "\\u{E0FFF}");
    assert_eq!(escape("\u{E1000}"), "\u{E1000}");
    assert_eq!(escape("\"\\"), "\\u0022\\u005C");
    assert_eq!(
        escape("\u{FFFD}\u{FFFE}\u{FFFF}\u{10FFFF}"),
        "\u{FFFD}\u{FFFE}\u{FFFF}\u{10FFFF}"
    );
    assert_eq!(escape(""), "");
    assert_eq!(escape(&[0x61, 0xE2, 0x82, 0x41]), "a\u{FFFD}A");
}

#[test]
fn a_quotation_shows_forty_code_points_and_dots_where_more_follow() {
    let forty = "x".repeat(40);
    assert_eq!(quote(&forty), format!("\"{forty}\""));
    assert_eq!(quote(&format!("{forty}y")), format!("\"{forty}...\""));
    // Octets: each maximal subpart counts one toward the forty.
    let mut octets = vec![0xE2, 0x82];
    octets.extend(b"x".repeat(39));
    assert_eq!(quote(&octets), format!("\"\u{FFFD}{}\"", "x".repeat(39)));
    octets.push(b'y');
    assert_eq!(quote(&octets), format!("\"\u{FFFD}{}...\"", "x".repeat(39)));
    // Wide characters, and escapes, count one each: the longest quotation is of nine a point.
    let wide = "\u{E0020}".repeat(41);
    assert_eq!(quote(&wide), format!("\"{}...\"", "\\u{E0020}".repeat(40)));
    assert_eq!(quote("").as_str(), "\"\"");
    assert_eq!(quote("a\"b"), "\"a\\u0022b\"");
}

/// The ranges that `examples/dearest.rs` tries are the library's, which it cannot read itself.
#[test]
fn the_ranges_the_example_tries_are_the_librarys() {
    let rows = |text: &str| -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|line| line.starts_with("(0x"))
            .map(str::to_owned)
            .collect()
    };
    let root = env!("CARGO_MANIFEST_DIR");
    let table = std::fs::read_to_string(format!("{root}/src/escaped.rs")).unwrap();
    let tried = std::fs::read_to_string(format!("{root}/tests/second_reading/ranges.in")).unwrap();
    assert_eq!(rows(&table).len(), 30);
    assert_eq!(rows(&table), rows(&tried));
}
