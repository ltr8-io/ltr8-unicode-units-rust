//! What the crate promises: each function has the signature the surface lists, each type is plain
//! data that unwinds safely, and the crate depends on nothing and holds no `unsafe`.

use std::panic::{RefUnwindSafe, UnwindSafe};

use ltr8_unicode_units::{
    OutOfRange, Utf8Error, Utf8Reason, code_point_index, code_point_index_of_utf16,
    code_point_length, decode_utf8, is_longer_than_code_points, is_longer_than_code_points_bytes,
    is_shorter_than_code_points, is_shorter_than_code_points_bytes, utf8_index, utf16_index,
    utf16_length,
};
#[cfg(feature = "alloc")]
use ltr8_unicode_units::{code_point_name, escape, quote};

fn plain<T: Copy + Eq + core::hash::Hash + core::fmt::Debug + Send + Sync + Unpin>() {}
fn unwinds<T: UnwindSafe + RefUnwindSafe>() {}
fn an_error<T: core::error::Error + core::fmt::Display + Send + Sync + 'static>() {}

#[test]
fn each_type_is_plain_data() {
    plain::<Utf8Error>();
    plain::<Utf8Reason>();
    plain::<OutOfRange>();
    unwinds::<Utf8Error>();
    unwinds::<Utf8Reason>();
    unwinds::<OutOfRange>();
    an_error::<Utf8Error>();
    an_error::<OutOfRange>();
}

#[test]
fn each_size_is_small() {
    use core::mem::size_of;
    assert_eq!(size_of::<Utf8Reason>(), 1);
    assert_eq!(size_of::<Utf8Error>(), 24);
    assert_eq!(size_of::<OutOfRange>(), 0);
}

/// Each function has the signature that the hub's surface lists for it. The two bounds have a form
/// of a `str` and a form of octets, as Go's have two names.
#[test]
fn each_function_has_the_signature_the_surface_lists() {
    let _: fn(&[u8]) -> usize = code_point_length;
    let _: fn(&str) -> usize = utf16_length::<str>;
    let _: fn(&str, usize) -> bool = is_longer_than_code_points;
    let _: fn(&[u8], usize) -> bool = is_longer_than_code_points_bytes;
    let _: fn(&str, usize) -> bool = is_shorter_than_code_points;
    let _: fn(&[u8], usize) -> bool = is_shorter_than_code_points_bytes;
    let _: for<'a> fn(&'a [u8]) -> Result<&'a str, Utf8Error> = decode_utf8;
    #[cfg(feature = "alloc")]
    {
        let _: fn(&str) -> alloc_string::String = quote::<str>;
        let _: fn(&[u8]) -> alloc_string::String = escape::<[u8]>;
        let _: fn(u32) -> Result<alloc_string::String, OutOfRange> = code_point_name;
    }
    let _: fn(&str, usize) -> Result<usize, OutOfRange> = utf16_index;
    let _: fn(&str, usize) -> Result<usize, OutOfRange> = code_point_index_of_utf16;
    let _: fn(&[u8], usize) -> Result<usize, OutOfRange> = utf8_index::<[u8]>;
    let _: fn(&str, usize) -> Result<usize, OutOfRange> = code_point_index::<str>;
    // The octets' forms take a slice, and a `Vec`, an array and a boxed slice coerce to one.
    let text = String::from("a\u{E9}");
    let octets = text.clone().into_bytes();
    let array = *b"a\xC3\xA9";
    assert_eq!(code_point_length(text.as_bytes()), 2);
    assert_eq!(code_point_length(&octets), 2);
    assert_eq!(code_point_length(&array), 2);
    assert_eq!(code_point_length(octets.as_slice()), 2);
    assert_eq!(code_point_length(&Box::<[u8]>::from(&array[..])), 2);
    assert!(is_longer_than_code_points_bytes(&octets, 1));
    assert!(is_shorter_than_code_points_bytes(&array, 3));
    assert!(is_longer_than_code_points(&text, 1));
    assert!(is_shorter_than_code_points(&text[..], 3));
}

#[cfg(feature = "alloc")]
mod alloc_string {
    pub use std::string::String;
}

/// The modules are private, and the functions are the library's: the exports are exactly these.
#[test]
fn the_exports_are_exactly_the_surface() {
    let lib = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs")).unwrap();
    let exports: Vec<&str> = lib
        .lines()
        .filter(|line| line.starts_with("pub "))
        .collect();
    assert!(
        exports.iter().all(|line| line.starts_with("pub use ")),
        "{exports:?}"
    );
    let mut names: Vec<String> = Vec::new();
    let mut in_use = false;
    for line in lib.lines() {
        if line.starts_with("pub use ") {
            in_use = true;
        }
        if in_use {
            let list = line.rsplit('{').next().unwrap_or(line);
            for name in list.split(',') {
                let name = name
                    .trim_matches(|c: char| c == ';' || c == '}' || c.is_whitespace())
                    .rsplit("::")
                    .next()
                    .unwrap();
                if !name.is_empty() && !name.starts_with("pub use") && !name.contains(' ') {
                    names.push(name.to_owned());
                }
            }
            if line.ends_with(';') {
                in_use = false;
            }
        }
    }
    names.sort();
    let mut wanted = [
        "OutOfRange",
        "Utf8Error",
        "Utf8Reason",
        "code_point_index",
        "code_point_index_of_utf16",
        "code_point_length",
        "code_point_name",
        "decode_utf8",
        "escape",
        "is_longer_than_code_points",
        "is_longer_than_code_points_bytes",
        "is_shorter_than_code_points",
        "is_shorter_than_code_points_bytes",
        "quote",
        "utf16_index",
        "utf16_length",
        "utf8_index",
    ]
    .map(String::from);
    wanted.sort();
    assert_eq!(names, wanted);
}

/// The manifest names no dependency, and the library holds the line that forbids `unsafe`.
#[test]
fn the_crate_depends_on_nothing_and_holds_no_unsafe() {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    // A table that names dependencies in any form is refused but the one of the dev-dependencies:
    // `[dependencies.x]`, `[target.'cfg(unix)'.dependencies]` and `[build-dependencies]` alike.
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            assert!(
                !line.contains("dependencies") || line == "[dev-dependencies]",
                "a table of dependencies: {line}"
            );
        }
        assert!(
            !line.starts_with("dependencies"),
            "a key of dependencies: {line}"
        );
    }
    assert!(manifest.contains("[dev-dependencies]"));
    let lib = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs")).unwrap();
    assert!(lib.lines().any(|line| line == "#![forbid(unsafe_code)]"));
    assert!(lib.lines().any(|line| line == "#![no_std]"));
    // `alloc` is the one crate beside `core`, for the `String` of a quotation, and only where the
    // `alloc` feature, which is on by default, asks for it.
    let lines: Vec<&str> = lib.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == "extern crate alloc;")
        .unwrap();
    assert_eq!(lines[at - 1], "#[cfg(feature = \"alloc\")]");
    assert!(manifest.contains("[features]\ndefault = [\"alloc\"]\n"));
    assert!(manifest.lines().any(|line| line == "alloc = []"));
    assert!(!lib.lines().any(|line| line.starts_with("extern crate std")));
    // No file of the library holds the word, outside a comment.
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            let code = line.split("//").next().unwrap().replace("unsafe_code", "");
            assert!(!code.contains("unsafe"), "{}: {line}", path.display());
            assert!(!code.contains("std::"), "{}: {line}", path.display());
        }
    }
    // The lock lists the dev-dependencies too, so the one that reads the suite is the whole list.
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.lock")).unwrap();
    let first = lock.find("name = \"ltr8-unicode-units\"").unwrap();
    let block = &lock[first..];
    let block = &block[..block.find("\n\n").unwrap_or(block.len())];
    // The lock holds the manifest's version, whatever it is, and the one dependency.
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = "))
        .expect("the manifest's version");
    assert_eq!(
        block,
        format!(
            "name = \"ltr8-unicode-units\"\nversion = {version}\ndependencies = [\n \"serde_json\",\n]"
        )
    );
}
