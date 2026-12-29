//! The figures of a run of the hub's suite at its pin, as the reader counts them.
//!
//! No figure here holds an adapter that answers for the library itself, as an
//! entry that calls the value function in its own code and not the library's
//! read: that is the port's assessor's to read in `adapter.rs`.

use crate::reader::adapter::Counts;

/// What the adapter leaves out, by cause, first; then the cases judged, those each
/// declaration skips, and each question asked.
pub const COUNTS: Counts = Counts {
    run: 8399,
    left_out: &[],
    skipped: &[
        ("first_lone_surrogate", 243),
        ("lone_surrogates", 2202),
        ("negative_options", 191),
        ("utf16_steps", 500),
    ],
    asked: &[
        (
            "code-point-index-of-octet: a run of the input in its words, the crate's own",
            12,
        ),
        (
            "code-point-index-of-octet: code_point_index(a range of a str in its own characters)",
            212,
        ),
        (
            "code-point-index-of-octet: code_point_index(a range of a str)",
            219,
        ),
        (
            "code-point-index-of-octet: code_point_index(a range of octets in its own characters)",
            414,
        ),
        (
            "code-point-index-of-octet: code_point_index(a range of octets)",
            421,
        ),
        ("code-point-index-of-octet: code_point_index(octets)", 421),
        ("code-point-index-of-octet: code_point_index(str)", 219),
        ("code-point-index-of-octet: held by an altered read", 30),
        ("code-point-index-of-octet: make", 421),
        ("code-point-index-of-octet: nothing to alter", 26),
        (
            "code-point-index-of-utf16: a run of the input in its words, the crate's own",
            6,
        ),
        (
            "code-point-index-of-utf16: code_point_index_of_utf16(a range of a str in its own characters)",
            111,
        ),
        (
            "code-point-index-of-utf16: code_point_index_of_utf16(a range of a str)",
            116,
        ),
        (
            "code-point-index-of-utf16: code_point_index_of_utf16(str)",
            116,
        ),
        ("code-point-index-of-utf16: held by an altered read", 12),
        ("code-point-index-of-utf16: make", 116),
        ("code-point-index-of-utf16: nothing to alter", 10),
        ("code-point-name: code_point_name(a range of a str)", 30),
        ("code-point-name: code_point_name(str)", 30),
        ("code-point-name: make", 30),
        ("code-point-name: nothing to alter", 8),
        (
            "code-points-fewer-than: is_shorter_than_code_points(a range of a str in its own characters)",
            301,
        ),
        (
            "code-points-fewer-than: is_shorter_than_code_points(a range of a str)",
            354,
        ),
        (
            "code-points-fewer-than: is_shorter_than_code_points(str)",
            354,
        ),
        (
            "code-points-fewer-than: is_shorter_than_code_points_bytes(a range of octets in its own characters)",
            525,
        ),
        (
            "code-points-fewer-than: is_shorter_than_code_points_bytes(a range of octets)",
            578,
        ),
        (
            "code-points-fewer-than: is_shorter_than_code_points_bytes(octets)",
            578,
        ),
        ("code-points-fewer-than: make", 578),
        (
            "code-points-more-than: is_longer_than_code_points(a range of a str in its own characters)",
            301,
        ),
        (
            "code-points-more-than: is_longer_than_code_points(a range of a str)",
            354,
        ),
        (
            "code-points-more-than: is_longer_than_code_points(str)",
            354,
        ),
        (
            "code-points-more-than: is_longer_than_code_points_bytes(a range of octets in its own characters)",
            525,
        ),
        (
            "code-points-more-than: is_longer_than_code_points_bytes(a range of octets)",
            578,
        ),
        (
            "code-points-more-than: is_longer_than_code_points_bytes(octets)",
            578,
        ),
        ("code-points-more-than: make", 578),
        (
            "code-points: chars(a range of a str in its own characters)",
            346,
        ),
        ("code-points: chars(a range of a str)", 393),
        ("code-points: chars(str)", 393),
        (
            "code-points: code_point_length(a range of octets in its own characters)",
            1250,
        ),
        ("code-points: code_point_length(a range of octets)", 1297),
        ("code-points: code_point_length(octets)", 1297),
        ("code-points: make", 1297),
        (
            "escape: escape(a range of a str in its own characters)",
            185,
        ),
        ("escape: escape(a range of a str)", 189),
        (
            "escape: escape(a range of octets in its own characters)",
            230,
        ),
        ("escape: escape(a range of octets)", 234),
        ("escape: escape(octets)", 234),
        ("escape: escape(str)", 189),
        ("escape: make", 234),
        (
            "octet-index-of-code-point: a run of the input in its words, the crate's own",
            12,
        ),
        ("octet-index-of-code-point: held by an altered read", 30),
        ("octet-index-of-code-point: make", 260),
        ("octet-index-of-code-point: nothing to alter", 26),
        (
            "octet-index-of-code-point: utf8_index(a range of a str in its own characters)",
            100,
        ),
        (
            "octet-index-of-code-point: utf8_index(a range of a str)",
            107,
        ),
        (
            "octet-index-of-code-point: utf8_index(a range of octets in its own characters)",
            253,
        ),
        (
            "octet-index-of-code-point: utf8_index(a range of octets)",
            260,
        ),
        ("octet-index-of-code-point: utf8_index(octets)", 260),
        ("octet-index-of-code-point: utf8_index(str)", 107),
        ("quotation: make", 251),
        (
            "quotation: quote(a range of a str in its own characters)",
            198,
        ),
        ("quotation: quote(a range of a str)", 204),
        (
            "quotation: quote(a range of octets in its own characters)",
            245,
        ),
        ("quotation: quote(a range of octets)", 251),
        ("quotation: quote(octets)", 251),
        ("quotation: quote(str)", 204),
        (
            "utf16-index-of-code-point: a run of the input in its words, the crate's own",
            6,
        ),
        ("utf16-index-of-code-point: held by an altered read", 12),
        ("utf16-index-of-code-point: make", 97),
        ("utf16-index-of-code-point: nothing to alter", 10),
        (
            "utf16-index-of-code-point: utf16_index(a range of a str in its own characters)",
            92,
        ),
        (
            "utf16-index-of-code-point: utf16_index(a range of a str)",
            97,
        ),
        ("utf16-index-of-code-point: utf16_index(str)", 97),
        ("utf16-units: make", 1298),
        (
            "utf16-units: utf16_length(a range of octets in its own characters)",
            1251,
        ),
        ("utf16-units: utf16_length(a range of octets)", 1298),
        ("utf16-units: utf16_length(octets)", 1298),
        (
            "utf8-maximal-subpart: decode_utf8(a range of octets in its own characters)",
            1168,
        ),
        ("utf8-maximal-subpart: decode_utf8(a range of octets)", 1194),
        ("utf8-maximal-subpart: decode_utf8(octets)", 1194),
        ("utf8-maximal-subpart: make", 1194),
        (
            "utf8-octets-fewer-than: len(a range of a str in its own characters)",
            283,
        ),
        ("utf8-octets-fewer-than: len(a range of a str)", 310),
        ("utf8-octets-fewer-than: len(str)", 310),
        ("utf8-octets-fewer-than: make", 310),
        (
            "utf8-octets-more-than: len(a range of a str in its own characters)",
            283,
        ),
        ("utf8-octets-more-than: len(a range of a str)", 310),
        ("utf8-octets-more-than: len(str)", 310),
        ("utf8-octets-more-than: make", 310),
        (
            "utf8-octets: len(a range of a str in its own characters)",
            82,
        ),
        ("utf8-octets: len(a range of a str)", 103),
        ("utf8-octets: len(str)", 103),
        ("utf8-octets: make", 103),
        (
            "utf8-text: decode_utf8(a range of octets in its own characters)",
            1296,
        ),
        ("utf8-text: decode_utf8(a range of octets)", 1322),
        ("utf8-text: decode_utf8(octets)", 1322),
        ("utf8-text: held by an altered read", 780),
        ("utf8-text: make", 1322),
        ("utf8-text: nothing to alter", 1932),
    ],
};
