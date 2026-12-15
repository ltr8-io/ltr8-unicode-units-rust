//! Walks octets as the text a decoder makes that writes one U+FFFD for each maximal subpart
//! (Unicode section 3.9, "U+FFFD Substitution of Maximal Subparts"). An element is a well-formed
//! sequence or a maximal subpart: one code point of that text.
//!
//! `utf8_chunks` of the standard library finds each; this module only keeps a count from reading
//! further than the answer needs.

/// The length of the element at the start of `rest`, which holds at least one octet.
///
/// An element is at most four octets, and a maximal subpart ends within the three octets it has
/// before the one that breaks it, so a window of four octets decides it.
pub(crate) fn element_len(rest: &[u8]) -> usize {
    if rest.first().is_some_and(u8::is_ascii) {
        return 1;
    }
    let window = &rest[..rest.len().min(4)];
    match window.utf8_chunks().next() {
        Some(chunk) => match chunk.valid().chars().next() {
            Some(first) => first.len_utf8(),
            None => chunk.invalid().len(),
        },
        None => 0,
    }
}

/// What a walk found: the elements it counted, and the octet after the last of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Walked {
    pub(crate) elements: usize,
    pub(crate) end: usize,
}

/// Counts the elements of `octets` from the start, until `stop` are counted or the octets end.
///
/// It reads a window at a time, of as many octets as the elements still wanted and four at least.
/// So it reads the elements that decide the answer and no more than three octets after them, and
/// validates nothing beyond that, whatever follows.
pub(crate) fn walk(octets: &[u8], stop: usize) -> Walked {
    let mut elements = 0;
    let mut pos = 0;
    while elements < stop && pos < octets.len() {
        let wanted = stop - elements;
        let end = pos.saturating_add(wanted.max(4)).min(octets.len());
        let window = &octets[pos..end];
        let last_window = end == octets.len();
        let mut used = 0;
        for chunk in window.utf8_chunks() {
            let valid = chunk.valid();
            let wanted = stop - elements;
            let whole = valid.chars().count();
            if whole >= wanted {
                // `wanted` is at least 1 here, so the next code point begins at the octet after
                // the last wanted one, or the valid octets end there.
                let cut = valid
                    .char_indices()
                    .nth(wanted)
                    .map_or(valid.len(), |(at, _)| at);
                return Walked {
                    elements: stop,
                    end: pos + used + cut,
                };
            }
            elements += whole;
            used += valid.len();
            let bad = chunk.invalid();
            if bad.is_empty() {
                continue;
            }
            // A subpart that runs to the window's end may be the start of a longer sequence, which
            // the next window reads whole.
            if !last_window && used + bad.len() == window.len() {
                break;
            }
            elements += 1;
            used += bad.len();
            if elements == stop {
                return Walked {
                    elements,
                    end: pos + used,
                };
            }
        }
        pos += used;
    }
    Walked { elements, end: pos }
}

/// The UTF-16 units of the text `octets` decode to, each subpart one.
pub(crate) fn utf16_units(octets: &[u8]) -> usize {
    let mut units = 0;
    for chunk in octets.utf8_chunks() {
        let valid = chunk.valid();
        // A code point is one unit, and two where its first octet is F0 or more.
        units += valid.chars().count() + valid.bytes().filter(|&octet| octet >= 0xF0).count();
        if !chunk.invalid().is_empty() {
            units += 1;
        }
    }
    units
}
