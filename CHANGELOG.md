# Changelog

What each version of `ltr8-unicode-units` changed. The versions are the project's, the same in
every port.

## Unreleased

## 1.0.0 - 2026-12-15

The first release.

- Added: the first implementation, written from the hub's contract and suite
  (ltr8-io/ltr8-unicode-units#12). It counts UTF-8 octets in code points and UTF-16 units, bounds a
  count of a `str` by its octets that are no continuation and a count of octets by their maximal
  subparts, judges octets by Unicode's Table 3-7 with the reason, index and maximal subpart of a
  refusal, quotes text for a message by one frozen set of escapes, names a code point, and converts
  an index between code points, UTF-16 units and octets.
