//! The two refusals of the library: octets that are no UTF-8, and a value outside its range.

use core::fmt;

/// Why octets are not UTF-8, by which check of Unicode's Table 3-7 the first sequence fails, its
/// octets read in order.
///
/// The names are those of the project's other ports, and [`Display`](fmt::Display) writes them.
///
/// A minor version may add a reason; a caller that matches every reason keeps a default arm. A
/// `match` on it names a wildcard:
///
/// ```compile_fail,E0004
/// use ltr8_unicode_units::Utf8Reason;
///
/// fn name(reason: Utf8Reason) -> &'static str {
///     match reason {
///         Utf8Reason::InvalidStart => "start",
///         Utf8Reason::InvalidContinuation => "continuation",
///         Utf8Reason::Truncated => "truncated",
///     }
/// }
/// ```
///
/// The same, with the wildcard that it asks for, compiles:
///
/// ```
/// use ltr8_unicode_units::Utf8Reason;
///
/// fn name(reason: Utf8Reason) -> &'static str {
///     match reason {
///         Utf8Reason::InvalidStart => "start",
///         Utf8Reason::InvalidContinuation => "continuation",
///         Utf8Reason::Truncated => "truncated",
///         _ => "another",
///     }
/// }
/// assert_eq!(name(Utf8Reason::Truncated), "truncated");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Utf8Reason {
    /// The octet begins no sequence: 80 to BF, which only continue one, C0, C1, or F5 to FF.
    InvalidStart,
    /// An octet after the first is outside the range the table gives it there.
    InvalidContinuation,
    /// The octets end inside a sequence whose octets so far the table admits.
    Truncated,
}

impl Utf8Reason {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::InvalidStart => "INVALID_START",
            Self::InvalidContinuation => "INVALID_CONTINUATION",
            Self::Truncated => "TRUNCATED",
        }
    }
}

impl fmt::Display for Utf8Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}

/// Octets that are not UTF-8: the reason, the index of the sequence's first octet, and the number
/// of octets in its maximal subpart.
///
/// It holds nothing of the octets, so its message, which states the reason, the index and, but
/// for `INVALID_START`, whose subpart is always one octet, the length, and its `Debug` are safe to
/// log. A caller who
/// wants to show the octets calls [`quote`](crate::quote) on them.
///
/// A program cannot make one, which a `compile_fail` doctest holds:
///
/// ```compile_fail,E0451
/// use ltr8_unicode_units::{Utf8Error, Utf8Reason};
///
/// let _ = Utf8Error { reason: Utf8Reason::Truncated, index: 0, subpart_len: 1 };
/// ```
///
/// One it is given is read by its methods, which is what compiles:
///
/// ```
/// let refused = ltr8_unicode_units::decode_utf8(&[0xC2]).unwrap_err();
/// assert_eq!((refused.index(), refused.subpart_len()), (0, 1));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Utf8Error {
    reason: Utf8Reason,
    index: usize,
    subpart_len: usize,
}

impl Utf8Error {
    pub(crate) const fn new(reason: Utf8Reason, index: usize, subpart_len: usize) -> Self {
        Self {
            reason,
            index,
            subpart_len,
        }
    }

    /// Why the octets are refused.
    #[must_use]
    pub const fn reason(&self) -> Utf8Reason {
        self.reason
    }

    /// The index of the first octet of the sequence refused, which counts octets.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }

    /// The number of octets in the sequence's maximal subpart, from 1 to 3. A caller who reads on
    /// from `index() + subpart_len()` skips exactly the octets that section 3.9 of Unicode
    /// replaces with one U+FFFD.
    #[must_use]
    pub const fn subpart_len(&self) -> usize {
        self.subpart_len
    }
}

impl fmt::Display for Utf8Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the octets are not UTF-8: {} at octet {}",
            self.reason.name(),
            self.index
        )?;
        // An octet that begins no sequence is a subpart of one octet always, so it is not said.
        if self.reason == Utf8Reason::InvalidStart {
            return Ok(());
        }
        write!(f, ", a maximal subpart of length {}", self.subpart_len)
    }
}

impl core::error::Error for Utf8Error {}

/// An index that is past the end of its text, or a value that is no code point.
///
/// It holds nothing of either, and a program cannot make one:
///
/// ```compile_fail,E0451
/// use ltr8_unicode_units::OutOfRange;
///
/// let _ = OutOfRange { _private: () };
/// ```
///
/// One that the library gives is matched, which compiles:
///
/// ```
/// use ltr8_unicode_units::{code_point_name, OutOfRange};
///
/// let refused: OutOfRange = code_point_name(0x11_0000).unwrap_err();
/// assert_eq!(refused, code_point_name(u32::MAX).unwrap_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OutOfRange {
    // Private, so that a caller cannot make one and a field can be added.
    _private: (),
}

impl OutOfRange {
    pub(crate) const fn new() -> Self {
        Self { _private: () }
    }
}

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad("the index or the value is out of range")
    }
}

impl core::error::Error for OutOfRange {}
