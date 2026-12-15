//! A second reading of octets, which knows no line of the library and none of `utf8_chunks`: the
//! rows of Table 3-7 of Unicode section 3.9, read one octet at a time, and the hub's statement of
//! the escaped code points as ranges of its own, which the library's table is held to.

#![allow(dead_code)]

/// What an element is: a well-formed sequence of this code point, or a maximal subpart that the
/// sequence's reason names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Valid(u32),
    Subpart(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Element {
    pub start: usize,
    pub len: usize,
    pub kind: Kind,
}

/// The octets of Table 3-7: how many octets follow the first, and the range of the second.
fn row(first: u8) -> Option<(usize, u8, u8)> {
    Some(match first {
        0xC2..=0xDF => (1, 0x80, 0xBF),
        0xE0 => (2, 0xA0, 0xBF),
        0xE1..=0xEC => (2, 0x80, 0xBF),
        0xED => (2, 0x80, 0x9F),
        0xEE..=0xEF => (2, 0x80, 0xBF),
        0xF0 => (3, 0x90, 0xBF),
        0xF1..=0xF3 => (3, 0x80, 0xBF),
        0xF4 => (3, 0x80, 0x8F),
        _ => return None,
    })
}

pub fn read(octets: &[u8]) -> Vec<Element> {
    let mut elements = Vec::new();
    let mut at = 0;
    while at < octets.len() {
        let first = octets[at];
        let element = if first < 0x80 {
            Element {
                start: at,
                len: 1,
                kind: Kind::Valid(u32::from(first)),
            }
        } else if let Some((follow, low, high)) = row(first) {
            let mut matched = 0;
            let mut broken = None;
            for place in 1..=follow {
                let range = if place == 1 {
                    (low, high)
                } else {
                    (0x80, 0xBF)
                };
                match octets.get(at + place) {
                    None => {
                        broken = Some("TRUNCATED");
                        break;
                    }
                    Some(octet) if (range.0..=range.1).contains(octet) => matched = place,
                    Some(_) => {
                        broken = Some("INVALID_CONTINUATION");
                        break;
                    }
                }
            }
            match broken {
                None => {
                    let mut value = u32::from(first) & (0x7F >> (follow + 1));
                    for place in 1..=follow {
                        value = (value << 6) | u32::from(octets[at + place] & 0x3F);
                    }
                    Element {
                        start: at,
                        len: follow + 1,
                        kind: Kind::Valid(value),
                    }
                }
                Some(reason) => Element {
                    start: at,
                    len: matched + 1,
                    kind: Kind::Subpart(reason),
                },
            }
        } else {
            Element {
                start: at,
                len: 1,
                kind: Kind::Subpart("INVALID_START"),
            }
        };
        at += element.len;
        elements.push(element);
    }
    elements
}

/// The UTF-16 units of the elements, a subpart one.
pub fn utf16(elements: &[Element]) -> usize {
    elements
        .iter()
        .map(|e| match e.kind {
            Kind::Valid(point) if point > 0xFFFF => 2,
            _ => 1,
        })
        .sum()
}

/// The first element that is no code point, which is where the octets are refused.
pub fn first_fault(elements: &[Element]) -> Option<Element> {
    elements
        .iter()
        .copied()
        .find(|e| matches!(e.kind, Kind::Subpart(_)))
}

/// The hub's own statement of the code points a quotation escapes: first and last of each range,
/// as `ESCAPED` of its `write_cases.py` lists them. That list has 31 ranges, which is the count of
/// that list, and the hub's README states no count.
pub const ESCAPED: [(u32, u32); 31] = [
    (0x0000, 0x001F),
    (0x0022, 0x0022),
    (0x005C, 0x005C),
    (0x007F, 0x009F),
    (0x00AD, 0x00AD),
    (0x034F, 0x034F),
    (0x0600, 0x0605),
    (0x061C, 0x061C),
    (0x06DD, 0x06DD),
    (0x070F, 0x070F),
    (0x0890, 0x0891),
    (0x08E2, 0x08E2),
    (0x115F, 0x1160),
    (0x17B4, 0x17B5),
    (0x180B, 0x180F),
    (0x200B, 0x200F),
    (0x2028, 0x2029),
    (0x202A, 0x202E),
    (0x2060, 0x206F),
    (0x3164, 0x3164),
    (0xD800, 0xDFFF),
    (0xFE00, 0xFE0F),
    (0xFEFF, 0xFEFF),
    (0xFFA0, 0xFFA0),
    (0xFFF0, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0000, 0xE0FFF),
];

pub fn is_escaped(code_point: u32) -> bool {
    ESCAPED
        .iter()
        .any(|&(first, last)| (first..=last).contains(&code_point))
}

/// The escapes of one code point, written a digit at a time.
pub fn escape_one(code_point: u32, out: &mut String) {
    if !is_escaped(code_point) {
        out.push(char::from_u32(code_point).expect("a scalar value"));
        return;
    }
    let digits = |mut value: u32| {
        let mut digits = Vec::new();
        while value > 0 {
            digits.push(b"0123456789ABCDEF"[(value % 16) as usize] as char);
            value /= 16;
        }
        digits.reverse();
        digits
    };
    if code_point <= 0xFFFF {
        out.push_str("\\u");
        let mut digits = digits(code_point);
        while digits.len() < 4 {
            digits.insert(0, '0');
        }
        out.extend(digits);
    } else {
        out.push_str("\\u{");
        out.extend(digits(code_point));
        out.push('}');
    }
}

/// The text the elements make, a subpart U+FFFD.
pub fn text_of(elements: &[Element]) -> Vec<u32> {
    elements
        .iter()
        .map(|e| match e.kind {
            Kind::Valid(point) => point,
            Kind::Subpart(_) => 0xFFFD,
        })
        .collect()
}

pub fn escape(points: &[u32]) -> String {
    let mut out = String::new();
    for &point in points {
        escape_one(point, &mut out);
    }
    out
}

/// A quotation, by the hub's rule: 40 code points, then `...` where more follow.
pub fn quote(points: &[u32]) -> String {
    let mut out = String::from("\"");
    out.push_str(&escape(&points[..points.len().min(40)]));
    if points.len() > 40 {
        out.push_str("...");
    }
    out.push('"');
    out
}
