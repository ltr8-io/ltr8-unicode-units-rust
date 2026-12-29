# ltr8-unicode-units-rust

Text counted and judged in Unicode's units, for Rust: code points, UTF-8 octets and UTF-16 units.
It also quotes text, for a caller's message, with one frozen set of escapes.

It is the Rust port of the ltr8-unicode-units project, one library in several languages, whose hub
is [ltr8-io/ltr8-unicode-units](https://github.com/ltr8-io/ltr8-unicode-units). The documentation of
the ltr8 libraries is published at https://ltr8.io.

The library holds no Unicode data that changes between versions, so it answers alike on every Rust
and moves to no new version of Unicode. It is `no_std`, has no dependency, and holds no `unsafe`.
Only the three functions that return a `String` need `alloc`, behind a feature that is on by
default.

## Requirements

Rust 1.85 or later, edition 2024.

```sh
cargo add ltr8-unicode-units
```

Or in `Cargo.toml`:

```toml
[dependencies]
ltr8-unicode-units = "1.0"
```

### Features

| Feature | Default | What it holds |
|---|---|---|
| `alloc` | on | `quote`, `escape` and `code_point_name`, which return a `String`, and the crate `alloc` they need |

The library is `no_std`. With the default features it links `alloc`, so a `no_std` program that
depends on it needs a global allocator. A program that counts, bounds, decodes and converts indexes
needs none, and takes the library without the feature:

```toml
[dependencies]
ltr8-unicode-units = { version = "1.0", default-features = false }
```

Then `quote`, `escape` and `code_point_name` are not there, and every other function answers as it
does with the feature. A dependent that sets nothing builds as it did. A library that depends on
this one and wants to stay free of an allocator should set `default-features = false` and offer its
own `alloc` feature that turns this one on, so that Cargo's union of features does not turn it on
for a dependent that never asked.

## A first look

```rust
use ltr8_unicode_units::{code_point_length, decode_utf8, quote, Utf8Reason};

// Octets that end inside a character: "h", "e acute", and half of a euro sign.
let octets = [0x68, 0xC3, 0xA9, 0xE2, 0x82];

// The code points of the text a decoder makes that writes one U+FFFD for each maximal subpart.
assert_eq!(code_point_length(&octets), 3);

let refused = decode_utf8(&octets).unwrap_err();
assert_eq!(refused.reason(), Utf8Reason::Truncated);
assert_eq!((refused.index(), refused.subpart_len()), (3, 2));

// A caller whose own message shows what was refused quotes it itself, and the quotation is
// bounded and escaped. The refusal holds none of the octets.
assert_eq!(quote(&octets), "\"h\u{E9}\u{FFFD}\"");
assert_eq!(quote("a\tb\u{202E}"), "\"a\\u0009b\\u202E\"");
```

## The public surface

Where a question reads octets that may be no UTF-8, it takes a `&[u8]`, and the functions that take
`&T where T: AsRef<[u8]> + ?Sized` take a `str`, a `String`, octets or a `Vec<u8>` alike. The two
bounds have a form for a `str` and a form for octets, as the Go's have two names. An index counts
octets, or code points where its name says so.

Where the host answers a question exactly, the library exports nothing, and the row names the host's
own expression. The suite holds that expression as it holds the library's.

| Question | Here |
|---|---|
| The code points in a `str` | the host: `text.chars().count()` |
| The code points in the text UTF-8 octets decode to | `code_point_length(octets: &[u8]) -> usize` |
| The UTF-16 units in the text UTF-8 octets decode to | `utf16_length(text: &T) -> usize` |
| The octets of a `str`'s UTF-8 | the host: `text.len()` |
| More than `max` code points in a `str` | `is_longer_than_code_points(text: &str, max: usize) -> bool` |
| More than `max` code points in the text UTF-8 octets decode to | `is_longer_than_code_points_bytes(octets: &[u8], max: usize) -> bool` |
| Fewer than `min` code points in a `str` | `is_shorter_than_code_points(text: &str, min: usize) -> bool` |
| Fewer than `min` code points in the text UTF-8 octets decode to | `is_shorter_than_code_points_bytes(octets: &[u8], min: usize) -> bool` |
| More, or fewer, octets of UTF-8 | the host: `text.len() > max`, `text.len() < min` |
| The text octets encode, or the refusal | `decode_utf8(octets: &[u8]) -> Result<&str, Utf8Error>` |
| Whether octets are UTF-8 | the host: `core::str::from_utf8(octets).is_ok()` |
| The refusal, its reason, its index, its maximal subpart | `Utf8Error`, `reason() -> Utf8Reason`, `index() -> usize`, `subpart_len() -> usize` |
| The quotation of a text or of octets | `quote(text: &T) -> String` |
| The escapes of a text or of octets | `escape(text: &T) -> String` |
| A code point's name | `code_point_name(code_point: u32) -> Result<String, OutOfRange>` |
| The UTF-16 index of a code point of a `str` | `utf16_index(text: &str, code_point_index: usize) -> Result<usize, OutOfRange>` |
| The code-point index of a UTF-16 unit of a `str` | `code_point_index_of_utf16(text: &str, utf16_index: usize) -> Result<usize, OutOfRange>` |
| The octet index of a code point of octets | `utf8_index(text: &T, code_point_index: usize) -> Result<usize, OutOfRange>` |
| The code-point index of an octet of octets | `code_point_index(text: &T, octet_index: usize) -> Result<usize, OutOfRange>` |
| The four steps over UTF-16 indexes | none: declared `utf16_steps` |
| The first lone surrogate of a text | none: a `str` holds none |

`Utf8Reason` is `InvalidStart`, `InvalidContinuation` and `Truncated`, and is
`#[non_exhaustive]`, as the refusal's fields are private. A minor version may add a reason; a caller
that matches every reason keeps a default arm. An index inside a character answers the
start of the character it falls in. A refusal holds nothing of the octets, so its message, which
states the reason, the index and, but for `INVALID_START`, the length of the maximal subpart, and
its `Debug` are safe to log.

## Conformance

The hub's conformance suite is asked of the library case by case, by `tests/hub`, at the commit that
`scripts/fetch-references.sh` pins, through the reader of case format version 3 that the Rust ports
share (`tests/reader/`). The port declares that it lacks four capabilities, and the hub's
`docs/differences.md` says why:

| Declaration | Cases it marks | Why |
|---|---:|---|
| `lone_surrogates` | 2,342 | a `str` holds no lone surrogate |
| `utf16_steps` | 1,552 | the steps read a UTF-16 index, and an index here counts octets |
| `first_lone_surrogate` | 243 | a `str` holds none to find |
| `negative_options` | 229 | a limit and an index are a `usize`, and a code point a `u32` |

A case that two declarations mark is counted under each, so the column does not sum to the cases
skipped: 3,136 of 11,535 are skipped, each once, and 8,399 run. Of the 4,539 cases of octets, 28
carry a negative option and are skipped, so 4,511 of them run. All 8,399 pass.

## Rules a newcomer meets

- **Ill-formed octets count one code point for each maximal subpart**, as section 3.9 of the Unicode
  Standard writes one U+FFFD for each. `E2 82 41` is two code points, the second `A`. A count of
  octets, or of the octets outside 80 to BF, is another number. Rust's `String::from_utf8_lossy`
  and `<[u8]>::utf8_chunks` make the same cuts, and the library takes its cuts from `utf8_chunks`;
  `core::str::from_utf8` and its `Utf8Error` take the index.
- **`Utf8Error` of `core` tells `TRUNCATED` from the other two, and no more.** The octet at
  `valid_up_to()` tells the other two apart: `C2` to `F4` is `InvalidContinuation`, any other
  `InvalidStart`.
- **The quotation is not `{:?}`, `escape_debug` or `escape_default`.** Those escape every
  unassigned code point, and the hosts part on the default ignorable ones: `escape_debug` of
  Rust 1.85 writes four of them as themselves (U+115F, U+1160, U+3164 and U+FFA0), and that of
  1.100.1 writes none. The escaped set is frozen: the controls, `"` and `\`, U+2028 and U+2029, the
  surrogates, the format characters of Unicode 16.0, the other default ignorable code points, and
  the ranges Unicode reserves for them. Every other code point is written as itself, so that every
  port and every Rust quotes alike at one version. `src/escaped.rs` is generated from the hub's
  table by `scripts/generate-escapes.py`, and CI holds it to the hub's list and to Unicode's
  categories (`scripts/check-escapes.py`).
- **A quotation shows 40 code points**, then `...` where more follow, and reads no more of the text.
- **A bound reads no more than it needs.** A text of `max` octets or fewer is no longer than `max`
  code points, and one of more than `4 * max` octets is longer: the length settles both, and no
  octet is read. Any other is read as far as the code point that decides, and three octets more of
  octets, and no octet after the deciding code point's first of a `str`.
- **Nothing is wrapped that the host answers.** `str::chars().count()`, `str::len()` and
  `core::str::from_utf8` are exact, and are what the table names.
- **A `char` cannot be a surrogate**, so `code_point_name` takes a `u32`, and refuses what is past
  U+10FFFF with `OutOfRange`. `utf16_index` and its sibling take a `&str`, which holds no lone
  surrogate; the case that a text holds one is not asked.
- **The library never panics at an index it has not judged.** A `&str` is sliced only where the
  library has found a boundary, and the octets are never sliced inside a sequence.

## What it costs

Measured by `cargo run --release --example dearest`, which searches each shape of input for the
dearest: each escaped range at both ends, each width of character, and runs of each fault. The
figures are of an Apple M-series machine, for a build for release. They are the dearest of several
runs, divided by the octets a call reads, not by the text. The example fails where any shape it
tries is dearer than twice the figure, so that another machine's clock does not fail it.

| Call | Time, at most | Dearest input | Allocates |
|---|---|---|---|
| `code_point_length`, `utf16_length` | 4 ns an octet read | a run of faults of two octets, `E0 80` or `F4 90` | nothing |
| `is_longer_than_code_points_bytes`, `is_shorter_than_code_points_bytes` | 4 ns an octet read | a run of faults of two octets | nothing |
| `is_longer_than_code_points` of a `&str` | 0.5 ns an octet read | a text of 40 or more characters of three octets, at a limit near a quarter of its length | nothing |
| `is_longer_than_code_points` of a `&str` of few octets | 20 ns a call | fewer than 64 octets read: the steps are many and short | nothing |
| `decode_utf8`, refused or not | 1 ns an octet read | text that is UTF-8; a refusal stops at the fault | nothing |
| `utf8_index` | 4 ns an octet read | a run of faults of two octets | nothing |
| `code_point_index` | 7 ns an octet read | a run of one-octet faults | nothing |
| `escape` | 10 ns an octet read | a run of three one-octet faults, each written as U+FFFD | one `String` |
| `quote` | 800 ns a call | any: it reads 40 code points and three octets more | one `String` |
| `code_point_name` | | | one `String` of 6 to 8 octets |

A bound of a `&str` counts the octets that are no continuation, eight at a time, in safe code, and
validates nothing, since a `str` is UTF-8. It reads no further than the first octet of the code
point that decides, in steps that each take as many octets as code points are still wanted. So the
cost is mostly the steps, 20 to 120 ns for a text of 40 to 300 characters of any width, and falls to
0.03 ns an octet read at 4,096 characters. `is_shorter_than_code_points` is read alike. The count
of a `str` is `text.chars().count()`, which takes 0.04 ns an octet; `code_point_length` of its
`as_bytes()` is the scan of octets, and takes the figure of its row.

Memory is the `String` of `escape` and nothing else: **at most six octets for each octet read**, at
U+0000, one octet written as `\u0000`, and the `String` is made once at the size it keeps.
A quotation is at most 365 octets. A refused decode allocates nothing, and costs no more than an
accepted one. The allocation test asserts each figure of this table.

## Building

```bash
./scripts/fetch-references.sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo build --locked --target thumbv7m-none-eabi
./scripts/test-lowest.sh
```

`CLAUDE.md` lists them with what each holds. The suite's reader needs git, and Python 3.13 or later
for the hub's tool: `python3`, or the one `LTR8_HUB_TOOLS_PYTHON` names. `LTR8_HUB_UNITS` names
another checkout of the hub, so that the library is tested on a change to the suite before the pin
moves.

## Issues and contributions

This repository is the Rust port of the ltr8-unicode-units project, whose hub is
[ltr8-io/ltr8-unicode-units](https://github.com/ltr8-io/ltr8-unicode-units). The ports agree on
`MAJOR.MINOR`, and the patch is each port's own. The documentation of the ltr8 libraries is
published at https://ltr8.io.

A problem with this library is reported at the hub's
[issues](https://github.com/ltr8-io/ltr8-unicode-units/issues); this repository takes no issues.
Pull requests are not accepted here: the ports must answer alike, so a change is made by the project
across every port at once, from an issue at the hub. The policy is the hub's
[CONTRIBUTING.md](https://github.com/ltr8-io/ltr8-unicode-units/blob/main/CONTRIBUTING.md).

## Origin

Written for [TSON](https://tson.io) (Typed Schema Object Notation), whose texts are bounded in code
points and UTF-8 octets. The TSON implementations for Java and TypeScript prepared the family of
ltr8 libraries, and this port was written from the hub's contract and its conformance suite, and
from what Rust's own standard library answers. The Java and the TypeScript ports were read for the
names of their surface, after this one passed the suite. It knows nothing of TSON and is useful
without it.

## Licence

Copyright (c) 2026, [Litterat Pty Ltd](https://litterat.io).

Apache License 2.0; see [LICENSE](LICENSE).
