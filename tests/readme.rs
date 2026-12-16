//! The figures the README states are the ones the tests assert: a count that the hub's reader
//! asserts, and the sizes that the allocation test measures.

// What these test is made by the `alloc` feature.
#![cfg(feature = "alloc")]

use ltr8_unicode_units::{code_point_name, escape, quote};

fn readme() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap()
}

#[test]
fn the_readme_states_the_capabilities_and_the_counts_the_reader_asserts() {
    let readme = readme();
    for row in [
        "| `lone_surrogates` | 2,342 |",
        "| `utf16_steps` | 1,552 |",
        "| `first_lone_surrogate` | 243 |",
        "| `negative_options` | 229 |",
        "| Declaration | Cases it marks | Why |",
    ] {
        assert!(readme.contains(row), "{row}");
    }
}

#[test]
fn the_readme_states_the_sizes_that_are_measured() {
    let readme = readme();
    assert!(readme.contains("at most six octets for each octet read"));
    assert!(readme.contains("A quotation is at most 365 octets."));
    assert!(readme.contains("one `String` of 6 to 8 octets"));
    // Six an octet at U+0000, the most of any.
    assert_eq!(escape(&[0u8]).len(), 6);
    // Nine for four octets at the most beyond U+FFFF, and three for one that is a fault.
    assert_eq!(escape("\u{E0FFF}").len(), 9);
    assert_eq!(escape(&[0xFF]).len(), 3);
    // The longest quotation: 40 code points of nine octets, the dots and the quotes.
    let longest = quote(&"\u{E0020}".repeat(41));
    assert_eq!(longest.len(), 365);
    assert_eq!(code_point_name(0).unwrap().len(), 6);
    assert_eq!(code_point_name(0x10FFFF).unwrap().len(), 8);
    assert_eq!(code_point_name(0x1000).unwrap().len(), 6);
    assert_eq!(code_point_name(0x10000).unwrap().len(), 7);
}
