//! Counts and judges text in Unicode's units, code points, UTF-8 octets and UTF-16 units, and
//! quotes text that was refused, for a message.
//!
//! - [`code_point_length`] and [`utf16_length`] count UTF-8 octets in code points and UTF-16 units.
//!   [`is_longer_than_code_points`] and [`is_shorter_than_code_points`] bound the code points of a
//!   `str`, and their `_bytes` forms those of octets.
//! - [`decode_utf8`] makes the text octets encode, or says why they are no UTF-8 by a
//!   [`Utf8Error`], with its [`Utf8Reason`], index and maximal subpart.
//! - [`quote`] and [`escape`] write a refused text for a message, by one frozen set of escapes, and
//!   [`code_point_name`] writes a code point's name.
//! - [`utf16_index`], [`code_point_index_of_utf16`], [`utf8_index`] and [`code_point_index`]
//!   convert an index between the units.
//!
//! A question over octets takes a `&[u8]`, or anything that gives its octets, and the two bounds
//! have a form for a `str` beside the one for octets. Octets that are not UTF-8 count one code
//! point for each maximal subpart, as Unicode section 3.9 writes one U+FFFD for each. The library
//! holds no Unicode data that changes between versions, and has no dependency.
//!
//! Where the host answers exactly, the library exports nothing: a count of a `str`'s code points
//! is `text.chars().count()`, its octets `text.len()`, whether octets are UTF-8
//! `core::str::from_utf8(octets).is_ok()`. The four steps over UTF-16 indexes have no host form
//! here, and the port declares `utf16_steps`.
//!
//! ```
//! use ltr8_unicode_units::{code_point_length, decode_utf8, quote};
//!
//! let octets = [0x68, 0xC3, 0xA9, 0xE2, 0x82];
//! assert_eq!(code_point_length(&octets), 3);
//! let refused = decode_utf8(&octets).unwrap_err();
//! assert_eq!((refused.index(), refused.subpart_len()), (3, 2));
//! assert_eq!(quote(&octets), "\"h\u{E9}\u{FFFD}\"");
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod count;
mod elements;
mod error;
mod escaped;
mod index;
mod quote;
mod utf8;

pub use count::{
    code_point_length, is_longer_than_code_points, is_longer_than_code_points_bytes,
    is_shorter_than_code_points, is_shorter_than_code_points_bytes, utf16_length,
};
pub use error::{OutOfRange, Utf8Error, Utf8Reason};
pub use index::{code_point_index, code_point_index_of_utf16, utf8_index, utf16_index};
pub use quote::{code_point_name, escape, quote};
pub use utf8::decode_utf8;

/// Runs the examples of the README as tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
