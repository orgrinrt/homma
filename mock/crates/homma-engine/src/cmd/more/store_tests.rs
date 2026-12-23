//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::collections::BTreeSet;

use super::*;

const HOUR: Duration = Duration::from_secs(3600);

/// Bounds that take nothing away within a test.
const WIDE: Bounds = Bounds {
    expire:    Duration::from_secs(24 * 3600),
    max_bytes: 1 << 20,
};

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("more"));
    (dir, store)
}

// Mutation that fails it: a first number of one in every store, or a second entry written over the
// first.
#[test]
fn a_new_store_counts_from_a_number_drawn_and_each_entry_has_the_next() {
    let (_dir, store) = store();
    let now = SystemTime::now();
    let first = store.keep("one", now, WIDE).unwrap();
    assert!((100 ..= 999).contains(&first), "{first}");
    let second = store.keep("two", now, WIDE).unwrap();
    assert_eq!(second, first + 1);
    assert_eq!(store.kept(first).unwrap().as_deref(), Some("one"));
    assert_eq!(store.kept(second).unwrap().as_deref(), Some("two"));
    assert_eq!(store.kept(second + 1).unwrap(), None);
}

// Mutation that fails it: a count taken from the entries alone, which gives the number of an entry
// that is gone again once the store is empty.
#[test]
fn a_number_is_not_given_again_after_its_entry_is_taken_away() {
    let (_dir, store) = store();
    let then = SystemTime::now();
    let first = store.keep("one", then, WIDE).unwrap();
    let later = then + 48 * HOUR;
    let second = store.keep("two", later, WIDE).unwrap();
    assert_eq!(
        store.kept(first).unwrap(),
        None,
        "the first is past its time"
    );
    assert_eq!(second, first + 1);
}

// Mutation that fails it: a missing count read as a new store's, which draws a number an entry may
// hold, or a count behind an entry written over that entry.
#[test]
fn a_count_that_is_gone_or_behind_starts_above_the_highest_entry() {
    let (_dir, store) = store();
    let now = SystemTime::now();
    let first = store.keep("one", now, WIDE).unwrap();
    let second = store.keep("two", now, WIDE).unwrap();
    fs::remove_file(store.dir.join(NEXT)).unwrap();
    let third = store.keep("three", now, WIDE).unwrap();
    assert_eq!(third, second + 1);
    fs::write(store.dir.join(NEXT), first.to_string()).unwrap();
    let fourth = store.keep("four", now, WIDE).unwrap();
    assert_eq!(fourth, third + 1);
    assert_eq!(store.kept(first).unwrap().as_deref(), Some("one"));
    fs::write(store.dir.join(NEXT), "not a number").unwrap();
    assert_eq!(store.keep("five", now, WIDE).unwrap(), fourth + 1);
}

// Mutation that fails it: the size left unbounded, or the newest taken away before the oldest.
#[test]
fn past_its_size_the_store_loses_its_longest_unwritten_entries_first() {
    let (_dir, store) = store();
    let now = SystemTime::now();
    let tight = Bounds {
        expire:    24 * HOUR,
        max_bytes: 25,
    };
    let first = store.keep("0123456789", now, tight).unwrap();
    let old = fs::File::options()
        .write(true)
        .open(store.dir.join(first.to_string()))
        .unwrap();
    old.set_modified(now - HOUR).unwrap();
    let second = store.keep("0123456789", now, tight).unwrap();
    let third = store.keep("0123456789", now, tight).unwrap();
    assert_eq!(store.kept(first).unwrap(), None);
    assert!(store.kept(second).unwrap().is_some());
    assert!(store.kept(third).unwrap().is_some());
}

// Mutation that fails it: the lock not taken, under which the call keeps at once and one call's
// taking away can fall between another's count and its write.
#[test]
fn a_call_that_keeps_something_waits_while_another_holds_the_lock() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let (_dir, store) = store();
    fs::create_dir_all(&store.dir).unwrap();
    let held = fs::File::create(store.dir.join(LOCK)).unwrap();
    held.lock().unwrap();
    let kept = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let call = scope.spawn(|| {
            let n = store.keep("text", SystemTime::now(), WIDE).unwrap();
            kept.store(true, Ordering::SeqCst);
            n
        });
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            !kept.load(Ordering::SeqCst),
            "it kept while the lock was held"
        );
        held.unlock().unwrap();
        let n = call.join().unwrap();
        assert_eq!(store.kept(n).unwrap().as_deref(), Some("text"));
    });
}

// Mutation that fails it: the first line taken wrongly. That `of_workspace` takes it is held only
// where the temporary directory lies under a mount point git stops at, by the tests that count one
// line outside a repository; elsewhere git says one line and they pass either way.
#[test]
fn the_reason_nothing_is_kept_is_the_first_line_git_said() {
    let two = "fatal: not a git repository (or any parent up to mount point /tmp)\nStopping at \
               filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).";
    assert_eq!(
        first_line(two),
        "fatal: not a git repository (or any parent up to mount point /tmp)"
    );
    assert_eq!(first_line("\n  one  \n"), "one");
    assert_eq!(first_line(""), "");
}

// Mutation that fails it: the lock not taken and an entry written over one that is there, both,
// under which two of these take one number and one text is lost. Either alone holds the numbers
// apart, and the test above holds the lock.
#[test]
fn calls_at_once_each_get_a_number_of_their_own() {
    let (_dir, store) = store();
    let now = SystemTime::now();
    let numbers: Vec<u64> = std::thread::scope(|scope| {
        let calls: Vec<_> = (0 .. 16)
            .map(|i| {
                let store = &store;
                scope.spawn(move || store.keep(&format!("text {i}"), now, WIDE).unwrap())
            })
            .collect();
        calls.into_iter().map(|call| call.join().unwrap()).collect()
    });
    let distinct: BTreeSet<u64> = numbers.iter().copied().collect();
    assert_eq!(distinct.len(), 16, "{numbers:?}");
    let texts: BTreeSet<String> = numbers
        .iter()
        .map(|n| store.kept(*n).unwrap().unwrap())
        .collect();
    assert_eq!(texts.len(), 16);
}
