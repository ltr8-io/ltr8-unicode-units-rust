//! Converting an index between the units: code points, UTF-16 units and octets.
//!
//! An index is an index of a code point, which stands before a character or at the end, and an
//! index inside a character answers the start of the character it falls in.

use crate::elements::{element_len, walk};
use crate::error::OutOfRange;

/// The UTF-16 index of the code point of a text at a code-point index, or of its end.
///
/// ```
/// use ltr8_unicode_units::utf16_index;
///
/// assert_eq!(utf16_index("a\u{1F600}b", 2), Ok(3));
/// assert_eq!(utf16_index("a\u{1F600}b", 3), Ok(4));
/// assert!(utf16_index("a\u{1F600}b", 4).is_err());
/// ```
///
/// # Errors
///
/// [`OutOfRange`] where the index is past the end of the text.
pub fn utf16_index(text: &str, code_point_index: usize) -> Result<usize, OutOfRange> {
    let mut units = 0;
    let mut chars = text.chars();
    for _ in 0..code_point_index {
        units += chars.next().ok_or(OutOfRange::new())?.len_utf16();
    }
    Ok(units)
}

/// The code-point index of the UTF-16 unit of a text at a UTF-16 index, or of its end. An index
/// between a pair's halves answers the pair's code point.
///
/// ```
/// use ltr8_unicode_units::code_point_index_of_utf16;
///
/// assert_eq!(code_point_index_of_utf16("a\u{1F600}b", 2), Ok(1));
/// assert_eq!(code_point_index_of_utf16("a\u{1F600}b", 3), Ok(2));
/// ```
///
/// # Errors
///
/// [`OutOfRange`] where the index is past the end of the text.
pub fn code_point_index_of_utf16(text: &str, utf16_index: usize) -> Result<usize, OutOfRange> {
    let mut units = 0;
    let mut count = 0;
    for code_point in text.chars() {
        units += code_point.len_utf16();
        if utf16_index < units {
            return Ok(count);
        }
        count += 1;
    }
    if utf16_index == units {
        Ok(count)
    } else {
        Err(OutOfRange::new())
    }
}

/// The octet index of the first octet of the code point at a code-point index of the text UTF-8
/// octets decode to, or of their end. Each maximal subpart is one code point.
///
/// ```
/// use ltr8_unicode_units::utf8_index;
///
/// assert_eq!(utf8_index("a\u{20AC}b", 2), Ok(4));
/// assert_eq!(utf8_index(&[0xE2, 0x82, 0x41], 1), Ok(2));
/// ```
///
/// # Errors
///
/// [`OutOfRange`] where the index is past the end of the text.
pub fn utf8_index<T: AsRef<[u8]> + ?Sized>(
    text: &T,
    code_point_index: usize,
) -> Result<usize, OutOfRange> {
    let walked = walk(text.as_ref(), code_point_index);
    if walked.elements < code_point_index {
        return Err(OutOfRange::new());
    }
    Ok(walked.end)
}

/// The code-point index of the octet at an octet index of the text UTF-8 octets decode to, or of
/// their end. An index inside a sequence or a maximal subpart answers its start.
///
/// ```
/// use ltr8_unicode_units::code_point_index;
///
/// assert_eq!(code_point_index("a\u{20AC}b", 3), Ok(1));
/// assert_eq!(code_point_index("a\u{20AC}b", 4), Ok(2));
/// ```
///
/// # Errors
///
/// [`OutOfRange`] where the index is past the end of the octets.
pub fn code_point_index<T: AsRef<[u8]> + ?Sized>(
    text: &T,
    octet_index: usize,
) -> Result<usize, OutOfRange> {
    let octets = text.as_ref();
    if octet_index > octets.len() {
        return Err(OutOfRange::new());
    }
    let mut at = 0;
    let mut count = 0;
    while at < octets.len() {
        let end = at + element_len(&octets[at..]);
        if octet_index < end {
            return Ok(count);
        }
        at = end;
        count += 1;
    }
    Ok(count)
}
