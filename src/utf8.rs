//! UTF-8: judging octets and making the text they encode.

use crate::error::{Utf8Error, Utf8Reason};

/// The text UTF-8 octets encode, or why they are not UTF-8.
///
/// The octets are judged as Unicode's Table 3-7 does, and the text borrows them. A U+FEFF that
/// begins the octets is kept. Whether octets are UTF-8 and nothing more is
/// `core::str::from_utf8(octets).is_ok()`, which answers alike.
///
/// ```
/// use ltr8_unicode_units::{decode_utf8, Utf8Reason};
///
/// assert_eq!(decode_utf8("a\u{20AC}".as_bytes()), Ok("a\u{20AC}"));
/// let refused = decode_utf8(&[0x61, 0xE2, 0x82, 0x41]).unwrap_err();
/// assert_eq!(refused.reason(), Utf8Reason::InvalidContinuation);
/// assert_eq!((refused.index(), refused.subpart_len()), (1, 2));
/// ```
///
/// # Errors
///
/// [`Utf8Error`] where the octets are not UTF-8, with the index of the first sequence refused.
pub fn decode_utf8(octets: &[u8]) -> Result<&str, Utf8Error> {
    match core::str::from_utf8(octets) {
        Ok(text) => Ok(text),
        Err(refused) => {
            let index = refused.valid_up_to();
            // `Utf8Error` of the standard library tells where the octets end inside a sequence
            // from every other fault, and no more: the octet where it fails tells the other two.
            let (reason, subpart_len) = match refused.error_len() {
                None => (Utf8Reason::Truncated, octets.len() - index),
                Some(length) => match octets.get(index) {
                    Some(0xC2..=0xF4) => (Utf8Reason::InvalidContinuation, length),
                    _ => (Utf8Reason::InvalidStart, length),
                },
            };
            Err(Utf8Error::new(reason, index, subpart_len))
        }
    }
}
