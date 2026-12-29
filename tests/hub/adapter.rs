//! What ltr8-unicode-units states to the shared reader of case format version 3: its functions,
//! each a format of the hub's, what each is asked under a case's options, its refusals, and the
//! figures of a run of the hub's suite. This is the one file of the suite's reader that names the
//! library.

use ltr8_unicode_units::{
    OutOfRange, Utf8Error, Utf8Reason, code_point_index, code_point_index_of_utf16,
    code_point_length, code_point_name, decode_utf8, escape, is_longer_than_code_points,
    is_longer_than_code_points_bytes, is_shorter_than_code_points,
    is_shorter_than_code_points_bytes, quote, utf8_index, utf16_index, utf16_length,
};
use std::any::type_name;

use serde_json::{Value, json};

#[path = "counts.rs"]
mod counts;

use crate::asks;
use crate::reader::adapter::{
    Adapter, Kind, Listing, Made, Options, Pin, PortError, Refusal, Said, Section, Shape, Sure,
    Unstated, boolean_shape, integer_shape, text_shape,
};
use crate::reader::json::Json;
use crate::reader::judge::{Asks, Format};

/// The options of a case as the library's functions take them: it has no format of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub max: usize,
    pub min: usize,
    pub index: usize,
    pub code_point: u32,
}

impl Asked {
    fn max(&self) -> usize {
        self.max
    }

    fn min(&self) -> usize {
        self.min
    }
}

/// The options as the functions take them. Each is a `usize`, or a `u32` for a code point, and
/// none holds a value below 0: the port declares `negative_options`.
fn made(options: Option<&Options>) -> Made<Asked> {
    let mut asked = Asked::default();
    for (name, value) in options.into_iter().flatten() {
        let Some(number) = value.as_i64() else {
            return Made::Unstated(Unstated::OfType {
                option: "an option",
                why: "an option of this library is an integer",
            });
        };
        if number < 0 {
            return Made::Unstated(Unstated::BelowZero { ty: "usize" });
        }
        let number = number as u64;
        match name.as_str() {
            "max" => asked.max = number as usize,
            "min" => asked.min = number as usize,
            "index" => asked.index = number as usize,
            "code_point" => asked.code_point = number as u32,
            _ => {}
        }
    }
    Made::Format(asked)
}

impl PortError for Utf8Error {
    fn said(&self) -> Said {
        let name = match self.reason() {
            Utf8Reason::InvalidStart => "INVALID_START",
            Utf8Reason::InvalidContinuation => "INVALID_CONTINUATION",
            Utf8Reason::Truncated => "TRUNCATED",
            _ => "a reason the adapter does not name",
        };
        Said::new(Kind::Syntax, name).index(self.index())
    }
}

impl PortError for OutOfRange {
    fn said(&self) -> Said {
        Said::new(Kind::Syntax, "OUT_OF_RANGE")
    }
}

fn refusals() -> Vec<Refusal> {
    vec![
        Refusal {
            kind: Kind::Syntax,
            type_name: "Utf8Error",
            variant: "Utf8Error",
            names: &[],
            stands: false,
        },
        Refusal {
            kind: Kind::Syntax,
            type_name: "OutOfRange",
            variant: "OutOfRange",
            names: &[],
            stands: false,
        },
    ]
}

fn listing(options: &[(&'static str, Shape)], reasons: &[(&'static str, bool)]) -> Listing {
    Listing {
        options: options.to_vec(),
        reasons: reasons.to_vec(),
        reads_text: true,
        ..Listing::default()
    }
}

fn count_of(value: &Json) -> Result<usize, &'static str> {
    value
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("no count")
}

fn whether_of(value: &Json) -> Result<bool, &'static str> {
    value.as_bool().ok_or("no boolean")
}

fn text_of(value: &Json) -> Result<String, &'static str> {
    value.as_str().map(str::to_string).ok_or("no text")
}

fn found_of(value: &Json) -> Result<Option<u64>, &'static str> {
    match value {
        Value::Object(map) if map.is_empty() => Ok(None),
        Value::Object(map) => map
            .get("index")
            .and_then(Value::as_u64)
            .map(Some)
            .ok_or("no index"),
        _ => Err("no object"),
    }
}

fn count_fields(v: &usize) -> Json {
    json!(v)
}

fn whether_fields(v: &bool) -> Json {
    json!(v)
}

fn text_fields(v: &String) -> Json {
    json!(v)
}

fn found_fields(v: &Option<u64>) -> Json {
    match v {
        Some(index) => json!({ "index": index }),
        None => json!({}),
    }
}

fn count_format(name: &'static str) -> Format<Asked, usize> {
    let mut l = listing(&[], &[]);
    l.value = Some(integer_shape);
    Format::new(name, l, made, count_of, count_fields)
}

fn bound_format(name: &'static str, option: &'static str) -> Format<Asked, bool> {
    let mut l = listing(&[(option, integer_shape)], &[]);
    l.value = Some(boolean_shape);
    Format::new(name, l, made, whether_of, whether_fields)
}

fn text_format(name: &'static str, l: Listing) -> Format<Asked, String> {
    let mut l = l;
    l.value = Some(text_shape);
    Format::new(name, l, made, text_of, text_fields)
}

fn index_format(name: &'static str) -> Format<Asked, usize> {
    let mut l = listing(&[("index", integer_shape)], &[("OUT_OF_RANGE", false)]);
    l.value = Some(integer_shape);
    let mut f = Format::new(name, l, made, count_of, count_fields);
    f.refusals = refusals();
    f
}

fn code_points() -> Box<dyn Asks> {
    let mut f = count_format("code-points");
    f.reads
        .push(asks!(read_octets, count_fields => |f, t| code_point_length(t).sure()));
    f.reads.push(
        asks!(read_str, count_fields => |f, t| str::chars(t).count().sure())
            .of_host(type_name::<str>()),
    );
    Box::new(f)
}

fn utf16_units() -> Box<dyn Asks> {
    let mut f = count_format("utf16-units");
    f.reads
        .push(asks!(read_octets, count_fields => |f, t| utf16_length(t).sure()));
    Box::new(f)
}

fn utf8_octets() -> Box<dyn Asks> {
    let mut f = count_format("utf8-octets");
    f.reads.push(
        asks!(read_str, count_fields => |f, t| str::len(t).sure()).of_host(type_name::<str>()),
    );
    Box::new(f)
}

fn code_points_more_than() -> Box<dyn Asks> {
    let mut f = bound_format("code-points-more-than", "max");
    f.reads.push(
        asks!(read_str, whether_fields => |f, t| is_longer_than_code_points(t, f.max).sure()),
    );
    f.reads.push(
        asks!(read_octets, whether_fields => |f, t| is_longer_than_code_points_bytes(t,
        f.max).sure()),
    );
    Box::new(f)
}

fn code_points_fewer_than() -> Box<dyn Asks> {
    let mut f = bound_format("code-points-fewer-than", "min");
    f.reads.push(
        asks!(read_str, whether_fields => |f, t| is_shorter_than_code_points(t, f.min).sure()),
    );
    f.reads.push(
        asks!(read_octets, whether_fields => |f, t| is_shorter_than_code_points_bytes(t,
        f.min).sure()),
    );
    Box::new(f)
}

fn utf8_octets_more_than() -> Box<dyn Asks> {
    let mut f = bound_format("utf8-octets-more-than", "max");
    f.reads.push(
        asks!(read_str, whether_fields => |f, t| str::len(t).gt(&Asked::max(f)).sure())
            .of_host(type_name::<str>()),
    );
    Box::new(f)
}

fn utf8_octets_fewer_than() -> Box<dyn Asks> {
    let mut f = bound_format("utf8-octets-fewer-than", "min");
    f.reads.push(
        asks!(read_str, whether_fields => |f, t| str::len(t).lt(&Asked::min(f)).sure())
            .of_host(type_name::<str>()),
    );
    Box::new(f)
}

fn first_lone_surrogate() -> Box<dyn Asks> {
    let mut l = listing(&[], &[]);
    l.value = Some(|v| found_of(v).is_ok());
    Box::new(Format::new(
        "first-lone-surrogate",
        l,
        made,
        found_of,
        found_fields,
    ))
}

fn utf8_text() -> Box<dyn Asks> {
    let l = listing(
        &[],
        &[
            ("INVALID_START", true),
            ("INVALID_CONTINUATION", true),
            ("TRUNCATED", true),
        ],
    );
    let mut f = text_format("utf8-text", l);
    f.reads
        .push(asks!(read_octets, text_fields => |f, t| decode_utf8(t).map(str::to_string)));
    f.refusals = refusals();
    f.reaches = vec!["Utf8Reason"];
    Box::new(f)
}

fn utf8_maximal_subpart() -> Box<dyn Asks> {
    let mut f = count_format("utf8-maximal-subpart");
    f.reads.push(asks!(read_octets, count_fields => |f, t| decode_utf8(t).map_or_else(|e| e.subpart_len(), |_| 0).sure()));
    Box::new(f)
}

fn quotation() -> Box<dyn Asks> {
    let mut f = text_format("quotation", listing(&[], &[]));
    f.reads
        .push(asks!(read_str, text_fields => |f, t| quote(t).sure()));
    f.reads
        .push(asks!(read_octets, text_fields => |f, t| quote(t).sure()));
    Box::new(f)
}

fn escaped() -> Box<dyn Asks> {
    let mut f = text_format("escape", listing(&[], &[]));
    f.reads
        .push(asks!(read_str, text_fields => |f, t| escape(t).sure()));
    f.reads
        .push(asks!(read_octets, text_fields => |f, t| escape(t).sure()));
    Box::new(f)
}

fn utf16_index_of_code_point() -> Box<dyn Asks> {
    let mut f = index_format("utf16-index-of-code-point");
    f.reads
        .push(asks!(read_str, count_fields => |f, t| utf16_index(t, f.index)));
    Box::new(f)
}

fn code_point_index_of_utf16_format() -> Box<dyn Asks> {
    let mut f = index_format("code-point-index-of-utf16");
    f.reads
        .push(asks!(read_str, count_fields => |f, t| code_point_index_of_utf16(t, f.index)));
    Box::new(f)
}

fn octet_index_of_code_point() -> Box<dyn Asks> {
    let mut f = index_format("octet-index-of-code-point");
    f.reads
        .push(asks!(read_str, count_fields => |f, t| utf8_index(t, f.index)));
    f.reads
        .push(asks!(read_octets, count_fields => |f, t| utf8_index(t, f.index)));
    Box::new(f)
}

fn code_point_index_of_octet() -> Box<dyn Asks> {
    let mut f = index_format("code-point-index-of-octet");
    f.reads
        .push(asks!(read_str, count_fields => |f, t| code_point_index(t, f.index)));
    f.reads
        .push(asks!(read_octets, count_fields => |f, t| code_point_index(t, f.index)));
    Box::new(f)
}

fn code_point_name_format() -> Box<dyn Asks> {
    // It names the code point its option states, and reads no text: the case's empty input is
    // passed to no read, and its read is asked once, of no text.
    let mut l = listing(&[("code_point", integer_shape)], &[("OUT_OF_RANGE", false)]);
    l.reads_text = false;
    let mut f = text_format("code-point-name", l);
    f.reads
        .push(asks!(read_str, text_fields => |f, _t| code_point_name(f.code_point)));
    f.refusals = refusals();
    Box::new(f)
}

/// A format of the hub's that no function of the port answers: the declaration that marks every
/// case of it says why.
fn unanswered(name: &'static str) -> Box<dyn Asks> {
    let mut l = listing(&[("index", integer_shape)], &[("OUT_OF_RANGE", false)]);
    l.value = Some(integer_shape);
    Box::new(Format::new(name, l, made, count_of, count_fields))
}

const STEPS: [&str; 4] = [
    "code-point-at",
    "code-point-before",
    "next-code-point-index",
    "previous-code-point-index",
];

/// The adapter of the port.
pub fn adapter() -> Adapter {
    Adapter {
        hub: "ltr8-unicode-units",
        source: &["src"],
        crate_name: "ltr8_unicode_units",
        variable: "LTR8_HUB_UNITS",
        pin: Pin {
            script: "scripts/fetch-references.sh",
            name: "HUB_PIN",
        },
        formats: vec![
            code_points(),
            utf16_units(),
            utf8_octets(),
            code_points_more_than(),
            code_points_fewer_than(),
            utf8_octets_more_than(),
            utf8_octets_fewer_than(),
            first_lone_surrogate(),
            utf8_text(),
            utf8_maximal_subpart(),
            quotation(),
            utf16_index_of_code_point(),
            code_point_index_of_utf16_format(),
            octet_index_of_code_point(),
            code_point_index_of_octet(),
            code_point_name_format(),
            unanswered("code-point-at"),
            unanswered("code-point-before"),
            unanswered("next-code-point-index"),
            unanswered("previous-code-point-index"),
            escaped(),
        ],
        declared: vec![
            (
                "first_lone_surrogate",
                "a Rust string is UTF-8, which holds no lone surrogate to find",
            ),
            (
                "lone_surrogates",
                "a Rust string is UTF-8, which holds no lone surrogate",
            ),
            (
                "negative_options",
                "its limits and indexes are usize and its code point u32, which hold no value \
                 below 0",
            ),
            (
                "utf16_steps",
                "a Rust string's index counts octets, so it has no step over UTF-16 units",
            ),
        ],
        own: vec![
            ("utf16_steps", |case| STEPS.contains(&case.format.as_str())),
            ("first_lone_surrogate", |case| {
                case.format == "first-lone-surrogate"
            }),
            ("negative_options", |case| {
                case.options
                    .iter()
                    .flatten()
                    .any(|(_, v)| v.as_i64().is_some_and(|n| n < 0))
            }),
        ],
        sections: vec![
            (
                "The formats",
                Section::Nothing(
                    "its table names the formats and what each reads and answers, which the \
                     reader holds through the listing and each answer it compares; its sections \
                     state how each answers, which the cases state as their answers",
                ),
            ),
            (
                "The reasons",
                Section::Nothing(
                    "its table is read as a table of names and held to the listing both ways; \
                     its indexes are the cases' answers",
                ),
            ),
            (
                "What a refusal holds",
                Section::Nothing(
                    "it points to the contract's rule, which the reader holds of every refusal",
                ),
            ),
            (
                "The options",
                Section::Nothing(
                    "its table is read as a table of names and held to the listing both ways",
                ),
            ),
            (
                "The tools",
                Section::Nothing("it states how the hub writes and checks its suite"),
            ),
        ],
        differences: vec![],
        counts: counts::COUNTS,
        untabled: vec![],
        uncased: vec![],
        set_aside: vec![],
        debug_by_hand: vec![],
        debug_in_macro: vec![],
        port_tests: vec![],
        value_members: vec![],
    }
}
