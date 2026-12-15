//! Counting and bounding a text in code points, and in UTF-16 units.

use crate::elements::{utf16_units, walk};

/// The code points in octets that are valid UTF-8: each octet that is no continuation, which is
/// `10xxxxxx`. Eight octets are counted at a time.
fn leads(octets: &[u8]) -> usize {
    const HIGH: u64 = 0x8080_8080_8080_8080;
    let mut words = octets.chunks_exact(8);
    let mut continuations = 0;
    for word in &mut words {
        let word = u64::from_le_bytes(word.try_into().expect("eight octets"));
        // The high bit set and the next one clear, in each octet.
        continuations += ((word & !(word << 1)) & HIGH).count_ones() as usize;
    }
    continuations += words
        .remainder()
        .iter()
        .filter(|&&octet| octet & 0xC0 == 0x80)
        .count();
    octets.len() - continuations
}

/// Whether valid UTF-8 octets hold `want` code points or more, reading no further than the first
/// octet of the `want`th. Each step takes as many octets as there are code points still wanted,
/// so that it cannot pass the one that decides, and a text of four-octet characters takes about
/// four times `want` octets in all.
fn holds_at_least(octets: &[u8], want: usize) -> bool {
    let mut seen = 0;
    let mut at = 0;
    while seen < want {
        let take = (want - seen).min(octets.len() - at);
        if take == 0 {
            return false;
        }
        seen += leads(&octets[at..at + take]);
        at += take;
    }
    true
}

/// The code points in the text that UTF-8 octets decode to.
///
/// Octets that are not UTF-8 count one code point for each maximal subpart, as Unicode section
/// 3.9's "U+FFFD Substitution of Maximal Subparts" writes one U+FFFD for each: `E2 82 41` is two.
/// For a `str`, which holds no fault, `text.chars().count()` is the host's own answer, and this one
/// is the same, slower.
///
/// ```
/// use ltr8_unicode_units::code_point_length;
///
/// assert_eq!(code_point_length("a\u{20AC}\u{1F600}".as_bytes()), 3);
/// assert_eq!(code_point_length(&[0xE2, 0x82, 0x41]), 2);
/// ```
#[must_use]
pub fn code_point_length(octets: &[u8]) -> usize {
    walk(octets, usize::MAX).elements
}

/// The UTF-16 units in the text that UTF-8 octets decode to: two for a sequence of four octets,
/// and one for each other sequence and each maximal subpart.
///
/// ```
/// use ltr8_unicode_units::utf16_length;
///
/// assert_eq!(utf16_length("a\u{1F600}"), 3);
/// assert_eq!(utf16_length(&[0xF0, 0x9F, 0x98]), 1);
/// ```
#[must_use]
pub fn utf16_length<T: AsRef<[u8]> + ?Sized>(text: &T) -> usize {
    utf16_units(text.as_ref())
}

/// Whether a text holds more than `max` code points.
///
/// A `str` is UTF-8, so the octets that are no continuation are its code points, and they are
/// counted eight at a time with nothing validated. It reads as little as the answer needs: nothing
/// where the length of the text settles it, and otherwise as far as the first octet of the code
/// point that decides. A text of `max` octets or fewer is not longer, and one of more than four
/// times `max` octets is. For octets that may be no UTF-8, see [`is_longer_than_code_points_bytes`].
///
/// ```
/// use ltr8_unicode_units::is_longer_than_code_points;
///
/// assert!(is_longer_than_code_points("abc", 2));
/// assert!(!is_longer_than_code_points("\u{1F600}\u{1F600}", 2));
/// ```
#[must_use]
pub fn is_longer_than_code_points(text: &str, max: usize) -> bool {
    let octets = text.as_bytes();
    // A code point is one octet at least, and four at most.
    if octets.len() <= max {
        return false;
    }
    if max.checked_mul(4).is_some_and(|most| octets.len() > most) {
        return true;
    }
    holds_at_least(octets, max + 1)
}

/// Whether the text that UTF-8 octets decode to holds more than `max` code points. Octets that
/// are not UTF-8 count one code point for each maximal subpart.
///
/// It reads as little as the answer needs: nothing where the length settles it, and otherwise the
/// code points that decide it and no more than three octets after them.
///
/// ```
/// use ltr8_unicode_units::is_longer_than_code_points_bytes;
///
/// assert!(is_longer_than_code_points_bytes(&[0x80, 0x80, 0x80], 2));
/// assert!(!is_longer_than_code_points_bytes("\u{1F600}".as_bytes(), 1));
/// ```
#[must_use]
pub fn is_longer_than_code_points_bytes(octets: &[u8], max: usize) -> bool {
    if octets.len() <= max {
        return false;
    }
    if max.checked_mul(4).is_some_and(|most| octets.len() > most) {
        return true;
    }
    walk(octets, max + 1).elements > max
}

/// Whether a text holds fewer than `min` code points, read as [`is_longer_than_code_points`]
/// reads. A text of fewer than `min` octets is shorter, and one of more than four times `min` less
/// four octets is not.
///
/// ```
/// use ltr8_unicode_units::is_shorter_than_code_points;
///
/// assert!(is_shorter_than_code_points("ab", 3));
/// assert!(!is_shorter_than_code_points("abc", 3));
/// ```
#[must_use]
pub fn is_shorter_than_code_points(text: &str, min: usize) -> bool {
    let octets = text.as_bytes();
    if min == 0 {
        return false;
    }
    if octets.len() < min {
        return true;
    }
    // `min - 1` code points of four octets fill a text that is still shorter by one.
    if (min - 1)
        .checked_mul(4)
        .is_some_and(|most| octets.len() > most)
    {
        return false;
    }
    !holds_at_least(octets, min)
}

/// Whether the text that UTF-8 octets decode to holds fewer than `min` code points, read as
/// [`is_longer_than_code_points_bytes`] reads.
///
/// ```
/// use ltr8_unicode_units::is_shorter_than_code_points_bytes;
///
/// assert!(is_shorter_than_code_points_bytes(&[0xE2, 0x82], 2));
/// assert!(!is_shorter_than_code_points_bytes(&[0xE2, 0x82], 1));
/// ```
#[must_use]
pub fn is_shorter_than_code_points_bytes(octets: &[u8], min: usize) -> bool {
    if min == 0 {
        return false;
    }
    if octets.len() < min {
        return true;
    }
    if (min - 1)
        .checked_mul(4)
        .is_some_and(|most| octets.len() > most)
    {
        return false;
    }
    walk(octets, min).elements < min
}
