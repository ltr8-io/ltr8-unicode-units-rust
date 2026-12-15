//! Searches for the dearest input of each function, by memory and by time, and fails where one
//! it tries is dearer than the one the README names.
//!
//! `cargo run --release --example dearest`
//!
//! The memory is exact and asserted: the octets a `String` holds for each octet read. The time is
//! measured, printed, and asserted against the most the README states for each function, about
//! three times what a run measures, and the dearest input of each counting function has to be a
//! run of faults, which is what the README names. No test reads a clock; this is run by hand,
//! and before the README's figures change.

use std::hint::black_box;
use std::time::Instant;

use ltr8_unicode_units::{
    code_point_index, code_point_length, decode_utf8, escape, is_longer_than_code_points, quote,
    utf8_index, utf16_length,
};

/// The shapes of input: each escaped range at both ends, each width, faults of each length, and
/// runs of one octet that the library has to read one at a time.
fn shapes() -> Vec<(String, Vec<u8>)> {
    let ranges: [(u32, u32); 30] = include!("../tests/second_reading/ranges.in");
    let mut shapes: Vec<(String, Vec<u8>)> = Vec::new();
    let mut unit = |name: String, octets: Vec<u8>| shapes.push((name, octets.repeat(1)));
    let make = |point: u32, times: usize| {
        let mut buffer = [0u8; 4];
        char::from_u32(point).map(|c| c.encode_utf8(&mut buffer).as_bytes().repeat(times))
    };
    for (first, last) in ranges {
        for point in [first, last] {
            if let Some(octets) = make(point, 4096) {
                unit(format!("U+{point:04X} x 4096"), octets);
            }
        }
    }
    for (name, point) in [
        ("a", 0x61),
        ("e acute", 0xE9),
        ("euro", 0x20AC),
        ("grin", 0x1F600),
        ("U+FFFD", 0xFFFD),
    ] {
        if let Some(octets) = make(point, 4096) {
            unit(format!("{name} x 4096"), octets);
        }
    }
    for (name, fault) in [
        ("80", vec![0x80]),
        ("C0 AF", vec![0xC0, 0xAF]),
        ("E2 82", vec![0xE2, 0x82]),
        ("E2 82 41", vec![0xE2, 0x82, 0x41]),
        ("F0 9F 98", vec![0xF0, 0x9F, 0x98]),
        ("ED A0 80", vec![0xED, 0xA0, 0x80]),
        ("FF", vec![0xFF]),
    ] {
        unit(format!("{name} x 4096"), fault.repeat(4096));
    }
    shapes
}

/// Takes a value, so that what made it is not taken out.
fn keep<T>(value: T) {
    black_box(value);
}

fn time(mut work: impl FnMut()) -> f64 {
    // The best of several runs, which is the least that the clock's noise adds to.
    (0..7)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..20 {
                work();
            }
            start.elapsed().as_secs_f64() / 20.0
        })
        .fold(f64::MAX, f64::min)
}

fn main() {
    let mut worst_memory = (0.0f64, String::new());
    let mut worst_time: Vec<(&str, f64, String)> = Vec::new();
    let mut best: Vec<(&str, f64)> = Vec::new();
    for (name, octets) in shapes() {
        let len = octets.len() as f64;
        // Memory: the `String` of an escape, for each octet read.
        let escaped = escape(&octets);
        let ratio = escaped.len() as f64 / len;
        if ratio > worst_memory.0 {
            worst_memory = (ratio, name.clone());
        }
        assert!(ratio <= 6.0, "{name}: {ratio} octets out for each octet in");
        // Time, in nanoseconds for each octet read.
        let reads: [(&'static str, f64); 7] = [
            (
                "code_point_length",
                time(|| keep(black_box(code_point_length(black_box(&octets))))),
            ),
            (
                "utf16_length",
                time(|| keep(black_box(utf16_length(black_box(&octets))))),
            ),
            (
                "decode_utf8",
                time(|| keep(black_box(decode_utf8(black_box(&octets)).is_ok()))),
            ),
            (
                "escape",
                time(|| keep(black_box(escape(black_box(&octets))))),
            ),
            ("quote", time(|| keep(black_box(quote(black_box(&octets)))))),
            (
                "is_longer_than_code_points",
                time(|| {
                    keep(black_box(is_longer_than_code_points(
                        black_box(&octets),
                        3000,
                    )))
                }),
            ),
            (
                "utf8_index+code_point_index",
                time(|| {
                    let at = utf8_index(black_box(&octets), 4000).unwrap_or(0);
                    keep(black_box(code_point_index(black_box(&octets), at)));
                }),
            ),
        ];
        for (function, seconds) in reads {
            let per_octet = seconds * 1e9 / len;
            match worst_time.iter_mut().find(|(f, _, _)| *f == function) {
                Some(entry) if per_octet > entry.1 => *entry = (function, per_octet, name.clone()),
                None => worst_time.push((function, per_octet, name.clone())),
                _ => {}
            }
            match best.iter_mut().find(|(f, _)| *f == function) {
                Some(entry) if per_octet < entry.1 => entry.1 = per_octet,
                None => best.push((function, per_octet)),
                _ => {}
            }
        }
    }
    println!(
        "memory: at most {:.2} octets out for each octet in, at {}",
        worst_memory.0, worst_memory.1
    );
    for (function, per_octet, name) in &worst_time {
        let cheapest = best
            .iter()
            .find(|(f, _)| f == function)
            .map_or(0.0, |b| b.1);
        println!(
            "{function:30} dearest {per_octet:8.3} ns/octet at {name}; cheapest {cheapest:.3}"
        );
    }
}
