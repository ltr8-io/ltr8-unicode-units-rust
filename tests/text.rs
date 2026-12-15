//! A bound of a `str` takes its own path, which assumes valid UTF-8, and a bound of octets takes the
//! units scan. Over every valid text the two answer alike, and alike the host's own count.

use ltr8_unicode_units::{
    code_point_length, is_longer_than_code_points, is_longer_than_code_points_bytes,
    is_shorter_than_code_points, is_shorter_than_code_points_bytes, utf16_length,
};

/// Characters of each width, and the ends of each range of a width.
const CHARS: [char; 9] = [
    'a',
    '\u{7F}',
    '\u{80}',
    '\u{E9}',
    '\u{7FF}',
    '\u{800}',
    '\u{20AC}',
    '\u{FFFF}',
    '\u{1F600}',
];

/// A text of `length` characters, each chosen by a generator that is the same on every run.
fn text_of(length: usize, seed: u64) -> String {
    let mut state = seed;
    (0..length)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            CHARS[(state >> 33) as usize % CHARS.len()]
        })
        .collect()
}

/// Every text the tests ask: runs of one character, and mixed texts of every length to 70 code
/// points, which cross each place an eight-octet word and a four-octet character can meet.
fn texts() -> Vec<String> {
    let mut texts = vec![String::new()];
    for character in CHARS {
        for times in 1..=40 {
            texts.push(character.to_string().repeat(times));
        }
    }
    for length in 1..=70 {
        for seed in 0..12 {
            texts.push(text_of(length, seed * 1000 + length as u64));
        }
    }
    texts
}

#[test]
fn the_count_of_the_octets_of_a_text_is_the_hosts() {
    let mut asked = 0;
    for text in texts() {
        let host = text.chars().count();
        assert_eq!(code_point_length(text.as_bytes()), host, "{text:?}");
        assert_eq!(utf16_length(text.as_str()), text.encode_utf16().count());
        asked += 1;
    }
    assert!(asked > 1000, "{asked}");
}

#[test]
fn a_str_and_its_octets_give_one_answer_to_every_bound() {
    let mut asked = 0;
    for text in texts() {
        let host = text.chars().count();
        let octets = text.as_bytes();
        for limit in 0..=host + 3 {
            let longer = host > limit;
            let shorter = host < limit;
            assert_eq!(
                is_longer_than_code_points(text.as_str(), limit),
                longer,
                "{text:?} longer than {limit}"
            );
            assert_eq!(
                is_longer_than_code_points(&text, limit),
                longer,
                "{text:?} as a String"
            );
            assert_eq!(
                is_longer_than_code_points_bytes(octets, limit),
                longer,
                "{text:?} as octets, longer than {limit}"
            );
            assert_eq!(
                is_shorter_than_code_points(text.as_str(), limit),
                shorter,
                "{text:?} shorter than {limit}"
            );
            assert_eq!(
                is_shorter_than_code_points_bytes(octets, limit),
                shorter,
                "{text:?} as octets, shorter than {limit}"
            );
            asked += 4;
        }
        // A limit that the length of the text settles, and one that no length can reach.
        for limit in [text.len(), text.len() + 1, usize::MAX / 4, usize::MAX] {
            assert_eq!(
                is_longer_than_code_points(text.as_str(), limit),
                host > limit,
                "{text:?} longer than {limit}"
            );
            assert_eq!(
                is_shorter_than_code_points(text.as_str(), limit),
                host < limit,
                "{text:?} shorter than {limit}"
            );
        }
    }
    assert!(asked > 100_000, "{asked}");
}

#[test]
fn a_long_text_of_each_width_is_counted_and_bounded_alike() {
    for character in CHARS {
        for times in [1000, 4097, 20_480] {
            let text = character.to_string().repeat(times);
            assert_eq!(code_point_length(text.as_bytes()), times);
            for limit in [times - 1, times, times + 1, times / 2] {
                assert_eq!(
                    is_longer_than_code_points(text.as_str(), limit),
                    times > limit
                );
                assert_eq!(
                    is_shorter_than_code_points(text.as_str(), limit),
                    times < limit
                );
            }
        }
    }
}

/// Ill-formed octets are not a `str`, and keep the units scan: one code point for each maximal
/// subpart, where counting the octets that are no continuation would give another.
#[test]
fn octets_that_are_no_text_keep_the_maximal_subpart_count() {
    // E2 82 is one subpart of two octets, 80 is one, and F0 9F 98 is one of three.
    assert_eq!(code_point_length(&[0xE2, 0x82, b'a']), 2);
    assert_eq!(code_point_length(&[0x80, 0x80, 0x80]), 3);
    assert_eq!(code_point_length(&[0xF0, 0x9F, 0x98]), 1);
    assert_eq!(code_point_length(&[0xE2, 0x82, 0x41, 0xE2, 0x82]), 3);
    assert!(is_longer_than_code_points_bytes(&[0x80, 0x80, 0x80], 2));
    assert!(!is_longer_than_code_points_bytes(&[0x80, 0x80, 0x80], 3));
    assert!(is_shorter_than_code_points_bytes(&[0xE2, 0x82], 2));
    assert!(!is_shorter_than_code_points_bytes(&[0xE2, 0x82], 1));
}
