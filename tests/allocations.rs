//! What the library allocates, counted, and the most it holds at once. A count, a bound, an index
//! and a refusal allocate nothing; a quotation, an escape and a name allocate once, a `String` of
//! exactly the size they keep. The allocator counts the allocations of the thread that is inside
//! `count` and no other, so that the test harness's own threads, which allocate as they please, are
//! not in a count. It is the one place that holds `unsafe`: the allocator of the standard library
//! is wrapped to count.

// What these test is made by the `alloc` feature.
#![cfg(feature = "alloc")]
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::Ordering;

use ltr8_unicode_units::{
    code_point_index, code_point_index_of_utf16, code_point_length, code_point_name, decode_utf8,
    escape, is_longer_than_code_points, is_longer_than_code_points_bytes,
    is_shorter_than_code_points, is_shorter_than_code_points_bytes, quote, utf8_index, utf16_index,
    utf16_length,
};

struct Counting;

/// What one thread has counted. Every cell is a `const` initializer, which needs no lazy set-up and
/// so allocates nothing, which an allocator may not do, and each thread has its own, so that a
/// test that runs beside another is not in its count.
struct Tally {
    /// Whether this thread is inside `count`.
    here: Cell<bool>,
    allocations: Cell<usize>,
    /// What the thread holds from where it began. A block made before a count and freed in it takes
    /// it below the start, which is why it is signed.
    live: Cell<isize>,
    peak: Cell<isize>,
}

thread_local! {
    static TALLY: Tally = const {
        Tally {
            here: Cell::new(false),
            allocations: Cell::new(0),
            live: Cell::new(0),
            peak: Cell::new(0),
        }
    };
}

/// Runs `then` on the thread's tally if the thread is inside `count`. A thread that is ending has
/// no tally, and is not counted.
fn counted(then: impl FnOnce(&Tally)) {
    let _ = TALLY.try_with(|tally| {
        if tally.here.get() {
            then(tally);
        }
    });
}

fn grow(by: usize) {
    counted(|tally| {
        let live = tally.live.get() + by as isize;
        tally.live.set(live);
        tally.peak.set(tally.peak.get().max(live));
    });
}

fn shrink(by: usize) {
    counted(|tally| tally.live.set(tally.live.get() - by as isize));
}

// SAFETY: every call is passed on to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        counted(|tally| tally.allocations.set(tally.allocations.get() + 1));
        grow(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        shrink(layout.size());
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        counted(|tally| tally.allocations.set(tally.allocations.get() + 1));
        shrink(layout.size());
        grow(size);
        unsafe { System.realloc(pointer, layout, size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The allocations that `work` makes on this thread, and the most it held at once above what was
/// held before.
fn count<R>(work: impl FnOnce() -> R) -> (R, usize, usize) {
    TALLY.with(|tally| {
        tally.allocations.set(0);
        tally.live.set(0);
        tally.peak.set(0);
        tally.here.set(true);
    });
    let result = work();
    let (allocations, peak) = TALLY.with(|tally| {
        tally.here.set(false);
        (tally.allocations.get(), tally.peak.get() as usize)
    });
    (result, allocations, peak)
}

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

/// An allocation on another thread, inside the window, is no part of the count: the harness's own
/// threads allocate while a test runs. The worker is made before the window and waits on flags,
/// which allocate nothing, so that only its work is in the window.
#[test]
fn an_allocation_on_another_thread_is_not_counted() {
    use std::hint::{black_box, spin_loop};
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    let go = Arc::new(AtomicBool::new(false));
    let done = Arc::new(AtomicBool::new(false));
    let worker = {
        let (go, done) = (go.clone(), done.clone());
        std::thread::spawn(move || {
            while !go.load(Ordering::SeqCst) {
                spin_loop();
            }
            for _ in 0..100 {
                black_box(Vec::<u8>::with_capacity(4096));
            }
            done.store(true, Ordering::SeqCst);
        })
    };
    let (_, allocations, peak) = count(|| {
        go.store(true, Ordering::SeqCst);
        while !done.load(Ordering::SeqCst) {
            spin_loop();
        }
    });
    worker.join().unwrap();
    assert_eq!((allocations, peak), (0, 0));
    // The same allocation on the counting thread is counted, so the test could fail.
    let (_, allocations, peak) = count(|| black_box(Vec::<u8>::with_capacity(4096)));
    assert_eq!((allocations, peak), (1, 4096));
}
