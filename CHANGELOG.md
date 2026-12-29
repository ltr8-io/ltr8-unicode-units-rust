# Changelog

What each version of `ltr8-unicode-units` changed. Its `MAJOR.MINOR` is the project's, the same in
every port; its patch is this port's own.

## Unreleased

- The tests read the hub's suite at version 3 of the case format, through the reader the Rust ports
  share (Refs ltr8-io/ltr8-io-standards#99). The published crate is unchanged by it.

## 1.0.1 - 2026-12-16

- Added: the `alloc` feature, on by default, which holds `quote`, `escape` and `code_point_name`,
  the three functions that return a `String`, and the `alloc` crate they need
  (ltr8-io/ltr8-unicode-units#30). A program with no global allocator takes the library with
  `default-features = false` and keeps every count, bound, decode and index conversion. A
  dependent that sets nothing builds and answers as it did. The one dependent it breaks is one that
  already set `default-features = false` against 1.0.0 and quotes: it adds `features = ["alloc"]`.

## 1.0.0 - 2026-12-15

The first release.

- Added: the first implementation, written from the hub's contract and suite
  (ltr8-io/ltr8-unicode-units#12). It counts UTF-8 octets in code points and UTF-16 units, bounds a
  count of a `str` by its octets that are no continuation and a count of octets by their maximal
  subparts, judges octets by Unicode's Table 3-7 with the reason, index and maximal subpart of a
  refusal, quotes text for a message by one frozen set of escapes, names a code point, and converts
  an index between code points, UTF-16 units and octets.
