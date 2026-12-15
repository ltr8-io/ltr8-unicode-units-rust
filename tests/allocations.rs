//! What the library allocates, counted, and the most it holds at once. A count, a bound, an index
//! and a refusal allocate nothing; a quotation, an escape and a name allocate once, a `String` of
//! exactly the size they keep. This test counts the allocations of the process, so it stands alone
//! in its own file, and it is the one place that holds `unsafe`: the allocator of the standard
//! library is wrapped to count.

#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ltr8_unicode_units::{
    code_point_index, code_point_index_of_utf16, code_point_length, code_point_name, decode_utf8,
    escape, is_longer_than_code_points, is_longer_than_code_points_bytes,
    is_shorter_than_code_points, is_shorter_than_code_points_bytes, quote, utf8_index, utf16_index,
    utf16_length,
};

struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grow(by: usize) {
    let live = LIVE.fetch_add(by, Ordering::SeqCst) + by;
    PEAK.fetch_max(live, Ordering::SeqCst);
}

// SAFETY: every call is passed on to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::SeqCst);
        grow(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::SeqCst);
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
        grow(size);
        unsafe { System.realloc(pointer, layout, size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The allocations that `work` makes, and the most it held at once above what was held before.
fn count<R>(work: impl FnOnce() -> R) -> (R, usize, usize) {
    let before = ALLOCATIONS.load(Ordering::SeqCst);
    let held = LIVE.load(Ordering::SeqCst);
    PEAK.store(held, Ordering::SeqCst);
    let result = work();
    (
        result,
        ALLOCATIONS.load(Ordering::SeqCst) - before,
        PEAK.load(Ordering::SeqCst) - held,
    )
}

/// One test alone: the test harness runs others at once, and they would be counted.
#[test]
fn what_the_library_allocates_is_counted() {
    let long = vec![b'a'; 10_000];
    let wide = "\u{1F600}".repeat(2_500).into_bytes();
    let faulty: Vec<u8> = [0xE2, 0x82, 0x41, 0xFF, 0xF0, 0x9F].repeat(100);
    let escapes = "\u{E0020}\u{FEFF}\u{0}\u{110BD}\u{FFFB}\u{1D173}\u{FFFC}\"a"
        .repeat(200)
        .into_bytes();
    let texts: [&[u8]; 8] = [
        b"",
        b"abc",
        "a\u{20AC}\u{1F600}".as_bytes(),
        &[0xE2, 0x82],
        &long,
        &wide,
        &faulty,
        &escapes,
    ];
    let (_, allocations, _) = count(|| {
        for text in texts {
            let _ = code_point_length(text);
            let _ = utf16_length(text);
            let _ = is_longer_than_code_points_bytes(text, 3);
            let _ = is_longer_than_code_points_bytes(text, 1_000);
            let _ = is_shorter_than_code_points_bytes(text, 3);
            let _ = is_shorter_than_code_points_bytes(text, 1_000);
            if let Ok(text) = core::str::from_utf8(text) {
                let _ = is_longer_than_code_points(text, 3);
                let _ = is_longer_than_code_points(text, 1_000);
                let _ = is_shorter_than_code_points(text, 3);
                let _ = is_shorter_than_code_points(text, 1_000);
            }
            let _ = utf8_index(text, 2);
            let _ = utf8_index(text, 1_000_000);
            let _ = code_point_index(text, 2);
            let _ = code_point_index(text, usize::MAX);
        }
        let _ = utf16_index("a\u{1F600}b", 2);
        let _ = utf16_index("a\u{1F600}b", 20);
        let _ = code_point_index_of_utf16("a\u{1F600}b", 2);
        let _ = code_point_index_of_utf16("a\u{1F600}b", 20);
    });
    assert_eq!(allocations, 0, "a count, a bound and an index make none");

    // A decode, of octets that are UTF-8 and of each refusal, allocates nothing.
    let refusals: [&[u8]; 5] = [
        &[0x80],
        &[0xC0, 0xAF],
        &[0xE2, 0x82],
        &[0xF0, 0x9F, 0x98, 0x41],
        &faulty,
    ];
    let (_, allocations, _) = count(|| {
        for text in texts {
            let _ = decode_utf8(text);
        }
        for text in refusals {
            let refused = decode_utf8(text).unwrap_err();
            // A refusal is shown without a text, and a message is the caller's to make.
            let _ = (refused.reason(), refused.index(), refused.subpart_len());
        }
    });
    assert_eq!(allocations, 0, "a decode, refused or not, makes none");

    // A quotation, an escape and a name make one `String`, at the size they keep.
    for text in texts {
        let (quoted, allocations, peak) = count(|| quote(text));
        assert_eq!(allocations, 1, "{} octets", text.len());
        assert_eq!(
            (quoted.len(), quoted.capacity()),
            (quoted.len(), quoted.len())
        );
        assert_eq!(peak, quoted.len());
        let (escaped, allocations, peak) = count(|| escape(text));
        // An empty escape is the empty `String`, which holds no allocation.
        assert_eq!(
            allocations,
            usize::from(!escaped.is_empty()),
            "{} octets",
            text.len()
        );
        assert_eq!(escaped.capacity(), escaped.len());
        assert_eq!(peak, escaped.len());
        // At most six octets for each octet read.
        assert!(escaped.len() <= 6 * text.len(), "{} octets", text.len());
    }
    // The dearest in memory is U+0000, which is one octet and six written.
    let zeros = vec![0u8; 1_000];
    let (escaped, allocations, peak) = count(|| escape(&zeros));
    assert_eq!((escaped.len(), allocations, peak), (6_000, 1, 6_000));
    let (name, allocations, peak) = count(|| code_point_name(0x1F600).unwrap());
    assert_eq!((name.as_str(), allocations, peak), ("U+1F600", 1, 7));
    assert_eq!(name.capacity(), 7);
    let (name, allocations, _) = count(|| code_point_name(0x41).unwrap());
    assert_eq!((name.capacity(), allocations), (6, 1));
    let (refused, allocations, _) = count(|| code_point_name(0x11_0000));
    assert_eq!(
        (refused.is_err(), allocations),
        (true, 0),
        "a refusal makes none"
    );
}
