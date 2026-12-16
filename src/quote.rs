//! Quoting a text for a message with one frozen set of escapes, and a code point's name.

use alloc::string::String;
use core::fmt::Write;

use crate::elements::walk;
use crate::error::OutOfRange;
use crate::escaped::ESCAPED;

/// How many code points a quotation shows.
const SHOWN: usize = 40;

/// Whether a quotation escapes the code point.
fn is_escaped(code_point: u32) -> bool {
    // Most text is printable ASCII, which no range holds but `"` and `\`.
    if (0x20..0x7F).contains(&code_point) {
        return code_point == 0x22 || code_point == 0x5C;
    }
    let after = ESCAPED.partition_point(|&(_, last)| last < code_point);
    ESCAPED
        .get(after)
        .is_some_and(|&(first, _)| first <= code_point)
}

/// The number of hexadecimal digits of a value, at least one.
fn digits(value: u32) -> usize {
    (32 - (value | 1).leading_zeros()).div_ceil(4) as usize
}

/// How many octets a code point is written in: its escape, or itself.
fn written_len(code_point: char) -> usize {
    let value = u32::from(code_point);
    if !is_escaped(value) {
        code_point.len_utf8()
    } else if value <= 0xFFFF {
        6
    } else {
        // `\u{`, the digits, and `}`.
        4 + digits(value)
    }
}

/// Writes a code point: its escape, or itself.
fn write_code_point(out: &mut String, code_point: char) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let value = u32::from(code_point);
    if !is_escaped(value) {
        out.push(code_point);
        return;
    }
    out.push_str("\\u");
    if value <= 0xFFFF {
        for shift in [12, 8, 4, 0] {
            out.push(char::from(HEX[((value >> shift) & 0xF) as usize]));
        }
    } else {
        out.push('{');
        for place in (0..digits(value)).rev() {
            out.push(char::from(HEX[((value >> (4 * place)) & 0xF) as usize]));
        }
        out.push('}');
    }
}

/// Calls `each` with each code point of the text that `octets` decode to, a subpart as U+FFFD.
fn each_code_point(octets: &[u8], mut each: impl FnMut(char)) {
    for chunk in octets.utf8_chunks() {
        chunk.valid().chars().for_each(&mut each);
        if !chunk.invalid().is_empty() {
            each(char::REPLACEMENT_CHARACTER);
        }
    }
}

/// The escapes of `octets` in a `String` made once, at the size it keeps, with `before` and
/// `after` about them.
fn written(octets: &[u8], before: &str, after: &str) -> String {
    let mut length = before.len() + after.len();
    each_code_point(octets, |code_point| length += written_len(code_point));
    let mut text = String::with_capacity(length);
    text.push_str(before);
    each_code_point(octets, |code_point| write_code_point(&mut text, code_point));
    text.push_str(after);
    text
}

/// The escapes a quotation writes of a text or of octets, with no quotes and no bound.
///
/// A code point is escaped as `\u` and four upper-case hexadecimal digits up to U+FFFF, and as
/// `\u{`, its digits with no leading zero, and `}` beyond. The set escaped is frozen, and the same
/// in every port of this library at one version: the controls, `"` and `\`, U+2028 and U+2029, the
/// surrogates, the format characters of Unicode 16.0, the other default ignorable code points, and
/// the ranges Unicode reserves for them. Every other code point is written as itself, U+FFFD and
/// every unassigned code point outside those ranges among them. Octets that are not UTF-8 write
/// U+FFFD for each maximal subpart, as itself.
///
/// The `String` is made at its size, in one allocation, which is at most six times the octets read.
///
/// ```
/// use ltr8_unicode_units::escape;
///
/// assert_eq!(escape("a\"\u{0}\u{E0020}"), "a\\u0022\\u0000\\u{E0020}");
/// ```
#[must_use]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
pub fn escape<T: AsRef<[u8]> + ?Sized>(text: &T) -> String {
    written(text.as_ref(), "", "")
}

/// The quotation a message gives a refused text, or refused octets: `"`, the first 40 code points
/// each escaped as [`escape`] says or written as itself, `...` where more follow, and `"`.
///
/// It reads the 40 code points and nothing after them. Of octets that are not UTF-8 each maximal
/// subpart is one U+FFFD, which counts one toward the 40.
///
/// A quotation is the one place the library puts a text into a message: nothing else it makes
/// holds any.
///
/// ```
/// use ltr8_unicode_units::quote;
///
/// assert_eq!(quote("a\tb"), "\"a\\u0009b\"");
/// assert_eq!(quote(&[0x61, 0xE2, 0x82, 0x41]), "\"a\u{FFFD}A\"");
/// assert_eq!(quote(&[b'x'; 41]), format!("\"{}...\"", "x".repeat(40)));
/// ```
#[must_use]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
pub fn quote<T: AsRef<[u8]> + ?Sized>(text: &T) -> String {
    let octets = text.as_ref();
    let shown = walk(octets, SHOWN).end;
    let more = shown < octets.len();
    written(&octets[..shown], "\"", if more { "...\"" } else { "\"" })
}

/// The name Unicode writes a code point by: `U+` and its upper-case hexadecimal digits, with
/// leading zeros to four and none beyond, as `U+0041`, `U+1F600` and `U+10FFFF`. A surrogate has
/// one as any other, `U+D800`.
///
/// ```
/// use ltr8_unicode_units::code_point_name;
///
/// assert_eq!(code_point_name(0x41), Ok("U+0041".into()));
/// assert!(code_point_name(0x11_0000).is_err());
/// ```
///
/// # Errors
///
/// [`OutOfRange`] for a value past U+10FFFF.
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
pub fn code_point_name(code_point: u32) -> Result<String, OutOfRange> {
    if code_point > 0x10_FFFF {
        return Err(OutOfRange::new());
    }
    // `U+` and the digits, which are four at least.
    let mut name = String::with_capacity(2 + digits(code_point).max(4));
    let _ = write!(name, "U+{code_point:04X}");
    Ok(name)
}
