//! Counting and bounding a text in code points, and in UTF-16 units.

use crate::elements::{utf16_units, walk};

/// The code points in a text, or in the text that UTF-8 octets decode to.
///
/// A text is anything that gives its octets, a `str` or octets that may be no UTF-8. Octets that
/// are not UTF-8 count one code point for each maximal subpart, as Unicode section 3.9's "U+FFFD
/// Substitution of Maximal Subparts" writes one U+FFFD for each: `E2 82 41` is two. For a `str`,
/// `text.chars().count()` is the host's own answer, and this one is the same.
///
/// ```
/// use ltr8_unicode_units::code_point_length;
///
/// assert_eq!(code_point_length("a\u{20AC}\u{1F600}"), 3);
/// assert_eq!(code_point_length(&[0xE2, 0x82, 0x41]), 2);
/// ```
#[must_use]
pub fn code_point_length<T: AsRef<[u8]> + ?Sized>(text: &T) -> usize {
    walk(text.as_ref(), usize::MAX).elements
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

/// Whether a text, or the text octets decode to, holds more than `max` code points.
///
/// It reads as little as the answer needs: nothing where the length of the text settles it, and
/// otherwise the code points that decide it and no more than three octets after them. A text of
/// `max` octets or fewer is not longer, and one of more than four times `max` octets is.
///
/// ```
/// use ltr8_unicode_units::is_longer_than_code_points;
///
/// assert!(is_longer_than_code_points("abc", 2));
/// assert!(!is_longer_than_code_points("\u{1F600}\u{1F600}", 2));
/// ```
#[must_use]
pub fn is_longer_than_code_points<T: AsRef<[u8]> + ?Sized>(text: &T, max: usize) -> bool {
    let octets = text.as_ref();
    // A code point is one octet at least, and four at most.
    if octets.len() <= max {
        return false;
    }
    if max.checked_mul(4).is_some_and(|most| octets.len() > most) {
        return true;
    }
    walk(octets, max + 1).elements > max
}

/// Whether a text, or the text octets decode to, holds fewer than `min` code points.
///
/// It reads as little as [`is_longer_than_code_points`] does. A text of fewer than `min` octets is
/// shorter, and one of more than four times `min` less four octets is not.
///
/// ```
/// use ltr8_unicode_units::is_shorter_than_code_points;
///
/// assert!(is_shorter_than_code_points("ab", 3));
/// assert!(!is_shorter_than_code_points("abc", 3));
/// ```
#[must_use]
pub fn is_shorter_than_code_points<T: AsRef<[u8]> + ?Sized>(text: &T, min: usize) -> bool {
    let octets = text.as_ref();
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
    walk(octets, min).elements < min
}
