//! A bound, a quotation and an index conversion read no further than their answer needs, held by
//! memory that faults: the octets are made over pages of which all but the first are unreadable,
//! so a read past what the answer needs ends the process. The test runs each in a child process of
//! its own, so that a fault is a failure of the test and not the end of the run.
//!
//! The text is made over the unreadable memory, so the slice that the library is given holds
//! octets that may not be read. The library has no hook for it, and a test of the same code asks
//! only what a caller asks.

#![allow(unsafe_code)]
#![cfg(unix)]

mod second_reading;

use std::process::Command;

use ltr8_unicode_units::{
    code_point_index, is_longer_than_code_points, is_shorter_than_code_points, quote, utf8_index,
};
use second_reading::read;

unsafe extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut u8;
    fn mprotect(addr: *mut u8, len: usize, prot: i32) -> i32;
    fn munmap(addr: *mut u8, len: usize) -> i32;
    fn getpagesize() -> i32;
}

const PROT_NONE: i32 = 0;
const PROT_READ_WRITE: i32 = 3;
const MAP_PRIVATE: i32 = 2;
#[cfg(target_os = "macos")]
const MAP_ANONYMOUS: i32 = 0x1000;
#[cfg(not(target_os = "macos"))]
const MAP_ANONYMOUS: i32 = 0x20;

/// Octets, of which the first `readable`, rounded up to a page, may be read and the rest may not.
struct Guarded {
    base: *mut u8,
    mapped: usize,
    length: usize,
}

impl Guarded {
    /// `octets` laid out so that the octet at `readable` is the first of unreadable memory. A
    /// length of a page or more is held on a page boundary, so `readable` is rounded down to one:
    /// the texts here are laid so that it falls in the page after the text's start.
    fn new(octets: &[u8], readable: usize) -> Self {
        let page = unsafe { getpagesize() } as usize;
        let mapped = (octets.len() + 2 * page).div_ceil(page) * page;
        let base = unsafe {
            mmap(
                core::ptr::null_mut(),
                mapped,
                PROT_READ_WRITE,
                MAP_PRIVATE | MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        assert!(base as isize != -1, "mmap failed");
        // The octets end where the readable part ends, so the page after it holds the rest.
        let start = (readable.div_ceil(page) * page).saturating_sub(readable);
        // `start` places the octet at `readable` on the last readable octet's page boundary.
        let at = unsafe { base.add(start) };
        unsafe { core::ptr::copy_nonoverlapping(octets.as_ptr(), at, octets.len()) };
        // From the page that holds the octet at `readable` on, nothing may be read.
        let guard = unsafe { at.add(readable) };
        assert_eq!(guard as usize % page, 0, "the guard is on a page boundary");
        let rest = mapped - (guard as usize - base as usize);
        assert_eq!(unsafe { mprotect(guard, rest, PROT_NONE) }, 0);
        Self {
            base: at,
            mapped,
            length: octets.len(),
        }
    }

    fn octets(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.base, self.length) }
    }
}

impl Drop for Guarded {
    fn drop(&mut self) {
        // The mapping begins at or before `base`, within one page.
        let page = unsafe { getpagesize() } as usize;
        let start = (self.base as usize) / page * page;
        unsafe { munmap(start as *mut u8, self.mapped) };
    }
}

/// Runs `body` in a child process of this test binary. A fault in the child fails the test.
fn in_a_child(test: &str, body: impl FnOnce()) {
    if std::env::var_os("UNITS_READS_CHILD").is_some() {
        body();
        return;
    }
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--test-threads", "1"])
        .env("UNITS_READS_CHILD", "1")
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "{test} read what it should not: {:?}\n{}",
        status.status,
        String::from_utf8_lossy(&status.stdout)
    );
}

/// The end of the first `n` code points of the octets, which are the octets that decide an answer
/// about the `n`th.
fn end_of(octets: &[u8], n: usize) -> usize {
    read(octets)
        .get(n.wrapping_sub(1))
        .map_or(0, |element| element.start + element.len)
}

/// How many octets after the last code point that decides it a read may touch.
const SLACK: usize = 3;

/// A text of `unit` repeated, of a length that is more than its limit and no more than four times.
fn repeated(unit: &[u8], times: usize) -> Vec<u8> {
    unit.repeat(times)
}

const UNITS: [&[u8]; 6] = [
    b"a",
    "\u{E9}".as_bytes(),
    "\u{20AC}".as_bytes(),
    "\u{1F600}".as_bytes(),
    &[0xE2, 0x82],
    &[0xFF],
];

#[test]
fn a_bound_reads_the_code_points_that_decide_it_and_three_octets_more() {
    in_a_child(
        "a_bound_reads_the_code_points_that_decide_it_and_three_octets_more",
        || {
            let mixed: &[u8] = "a\u{E9}\u{20AC}\u{1F600}\u{FFFD}".as_bytes();
            let mut deciding_cases = 0;
            for unit in UNITS
                .into_iter()
                .chain([mixed, &[0xF0, 0x9F, 0x98, b'a', 0xFF, 0xE0, 0x80]])
            {
                for max in [1usize, 2, 3, 5, 17, 100, 1000] {
                    // As many repeats as hold more than `max` code points in at most `4 * max`
                    // octets,
                    // where the length alone does not settle the bound.
                    let per = read(unit).len();
                    let times = (max / per + 2).max(max.div_ceil(per) + 1);
                    let octets = repeated(unit, times);
                    let total = read(&octets).len();
                    if total <= max || octets.len() > 4 * max || octets.len() <= max {
                        continue;
                    }
                    // Longer than `max`: decided by the code point after the first `max`.
                    let readable = (end_of(&octets, max + 1) + SLACK).min(octets.len());
                    let guarded = Guarded::new(&octets, readable);
                    assert!(is_longer_than_code_points(guarded.octets(), max));
                    deciding_cases += 1;
                    // Shorter than `min`, which the text is not: decided by the `min`th code point.
                    let min = max + 1;
                    if octets.len() > 4 * (min - 1) || total < min {
                        continue;
                    }
                    let readable = (end_of(&octets, min) + SLACK).min(octets.len());
                    let guarded = Guarded::new(&octets, readable);
                    assert!(!is_shorter_than_code_points(guarded.octets(), min));
                    deciding_cases += 1;
                }
            }
            assert!(deciding_cases >= 40, "{deciding_cases}");
        },
    );
}

#[test]
fn a_length_that_settles_a_bound_reads_nothing() {
    in_a_child("a_length_that_settles_a_bound_reads_nothing", || {
        let octets = vec![b'a'; 5000];
        // Not longer than a limit of the length, and longer than one under a quarter of it.
        let guarded = Guarded::new(&octets, 0);
        assert!(!is_longer_than_code_points(guarded.octets(), 5000));
        assert!(!is_longer_than_code_points(guarded.octets(), usize::MAX));
        assert!(is_longer_than_code_points(guarded.octets(), 1249));
        assert!(is_shorter_than_code_points(guarded.octets(), 5001));
        assert!(!is_shorter_than_code_points(guarded.octets(), 1250));
        assert!(!is_shorter_than_code_points(guarded.octets(), 0));
    });
}

#[test]
fn a_quotation_reads_forty_code_points_and_three_octets_more() {
    in_a_child(
        "a_quotation_reads_forty_code_points_and_three_octets_more",
        || {
            for unit in UNITS {
                let octets = repeated(unit, 400);
                let readable = end_of(&octets, 40) + SLACK;
                let guarded = Guarded::new(&octets, readable);
                let quoted = quote(guarded.octets());
                assert!(quoted.ends_with("...\""), "{quoted}");
            }
        },
    );
}

#[test]
fn an_index_conversion_reads_as_far_as_the_index_and_three_octets_more() {
    in_a_child(
        "an_index_conversion_reads_as_far_as_the_index_and_three_octets_more",
        || {
            for unit in UNITS {
                let octets = repeated(unit, 600);
                for index in [0usize, 1, 2, 7, 40, 300] {
                    let readable = (end_of(&octets, index) + SLACK).min(octets.len());
                    let guarded = Guarded::new(&octets, readable);
                    assert_eq!(
                        utf8_index(guarded.octets(), index),
                        Ok(end_of(&octets, index))
                    );
                    // The code point at an octet index reads the code point it falls in.
                    let at = end_of(&octets, index);
                    let readable = (at + 4).min(octets.len());
                    let guarded = Guarded::new(&octets, readable);
                    assert_eq!(code_point_index(guarded.octets(), at), Ok(index));
                }
            }
        },
    );
}
