//! Asks the library every case of the hub's conformance suite.
//!
//! Where the host answers a question exactly, the library exports nothing, and the reader asks the
//! host's own expression beside the library's.

mod suite;

use std::collections::BTreeMap;
use std::path::Path;

use ltr8_unicode_units::{
    OutOfRange, Utf8Error, Utf8Reason, code_point_index, code_point_index_of_utf16,
    code_point_length, code_point_name, decode_utf8, escape, is_longer_than_code_points,
    is_shorter_than_code_points, quote, utf8_index, utf16_index, utf16_length,
};
use serde_json::Value;
use suite::{Answer, Asked, Case};

/// What an entry point answers, in the suite's terms.
#[derive(Debug, PartialEq)]
enum Said {
    Int(u64),
    Bool(bool),
    Text(String),
    Refused(&'static str, Option<usize>),
}

/// The families of the suite and the cases of each, as the hub's README states them.
const FAMILIES: [(&str, usize); 27] = [
    ("bounds", 1050),
    ("choice-byte-order-mark", 35),
    ("choice-escape", 280),
    ("choice-inside-character", 195),
    ("choice-lone-surrogate-octets", 228),
    ("choice-negative-limit", 110),
    ("choice-quotation", 306),
    ("choice-step-inside-pair", 232),
    ("code-point-names", 33),
    ("f5-ff", 276),
    ("lengths", 92),
    ("lone-surrogates", 224),
    ("octet-indexes", 192),
    ("out-of-range-indexes", 88),
    ("out-of-range-steps", 180),
    ("overlong", 216),
    ("past-last", 96),
    ("positions", 380),
    ("replacement-character", 100),
    ("sampled", 2320),
    ("sampled-indexes", 592),
    ("sampled-steps", 836),
    ("steps", 304),
    ("surrogates", 128),
    ("table-3-7", 2180),
    ("truncation", 700),
    ("utf16-indexes", 162),
];

/// The capabilities the port declares that it lacks, and the cases of each that the suite holds.
/// `octets` is not among them: the port reads octets. The last three are the hub's own, and
/// the README's table lists each.
const DECLARED: [(&str, usize); 4] = [
    ("first_lone_surrogate", 243),
    ("lone_surrogates", 2342),
    ("negative_options", 229),
    ("utf16_steps", 1552),
];

const STEPS: [&str; 4] = [
    "code-point-at",
    "code-point-before",
    "next-code-point-index",
    "previous-code-point-index",
];

/// The capabilities that a case marks, by its content.
fn marks(case: &Case) -> Vec<&'static str> {
    let mut marked = Vec::new();
    if matches!(case.asked, Asked::Octets(_)) {
        marked.push("octets");
    }
    if case.lone_surrogates {
        marked.push("lone_surrogates");
    }
    if STEPS.contains(&case.format.as_str()) {
        marked.push("utf16_steps");
    }
    if case.format == "first-lone-surrogate" {
        marked.push("first_lone_surrogate");
    }
    if case
        .options
        .values()
        .any(|option| option.as_i64().is_some_and(|number| number < 0))
    {
        marked.push("negative_options");
    }
    marked
}

/// The capabilities a case marks that the port declares it lacks.
fn lacked(case: &Case) -> Vec<&'static str> {
    marks(case)
        .into_iter()
        .filter(|name| *name != "octets")
        .collect()
}

#[test]
fn the_port_answers_every_case() {
    let suite = suite::read(&suite::directory("ltr8-unicode-units", "LTR8_HUB_UNITS"));
    let mut failures = Vec::new();
    let mut skipped: BTreeMap<&str, usize> = BTreeMap::new();
    let mut marked: BTreeMap<&str, usize> = BTreeMap::new();
    let mut ran = 0;
    let mut octets_run = 0;
    let mut families: BTreeMap<&str, usize> = BTreeMap::new();
    let mut ran_by_format: BTreeMap<&str, usize> = BTreeMap::new();
    for case in &suite.cases {
        let family = case.id.split('.').next().expect("a family");
        *families.entry(family).or_default() += 1;
        for capability in marks(case) {
            *marked.entry(capability).or_default() += 1;
        }
        // A case that more than one declaration marks is skipped once, and counted under the
        // first in the order of DECLARED.
        let lacking = lacked(case);
        if let Some(name) = DECLARED
            .iter()
            .map(|(name, _)| *name)
            .find(|name| lacking.contains(name))
        {
            *skipped.entry(name).or_default() += 1;
            continue;
        }
        ran += 1;
        if matches!(case.asked, Asked::Octets(_)) {
            octets_run += 1;
        }
        *ran_by_format.entry(case.format.as_str()).or_default() += 1;
        if let Err(what) = judge(case) {
            failures.push(format!("{}: {what}", case.id));
        }
    }
    let skips: usize = skipped.values().sum();
    println!(
        "{} files, {ran} cases run, {} passed, {skips} skipped ({skipped:?}), {} faults; \
         ran by format {ran_by_format:?}",
        suite.files,
        ran - failures.len(),
        suite.faults.len()
    );
    assert!(suite.faults.is_empty(), "{:#?}", suite.faults);
    assert!(
        failures.is_empty(),
        "{} failed: {failures:#?}",
        failures.len()
    );
    // The counts are of the commit that the suite is pinned to, so that none goes unasked unseen.
    assert_eq!(families, BTreeMap::from(FAMILIES));
    assert_eq!(
        (suite.files, suite.cases.len(), ran, skips),
        (27, 11535, 8399, 3136)
    );
    // The README's table of capabilities is held to the cases that mark each. The hub's proposed
    // capabilities are in its table once it has them, and are held to the same cases.
    for (name, count) in &suite.capabilities {
        assert_eq!(
            marked.get(name.as_str()),
            Some(count),
            "the README's {name}"
        );
    }
    // The cases of octets: 4,539 are marked, and 4,511 run, since 28 of them carry a negative
    // option and are skipped (10 and 10 in `choice-negative-limit`, 4 and 4 in
    // `out-of-range-indexes`).
    assert_eq!(
        marked["octets"], 4539,
        "the cases of octets that are marked"
    );
    assert_eq!(octets_run, 4511, "the cases of octets that run");
    // The README's sentence is built from the figures this reader computed.
    let thousands = |n: usize| {
        let digits = n.to_string();
        let mut out = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(c);
        }
        out
    };
    let sentence = format!(
        "{} of {} are skipped, each once, and {} run. Of the {} cases of octets, {}\n\
         carry a negative option and are skipped, so {} of them run. All {} pass.",
        thousands(skips),
        thousands(suite.cases.len()),
        thousands(ran),
        thousands(marked["octets"]),
        marked["octets"] - octets_run,
        thousands(octets_run),
        thousands(ran),
    );
    let readme = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("the README");
    assert!(readme.contains(&sentence), "the README states: {sentence}");
    // Each declaration marks cases, and each skip is marked: the skips of every declaration, taken
    // by the cases that it marks alone or first, sum to those that are marked by any.
    for (name, count) in DECLARED {
        assert_eq!(marked[name], count, "{name} marks its cases");
        assert!(skipped[name] > 0, "{name} marks a case that is skipped");
    }
    assert_eq!(
        skipped,
        BTreeMap::from([
            ("first_lone_surrogate", 243),
            ("lone_surrogates", 2202),
            ("negative_options", 191),
            ("utf16_steps", 500),
        ]),
        "each skip is marked, by the first declaration that marks it"
    );
}

/// A suite of another version of the case format is refused, and the message names the one found.
#[test]
fn a_suite_of_another_version_is_refused_by_name() {
    let readme = |line: &str| format!("# The suite\n\n{line}\n\n## The version\n");
    assert_eq!(
        suite::check_version(&readme(
            "The cases are written to version 2 of the case format."
        )),
        Ok(())
    );
    assert_eq!(
        suite::check_version(&readme(
            "The cases are written to version 3 of the case format."
        )),
        Err("the suite is of version 3 of the case format, and this reader reads 2".into())
    );
    assert_eq!(
        suite::check_version("# The suite\n"),
        Err("the suite's README states no version of the case format".into())
    );
}

/// A suite that is not fetched fails the tests, and is never skipped.
#[test]
#[should_panic(expected = "run scripts/fetch-references.sh")]
fn a_suite_that_is_not_fetched_fails() {
    suite::cases_in(Path::new("/nonexistent/hub"));
}

// What the reader judges.

fn text_case(format: &str, input: &str, accepted: Value, options: Value) -> Case {
    Case {
        id: "planted.1".into(),
        format: format.into(),
        options: options.as_object().cloned().unwrap_or_default(),
        asked: Asked::Text(input.into()),
        answer: Answer::Accepted(accepted, None),
        lone_surrogates: false,
    }
}

fn octets_case(format: &str, octets: &[u8], answer: Answer) -> Case {
    Case {
        id: "planted.1".into(),
        format: format.into(),
        options: serde_json::Map::new(),
        asked: Asked::Octets(octets.to_vec()),
        answer,
        lone_surrogates: false,
    }
}

fn refused(reason: &str, index: Option<usize>) -> Answer {
    Answer::Reason(reason.into(), index)
}

/// What a case states, in the terms of an entry point's answer.
fn expected(case: &Case) -> Result<Said, String> {
    match &case.answer {
        Answer::Reason(reason, index) => {
            let reason = match reason.as_str() {
                "INVALID_START" => "INVALID_START",
                "INVALID_CONTINUATION" => "INVALID_CONTINUATION",
                "TRUNCATED" => "TRUNCATED",
                "OUT_OF_RANGE" => "OUT_OF_RANGE",
                other => return Err(format!("a reason the contract does not list: {other}")),
            };
            Ok(Said::Refused(reason, *index))
        }
        Answer::Accepted(value, None) => match value {
            Value::Bool(verdict) => Ok(Said::Bool(*verdict)),
            Value::String(text) => Ok(Said::Text(text.clone())),
            Value::Number(number) => number
                .as_u64()
                .map(Said::Int)
                .ok_or_else(|| format!("{number} is no count")),
            other => Err(format!("{other} is no answer of the formats read here")),
        },
        _ => Err("an answer that no format here has".into()),
    }
}

/// The options a format is asked under, each named by the README. One it does not name is a fault.
fn known_options(format: &str) -> &'static [&'static str] {
    match format {
        "code-points-more-than" | "utf8-octets-more-than" => &["max"],
        "code-points-fewer-than" | "utf8-octets-fewer-than" => &["min"],
        "utf16-index-of-code-point"
        | "code-point-index-of-utf16"
        | "octet-index-of-code-point"
        | "code-point-index-of-octet" => &["index"],
        "code-point-name" => &["code_point"],
        _ => &[],
    }
}

/// An option as the port's `usize`, which a case of an option below 0 never reaches: the port
/// declares it lacks those.
fn option(case: &Case, name: &str) -> Result<usize, String> {
    let value = case
        .options
        .get(name)
        .ok_or_else(|| format!("no option {name}"))?;
    let number = value
        .as_i64()
        .ok_or_else(|| format!("{name} is no integer"))?;
    usize::try_from(number)
        .map_err(|_| format!("{name} is {number}, which the port declares it lacks"))
}

fn index_said(answer: Result<usize, OutOfRange>) -> Said {
    match answer {
        Ok(index) => Said::Int(index as u64),
        Err(_) => Said::Refused("OUT_OF_RANGE", None),
    }
}

fn utf8_said(answer: Result<&str, Utf8Error>) -> Said {
    match answer {
        Ok(text) => Said::Text(text.into()),
        Err(refusal) => Said::Refused(
            match refusal.reason() {
                Utf8Reason::InvalidStart => "INVALID_START",
                Utf8Reason::InvalidContinuation => "INVALID_CONTINUATION",
                Utf8Reason::Truncated => "TRUNCATED",
                _ => "a reason the reader does not know",
            },
            Some(refusal.index()),
        ),
    }
}

/// The octets a case reads as, and its text where it has one.
fn subject(case: &Case) -> Result<(Option<&str>, &[u8]), String> {
    match &case.asked {
        Asked::Text(text) => Ok((Some(text), text.as_bytes())),
        Asked::Octets(octets) => Ok((None, octets)),
        _ => Err("a case that asks no text and no octets".into()),
    }
}

/// Every entry point's answer to the case, each named.
fn answers(case: &Case) -> Result<Vec<(&'static str, Said)>, String> {
    let (text, octets) = subject(case)?;
    let owned_octets: Vec<u8> = octets.to_vec();
    let mut said: Vec<(&'static str, Said)> = Vec::new();
    // The octets as the library takes them: a slice, a `Vec`, a `str` where there is one.
    let lengths = |said: &mut Vec<(&'static str, Said)>, ask: &dyn Fn(&[u8]) -> Said| {
        said.push(("octets", ask(octets)));
        said.push(("a Vec of octets", ask(&owned_octets)));
    };
    match case.format.as_str() {
        "code-points" => {
            lengths(&mut said, &|o| Said::Int(code_point_length(o) as u64));
            if let Some(text) = text {
                said.push(("a str", Said::Int(code_point_length(text) as u64)));
                said.push((
                    "a String",
                    Said::Int(code_point_length(&text.to_owned()) as u64),
                ));
                said.push(("the host's chars", Said::Int(text.chars().count() as u64)));
            }
        }
        "utf16-units" => {
            lengths(&mut said, &|o| Said::Int(utf16_length(o) as u64));
            if let Some(text) = text {
                said.push(("a str", Said::Int(utf16_length(text) as u64)));
                said.push((
                    "the host's encode_utf16",
                    Said::Int(text.encode_utf16().count() as u64),
                ));
            }
        }
        "utf8-octets" => {
            let text = text.ok_or("octets of a format of a text alone")?;
            said.push(("the host's len", Said::Int(text.len() as u64)));
        }
        "code-points-more-than" => {
            let max = option(case, "max")?;
            lengths(&mut said, &|o| {
                Said::Bool(is_longer_than_code_points(o, max))
            });
            if let Some(text) = text {
                said.push(("a str", Said::Bool(is_longer_than_code_points(text, max))));
                said.push(("the host's chars", Said::Bool(text.chars().count() > max)));
            }
        }
        "code-points-fewer-than" => {
            let min = option(case, "min")?;
            lengths(&mut said, &|o| {
                Said::Bool(is_shorter_than_code_points(o, min))
            });
            if let Some(text) = text {
                said.push(("a str", Said::Bool(is_shorter_than_code_points(text, min))));
                said.push(("the host's chars", Said::Bool(text.chars().count() < min)));
            }
        }
        "utf8-octets-more-than" => {
            let max = option(case, "max")?;
            let text = text.ok_or("octets of a format of a text alone")?;
            said.push(("the host's len", Said::Bool(text.len() > max)));
        }
        "utf8-octets-fewer-than" => {
            let min = option(case, "min")?;
            let text = text.ok_or("octets of a format of a text alone")?;
            said.push(("the host's len", Said::Bool(text.len() < min)));
        }
        "utf8-text" => {
            said.push(("decode_utf8", utf8_said(decode_utf8(octets))));
            // The host's decoder refuses what the library refuses, and says no more.
            let host = core::str::from_utf8(octets);
            let library = decode_utf8(octets);
            if host.is_ok() != library.is_ok() {
                return Err("the host's decoder and decode_utf8 differ in the verdict".into());
            }
            if let (Err(host), Err(library)) = (host, library) {
                if host.valid_up_to() != library.index() {
                    return Err("the host's valid_up_to is not the library's index".into());
                }
            }
        }
        "utf8-maximal-subpart" => {
            let length = match decode_utf8(octets) {
                Ok(_) => 0,
                Err(refusal) => refusal.subpart_len() as u64,
            };
            said.push(("decode_utf8", Said::Int(length)));
        }
        "quotation" => {
            lengths(&mut said, &|o| Said::Text(quote(o)));
            if let Some(text) = text {
                said.push(("a str", Said::Text(quote(text))));
            }
        }
        "escape" => {
            lengths(&mut said, &|o| Said::Text(escape(o)));
            if let Some(text) = text {
                said.push(("a str", Said::Text(escape(text))));
            }
        }
        "utf16-index-of-code-point" => {
            let index = option(case, "index")?;
            let text = text.ok_or("octets of a format of a text alone")?;
            said.push(("utf16_index", index_said(utf16_index(text, index))));
        }
        "code-point-index-of-utf16" => {
            let index = option(case, "index")?;
            let text = text.ok_or("octets of a format of a text alone")?;
            said.push((
                "code_point_index_of_utf16",
                index_said(code_point_index_of_utf16(text, index)),
            ));
        }
        "octet-index-of-code-point" => {
            let index = option(case, "index")?;
            lengths(&mut said, &|o| index_said(utf8_index(o, index)));
            if let Some(text) = text {
                said.push(("a str", index_said(utf8_index(text, index))));
            }
        }
        "code-point-index-of-octet" => {
            let index = option(case, "index")?;
            lengths(&mut said, &|o| index_said(code_point_index(o, index)));
            if let Some(text) = text {
                said.push(("a str", index_said(code_point_index(text, index))));
            }
        }
        "code-point-name" => {
            let point = option(case, "code_point")?;
            let point =
                u32::try_from(point).map_err(|_| "a code point past 32 bits".to_string())?;
            said.push((
                "code_point_name",
                match code_point_name(point) {
                    Ok(name) => Said::Text(name),
                    Err(_) => Said::Refused("OUT_OF_RANGE", None),
                },
            ));
        }
        other => return Err(format!("a format the reader does not know: {other}")),
    }
    Ok(said)
}

/// Asks the library the case, through every entry point it has for the format, and holds each
/// answer to the case's.
fn judge(case: &Case) -> Result<(), String> {
    for name in case.options.keys() {
        if !known_options(&case.format).contains(&name.as_str()) {
            return Err(format!(
                "the option {name} is none of the format {}'s",
                case.format
            ));
        }
    }
    let mut want = expected(case)?;
    // A refusal's index counts code points, and the port's octets: where the case asks a text it
    // is converted, and an index past the end of the text is a fault of the suite.
    if let (Said::Refused(reason, Some(index)), Asked::Text(text)) = (&want, &case.asked) {
        let at = match text.char_indices().nth(*index) {
            Some((at, _)) => at,
            None if text.chars().count() == *index => text.len(),
            None => return Err("an index past the end of its text is a fault of the suite".into()),
        };
        want = Said::Refused(reason, Some(at));
    }
    for (entry, said) in answers(case)? {
        if said != want {
            return Err(format!(
                "{entry} said {said:?}, and the case states {want:?}"
            ));
        }
    }
    Ok(())
}

/// An index past the end of its text is a fault of the suite, and not read as no index.
#[test]
fn an_index_past_the_end_of_its_text_is_a_fault() {
    let mut case = text_case("utf8-text", "ab", Value::Null, serde_json::json!({}));
    case.answer = refused("INVALID_START", Some(3));
    assert_eq!(
        judge(&case),
        Err("an index past the end of its text is a fault of the suite".into())
    );
}

/// An option the reader does not know fails the case, and so does a format.
#[test]
fn a_case_of_an_option_not_known_fails() {
    let case = text_case(
        "code-points",
        "ab",
        serde_json::json!(2),
        serde_json::json!({ "max": 2 }),
    );
    assert_eq!(
        judge(&case),
        Err("the option max is none of the format code-points's".into())
    );
    let case = text_case("sorted", "ab", serde_json::json!(2), serde_json::json!({}));
    assert_eq!(
        judge(&case),
        Err("a format the reader does not know: sorted".into())
    );
    let case = text_case(
        "code-points",
        "ab",
        serde_json::json!({}),
        serde_json::json!({}),
    );
    assert!(judge(&case).is_err(), "an answer that is no count");
}

/// A wrong answer of each kind, in each format, fails, through the function that runs a case.
#[test]
fn a_wrong_answer_fails() {
    let option = |name: &str, value: i64| {
        let mut object = serde_json::Map::new();
        object.insert(name.into(), serde_json::json!(value));
        Value::Object(object)
    };
    let no = || serde_json::json!({});
    let rights: Vec<Case> = vec![
        text_case("code-points", "a\u{20AC}", serde_json::json!(2), no()),
        text_case("utf16-units", "a\u{1F600}", serde_json::json!(3), no()),
        text_case("utf8-octets", "a\u{20AC}", serde_json::json!(4), no()),
        text_case(
            "code-points-more-than",
            "abc",
            serde_json::json!(true),
            option("max", 2),
        ),
        text_case(
            "code-points-fewer-than",
            "abc",
            serde_json::json!(false),
            option("min", 3),
        ),
        text_case(
            "utf8-octets-more-than",
            "abc",
            serde_json::json!(false),
            option("max", 3),
        ),
        text_case(
            "utf8-octets-fewer-than",
            "abc",
            serde_json::json!(true),
            option("min", 4),
        ),
        text_case(
            "utf8-text",
            "a\u{20AC}",
            serde_json::json!("a\u{20AC}"),
            no(),
        ),
        text_case("utf8-maximal-subpart", "a", serde_json::json!(0), no()),
        text_case("quotation", "a\"", serde_json::json!("\"a\\u0022\""), no()),
        text_case("escape", "a\"", serde_json::json!("a\\u0022"), no()),
        text_case(
            "utf16-index-of-code-point",
            "a\u{1F600}b",
            serde_json::json!(3),
            option("index", 2),
        ),
        text_case(
            "code-point-index-of-utf16",
            "a\u{1F600}b",
            serde_json::json!(2),
            option("index", 3),
        ),
        text_case(
            "octet-index-of-code-point",
            "a\u{20AC}b",
            serde_json::json!(4),
            option("index", 2),
        ),
        text_case(
            "code-point-index-of-octet",
            "a\u{20AC}b",
            serde_json::json!(2),
            option("index", 4),
        ),
        text_case(
            "code-point-name",
            "",
            serde_json::json!("U+0041"),
            option("code_point", 65),
        ),
        octets_case(
            "utf8-text",
            &[0x61, 0xE2, 0x82, 0x41],
            refused("INVALID_CONTINUATION", Some(1)),
        ),
        octets_case("utf8-text", &[0x80], refused("INVALID_START", Some(0))),
        octets_case("utf8-text", &[0x61, 0xE2], refused("TRUNCATED", Some(1))),
        octets_case(
            "utf8-maximal-subpart",
            &[0x61, 0xE2, 0x82, 0x41],
            Answer::Accepted(serde_json::json!(2), None),
        ),
        octets_case(
            "code-points",
            &[0xE2, 0x82, 0x41],
            Answer::Accepted(serde_json::json!(2), None),
        ),
        text_case(
            "utf16-index-of-code-point",
            "ab",
            serde_json::json!({}),
            option("index", 3),
        ),
    ];
    // The last of them is a refusal stated as an accepted answer, which no entry point gives.
    for right in &rights[..rights.len() - 1] {
        assert_eq!(judge(right), Ok(()), "{}", right.format);
    }
    assert!(judge(&rights[rights.len() - 1]).is_err());
    // The same cases with each kind of member changed.
    let mut wrong = 0;
    for right in &rights[..rights.len() - 1] {
        let mut changed = Vec::new();
        match &right.answer {
            Answer::Accepted(Value::Number(number), _) => {
                changed.push(Answer::Accepted(
                    serde_json::json!(number.as_u64().unwrap() + 1),
                    None,
                ));
                changed.push(refused("OUT_OF_RANGE", None));
            }
            Answer::Accepted(Value::Bool(verdict), _) => {
                changed.push(Answer::Accepted(Value::Bool(!verdict), None));
            }
            Answer::Accepted(Value::String(text), _) => {
                changed.push(Answer::Accepted(Value::String(format!("{text}x")), None));
                changed.push(Answer::Accepted(
                    Value::String(text.chars().take(text.chars().count() - 1).collect()),
                    None,
                ));
            }
            Answer::Reason(reason, index) => {
                changed.push(refused(reason, index.map(|index| index + 1)));
                changed.push(refused(
                    if reason == "TRUNCATED" {
                        "INVALID_START"
                    } else {
                        "TRUNCATED"
                    },
                    *index,
                ));
                changed.push(Answer::Accepted(serde_json::json!(0), None));
            }
            other => panic!("{}: {:?}", right.format, matches!(other, Answer::Options)),
        }
        for answer in changed {
            let mut case = Case {
                id: right.id.clone(),
                format: right.format.clone(),
                options: right.options.clone(),
                asked: match &right.asked {
                    Asked::Text(text) => Asked::Text(text.clone()),
                    Asked::Octets(octets) => Asked::Octets(octets.clone()),
                    _ => unreachable!(),
                },
                answer,
                lone_surrogates: false,
            };
            case.lone_surrogates = false;
            assert!(
                judge(&case).is_err(),
                "{}: a wrong answer passed",
                case.format
            );
            wrong += 1;
        }
    }
    assert!(wrong >= 40);
}
