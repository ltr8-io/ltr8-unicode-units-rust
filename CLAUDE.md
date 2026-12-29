# ltr8-unicode-units — Unicode's units

A Rust library that counts and judges text in code points, UTF-8 octets and UTF-16 units, and quotes
text for a caller's message.

`src/elements.rs` walks octets as maximal subparts, `src/count.rs` counts and bounds, `src/utf8.rs`
decodes, `src/quote.rs` quotes, escapes and names, `src/index.rs` converts indexes,
`src/escaped.rs` is the frozen set of escapes (generated), `src/error.rs` the refusals, and
`src/lib.rs` the exports. `examples/dearest.rs` searches for the dearest input.

`README.md` is the account a consumer reads.

This repository is the Rust port of the ltr8-unicode-units project, one library in several
languages, managed from its hub, `../ltr8-unicode-units`
([ltr8-io/ltr8-unicode-units](https://github.com/ltr8-io/ltr8-unicode-units)). The hub holds what
every port shares:

- the issues, for every port: this repository takes none and keeps no list of outstanding work;
- `conformance/` — the suite that says the ports agree;
- `docs/surface.md` — each question's name in each language;
- `docs/differences.md` — the differences that are deliberate, and each port's declarations.

Rules that are the project's:

- **No port is the reference.** The Unicode Standard is. Where two ports differ is settled by
  reading section 3.9 and Table 3-7, and never by what another port answers.
- **Where the host answers exactly, the port exports nothing**: `str::chars().count()`,
  `str::len()` and `core::str::from_utf8` are the surface's rows. The four steps over UTF-16
  indexes have none, and the port declares `utf16_steps`.
- **A refusal is typed and holds nothing of the text**, a reason, an index and the length of a
  maximal subpart. A quotation, when asked for, is the library's own.
- **A change starts from an issue at the hub**, which a commit and a pull request name as
  `Refs ltr8-io/ltr8-unicode-units#N` and never close. No pull request is taken from outside the
  project (`CONTRIBUTING.md`).
- **The ports agree on `MAJOR.MINOR`, and the patch is this port's own.** 1.0.0 was released on
  2026-12-15, and `Cargo.toml` on `main` holds the next development version, `1.0.1-dev.0`. A
  release version is set only when the owner agrees it.
- **No runtime dependency.** Every other ltr8 library comes to depend on this one.

## Build

**This list is the CI job, in order** (`.github/workflows/ci.yml`).

```bash
./scripts/fetch-references.sh    # the hub's suite, at its pinned commit
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo build --locked --target thumbv7m-none-eabi    # a target with no standard library
cargo build --locked --target thumbv7m-none-eabi --no-default-features
cargo test --locked --no-default-features    # what is left without `alloc`
./scripts/test-no-alloc.sh    # a staticlib with no global allocator, and the control that fails
./scripts/test-lowest.sh    # the tests, on the oldest serde_json that Cargo.toml admits
HUB=.references/hubs/ltr8-unicode-units/conformance
python3 -I scripts/generate-escapes.py --check "$HUB/cases/README.md"
python3 -I scripts/check-escapes.py "$HUB/tools"
```

CI runs the job on Rust 1.85, the oldest `Cargo.toml` admits, and on the newest released. A
toolchain is named on the command line to run another: `cargo +1.85 test`. The suite is pinned by
its commit in `scripts/fetch-references.sh`, and moving it is a change like any other. **A suite
that is not fetched fails the tests**, and is never skipped. `LTR8_HUB_UNITS` names another checkout
of the hub, so that the port is tested on a change to the suite before the pin moves; a checkout at
another commit than the pin, or changed from its commit, is a fault and skips nothing.

The suite's reader is `tests/reader/`, the reader of case format version 3 that every Rust port
shares: its files are the same bytes in each, name no library, and are copied, never edited here
alone. `tests/hub/adapter.rs` is this port's adapter, the one file of the reader that names the
library, and `tests/hub/counts.rs` the figures of a run at the pin, which the run holds exactly;
`LTR8_WRITE_COUNTS=<file> cargo test --test hub` writes them after a change. The test `hub` has a
runner of its own, which runs every test or none: a filter, `--skip`, `--exact` and `--ignored` fail
the run, so a filter is given to one target, as `cargo test --test octets <filter>`. Its tests plant
wrong answers in the port's answers, in the README and, through the hub's own tool
(`conformance/tools/ltr8cases.py plant`), in a copy of the suite, and fail unless the reader fails;
and each hold of the reader, turned off by its name, is proved by a plant that passes only then
(`each_hold_turned_off_lets_a_plant_pass`). The hub's tool runs on the Python that
`LTR8_HUB_TOOLS_PYTHON` names, or `python3`, which must be 3.13 or later. A copy is made under the
temporary directory, which `TMPDIR` names. The test `hub` quotes, so it needs the `alloc` feature,
and takes about 30 seconds on two threads.

`[profile.test]` is optimized, since the tests go through every short sequence of octets. Overflow
checks stay on. **Time is measured, and no test holds a clock**: `cargo run --release --example
dearest` tries each shape of input, divides by the octets a call reads, and fails where a shape is
dearer than twice the README's figure. Run it again before the README's figures
change.

`Cargo.lock` is committed, so that a dependency's new version breaks no build here.

## A change

All work goes through a pull request: a branch off `main`, a pull request against `main`, and
nothing committed to `main` directly. A pull request of code is reviewed by someone who did not
write it. Whoever writes a change does not merge it.

Before a pull request, run these and report the results:

1. **The CI job, every step and in its order** (Build), on both versions of Rust. Count the tests
   that ran, and the suite's cases.
2. **A fix's test fails without the fix.** Undo the change in a copy, run the new test, watch it
   fail.
3. **Comments in every edited file say why, never what** (Conventions).
4. **`README.md` and `CHANGELOG.md` say what the library now does**, where a caller can see the
   change.
5. **Each invariant below still names the test that holds it**, and each is broken once, in a copy,
   to see that test fail.
6. **A change to the surface** is a change to the hub's `docs/surface.md` too.

A commit ends with `Refs ltr8-io/ltr8-unicode-units#N`, then the co-author line. CI is matched to
the head commit: `gh run list --commit "$(git rev-parse HEAD)"`.

## Releasing

A release waits for the owner's word, and publishing is the owner's own act. A published version is
permanent: crates.io makes a version public at once and holds nothing for a review, and a yank
stops new dependents and deletes nothing. So the owner approves before it is published:

1. The change that sets the version (`release/1.0.0`) is merged, and CI is green for its merge
   commit on `main`, matched by SHA. That commit is tagged `v1.0.0`.
2. The owner reviews `cargo package --list`, which names the files of the archive, and the archive
   itself in `target/package/`, which `cargo package --locked` writes.
3. From the tagged merge commit, the owner runs `cargo publish --locked` by hand with a token of
   their own. crates.io has no pending publisher, so the first version cannot be published by a
   workflow, and nothing but publishing takes the name.
4. Trusted publishing and `release.yml`, on a pushed tag `v*`, follow for the second version, as
   `docs/port-setup.md` of ltr8-io-standards lists under Rust, Release.

## Conventions

- No runtime dependency, and `serde_json` the only dev-dependency, at 1.0.30, the oldest that is
  tested (`scripts/test-lowest.sh`). `#![no_std]`, with `alloc` for the `String` of `quote`,
  `escape` and `code_point_name`, behind the `alloc` feature (on by default), and no unsafe code in
  the library, which `src/lib.rs` forbids by a line a test requires
  (`the_crate_depends_on_nothing_and_holds_no_unsafe`). `Cargo.toml` denies it elsewhere, and
  `tests/allocations.rs` and `tests/reads.rs` alone allow it, for an allocator that counts and for
  memory that faults.
- **A comment says why, never what.** Present tense, current contract: no dates, no "used to", no
  "no longer". The public surface is the one place a comment says what.
- A behaviour is pinned by a test that asserts results exactly: the whole answer, not that it
  contains or is shorter than.
- No literal control, BOM, NEL, LS or PS character in source or tests: an escape.
- Prose wraps at 100 columns, tables and URLs apart, in `CLAUDE.md`, `NOTICE` and the workflow too.
  `rustfmt` wraps no comment, so the length of one is checked by hand.
- **The host decides which octets are UTF-8**: `core::str::from_utf8` and `utf8_chunks`. The
  differential test holds them, on each Rust CI runs, to the rows of Table 3-7.
- **The escaped set is never taken from the host.** `src/escaped.rs` is written by
  `scripts/generate-escapes.py` and is not edited.

## Invariants

Each is easy to break silently; the test that holds it is named.

- **Every case of the hub's suite runs and passes, but the 3,136 that the port declares it lacks**
  (`lone_surrogates`, `utf16_steps`, `first_lone_surrogate`, `negative_options`). Of the 4,539
  cases of `octets`, 28 carry a negative option and are skipped, and 4,511 run. The cases judged,
  those each declaration skips, and each question asked are held exactly to `tests/hub/counts.rs`,
  so a change of the pin changes them (`the_suite_passes`), and the README's table of capabilities
  is held to its figures (`tests/readme.rs`). Each plant of the hub's tool is found
  (`each_plant_of_the_hub_s_tool_fails`), and so is each hold of the reader turned off
  (`each_hold_turned_off_lets_a_plant_pass`). An option the reader does not know, an unknown
  member of a case, a README whose tables part from the adapter's listing, and a checkout at
  another commit than the pin are each a fault of the run and never a skip (`tests/reader/`).
- **A bound has a form of a `&str` and a form of octets**, as the Go's have two names. The `&str`
  forms, `is_longer_than_code_points` and `is_shorter_than_code_points`, count the octets that are
  no continuation, eight at a time, and validate nothing; the `_bytes` forms keep the scan of
  maximal subparts. Both answer alike over every valid text (`tests/text.rs`, and `check` of
  `tests/octets.rs`), and a `&str` form reads no further than the first octet of the code point
  that decides
  (`a_bound_of_a_str_reads_as_far_as_the_first_octet_of_the_code_point_that_decides_it`).
  `code_point_length` takes octets; a `str`'s count is the host's.
- **Ill-formed octets count one code point a maximal subpart, as Table 3-7 reads them**, over every
  sequence of one and two octets, of three led by 80 or more, and the edges of every row in every
  place (`tests/octets.rs`, all its tests), and in every window of a long text
  (`long_octets_are_bounded_at_every_limit_as_the_table_reads_them`).
- **The reason of a refusal is told by the octet at `valid_up_to()`**, `C2` to `F4` a continuation
  (`every_sequence_of_one_and_two_octets_is_read_as_the_table_reads_it`).
- **The escaped set is the hub's**, over every code point
  (`every_code_point_is_escaped_where_the_hubs_set_says`), the form of an escape
  (`the_form_of_an_escape_is_four_digits_to_ffff_and_none_beyond_without_leading_zeros`), and in CI
  `scripts/generate-escapes.py --check` and `scripts/check-escapes.py`.
- **A quotation shows 40 code points** and reads no more
  (`a_quotation_shows_forty_code_points_and_dots_where_more_follow`,
  `a_quotation_reads_forty_code_points_and_three_octets_more`).
- **A bound reads nothing where the length settles it, and otherwise no more than the code points
  that decide it and three octets** (`a_length_that_settles_a_bound_reads_nothing`,
  `a_bound_reads_the_code_points_that_decide_it_and_three_octets_more`), by memory that faults, not
  by a clock. An index conversion reads as far as the index and three octets
  (`an_index_conversion_reads_as_far_as_the_index_and_three_octets_more`).
- **A count, a bound, an index and a decode allocate nothing, refused or not; a quotation, an
  escape and a name allocate once, at the size they keep, and an escape holds at most six octets for
  each octet read** (`what_the_library_allocates_is_counted`, `tests/readme.rs`). The counter is
  the counting thread's own, so no thread of the harness is in a count
  (`an_allocation_on_another_thread_is_not_counted`).
- **A refusal says what it says and holds nothing of the text**: each message and each `Debug` is
  compared whole (`a_refusal_of_octets_says_what_and_where`,
  `a_refusal_states_the_length_of_its_subpart_for_each_length`,
  `a_refusal_holds_nothing_of_the_text_whatever_it_is`,
  `a_value_out_of_range_says_so_and_holds_nothing`).
- **`Utf8Reason` is `#[non_exhaustive]`, which a `compile_fail,E0004` doctest holds, and the
  fields of `Utf8Error` and `OutOfRange` are private, held by a `compile_fail,E0451` doctest each**.
  The `Utf8Reason` one has a twin that differs by the line under test, a wildcard arm. The other
  two are each beside a doctest that compiles and reads the same type through its methods. That
  is no twin, for a literal that compiles would be the break itself.
- **The exports are exactly the surface, and each function has its signature**
  (`the_exports_are_exactly_the_surface`, `each_function_has_the_signature_the_surface_lists`), and
  every public type is plain data (`each_type_is_plain_data`, `each_size_is_small`).
- **The library has no dependency and needs no standard library**
  (`the_crate_depends_on_nothing_and_holds_no_unsafe`): CI builds for `thumbv7m-none-eabi`.
- **With `default-features = false` the library needs no allocator.** The `alloc` feature holds
  `quote`, `escape`, `code_point_name`, the table of escapes and `extern crate alloc`, and nothing
  else (`the_crate_depends_on_nothing_and_holds_no_unsafe` holds the gate on the line). A build of
  the library alone cannot show it, for an `rlib` is not checked for an allocator, so
  `scripts/test-no-alloc.sh` links a `no_std` staticlib that calls `code_point_length`, and builds
  the same program with the default features to see it fail for want of an allocator. A new
  function that returns an owned value goes behind the feature, and its tests with it
  (`#[cfg(feature = "alloc")]`), and a function that does not never does.
