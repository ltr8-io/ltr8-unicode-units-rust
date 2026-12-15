//! Searches for the dearest input of each function, by memory and by time, and fails where one
//! it tries is dearer than the README says.
//!
//! `cargo run --release --example dearest`
//!
//! The memory is exact and asserted: the octets a `String` holds for each octet read. The time is
//! measured for each shape of input and divided by the octets the call reads, not by the whole
//! input: a call that reads to the end of the text reads all of it, a bound reads to the code
//! point that decides it and three octets more, and an index to the one it is asked for. A
//! quotation reads 40 code points at most whatever the text, so it is timed for the call. The
//! dearest shape of each function is printed, and the run fails where any shape is dearer than
//! TWICE the figure of ns that the README's table of costs gives that function (an octet read,
//! and for `quote` a call), so that another machine's clock does not fail it and a shape that is
//! dearer than the README says does. No test reads a clock; this is run by hand, and before
//! the README's figures change.

use std::hint::black_box;
use std::time::Instant;

use ltr8_unicode_units::{
    code_point_index, code_point_length, decode_utf8, escape, is_longer_than_code_points,
    is_longer_than_code_points_bytes, quote, utf8_index, utf16_length,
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
        ("E0 80", vec![0xE0, 0x80]),
        ("F4 90", vec![0xF4, 0x90]),
        ("F0 80", vec![0xF0, 0x80]),
        ("C2", vec![0xC2]),
        ("F5", vec![0xF5]),
        (
            "C2 C2 E2 82 F0 9F",
            vec![0xC2, 0xC2, 0xE2, 0x82, 0xF0, 0x9F],
        ),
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

/// The README's figure, in ns for each octet read, of a function: the number before ` ns` in the
/// row of the table of costs that names it.
fn readme_figure(readme: &str, function: &str) -> f64 {
    let name = if function.contains(' ') {
        function.to_string()
    } else {
        format!("`{function}`")
    };
    let row = readme
        .lines()
        .find(|line| line.starts_with('|') && line.contains(&name) && line.contains(" ns "))
        .unwrap_or_else(|| panic!("the README's table of costs has no row for {function}"));
    let before = row.split(" ns ").next().expect("a figure");
    before
        .rsplit(['|', ' '])
        .next()
        .and_then(|figure| figure.parse().ok())
        .unwrap_or_else(|| panic!("the README's row for {function} has no figure: {row}"))
}

/// The octets a call to a bound reads: to the end of the code point that decides it, and three
/// more, at most the whole text.
fn bound_reads(octets: &[u8], max: usize) -> usize {
    let end = utf8_index(octets, max + 1).unwrap_or(octets.len());
    (end + 3).min(octets.len())
}

fn main() {
    let readme = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("the README");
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
        // A limit that the length does not settle, at about half the code points. Where there is
        // none, a bound reads nothing, and is not timed.
        let code_points = code_point_length(&octets);
        let max = (code_points / 2).max(octets.len() / 4 + 1);
        let unsettled = max < code_points && octets.len() > max && octets.len() <= 4 * max;
        let at = utf8_index(&octets, code_points / 2).expect("an index");
        // Time, in seconds, and the octets read.
        let reads: [(&'static str, f64, f64); 8] = [
            (
                "code_point_length",
                time(|| keep(black_box(code_point_length(black_box(&octets))))),
                len,
            ),
            (
                "utf16_length",
                time(|| keep(black_box(utf16_length(black_box(&octets))))),
                len,
            ),
            (
                "decode_utf8",
                time(|| keep(black_box(decode_utf8(black_box(&octets)).is_ok()))),
                len,
            ),
            (
                "escape",
                time(|| keep(black_box(escape(black_box(&octets))))),
                len,
            ),
            (
                "quote",
                time(|| keep(black_box(quote(black_box(&octets))))),
                1.0,
            ),
            (
                "is_longer_than_code_points_bytes",
                time(|| {
                    keep(black_box(is_longer_than_code_points_bytes(
                        black_box(&octets),
                        black_box(max),
                    )))
                }),
                bound_reads(&octets, max) as f64,
            ),
            (
                "utf8_index",
                time(|| keep(black_box(utf8_index(black_box(&octets), code_points / 2)))),
                at as f64 + 3.0,
            ),
            (
                "code_point_index",
                time(|| keep(black_box(code_point_index(black_box(&octets), at)))),
                at as f64 + 3.0,
            ),
        ];
        for (function, seconds, read) in reads {
            if function == "is_longer_than_code_points_bytes" && !unsettled {
                continue;
            }
            let per_octet = seconds * 1e9 / read;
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
    let mut dearer = Vec::new();
    for (function, per_octet, name) in &worst_time {
        let cheapest = best
            .iter()
            .find(|(f, _)| f == function)
            .map_or(0.0, |b| b.1);
        let stated = readme_figure(&readme, function);
        println!(
            "{function:30} dearest {per_octet:8.3} ns at {name}; cheapest {cheapest:.3}; \
             README {stated}"
        );
        if *per_octet > 2.0 * stated {
            dearer.push(format!(
                "{function}: {per_octet:.3} ns at {name} is more than twice the README's {stated}"
            ));
        }
    }
    // A bound of a `&str` counts the octets that are no continuation in steps that shrink by the
    // leads found, so the dearest text is one where few are found early: a four-octet character
    // after a few of one. Only the shapes that are text are asked, each at the limits that the
    // length does not settle, from the least to the greatest below the count.
    let mut worst_text: Vec<(&str, f64, String)> = Vec::new();
    let mut text_shapes: Vec<(String, Vec<u8>)> = shapes();
    for lead in 0..=8 {
        for (name, point) in [("e acute", 0xE9), ("euro", 0x20AC), ("grin", 0x1F600)] {
            for times in [3usize, 40, 300, 4096] {
                let mut octets = "a".repeat(lead).into_bytes();
                let mut buffer = [0u8; 4];
                let one = char::from_u32(point)
                    .expect("a char")
                    .encode_utf8(&mut buffer);
                octets.extend(one.as_bytes().repeat(times));
                text_shapes.push((format!("{lead} of a, then {times} of {name}"), octets));
            }
        }
    }
    for (name, octets) in text_shapes {
        let Ok(text) = core::str::from_utf8(&octets) else {
            continue;
        };
        let code_points = text.chars().count();
        let least = text.len().div_ceil(4).max(1);
        let mut limits: Vec<usize> = (least..=(least + 4)).chain([code_points / 2]).collect();
        limits.extend((code_points.saturating_sub(4))..code_points);
        for max in limits {
            if !(max < code_points && text.len() > max && text.len() <= 4 * max) {
                continue;
            }
            // The octets read: to the first of the code point that decides.
            let reads = (utf8_index(text, max).expect("an index") + 1) as f64;
            let seconds = time(|| {
                keep(black_box(is_longer_than_code_points(
                    black_box(text),
                    black_box(max),
                )))
            });
            // Under 64 octets read a call's own cost is most of it, so it is stated for the call.
            let (function, per_octet) = if reads < 64.0 {
                (
                    "`is_longer_than_code_points` of a `&str` of few octets",
                    seconds * 1e9,
                )
            } else {
                (
                    "`is_longer_than_code_points` of a `&str`",
                    seconds * 1e9 / reads,
                )
            };
            match worst_text.iter_mut().find(|(f, _, _)| *f == function) {
                Some(entry) if per_octet > entry.1 => {
                    *entry = (function, per_octet, format!("{name}, limit {max}"));
                }
                None => worst_text.push((function, per_octet, format!("{name}, limit {max}"))),
                _ => {}
            }
        }
    }
    for (function, per_octet, name) in &worst_text {
        let stated = readme_figure(&readme, function);
        println!("{function:42} dearest {per_octet:8.3} ns at {name}; README {stated}");
        if *per_octet > 2.0 * stated {
            dearer.push(format!(
                "{function}: {per_octet:.3} ns at {name} is more than twice the README's {stated}"
            ));
        }
    }
    assert!(dearer.is_empty(), "{dearer:#?}");
}
