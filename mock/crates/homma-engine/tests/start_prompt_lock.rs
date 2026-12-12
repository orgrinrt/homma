//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start prompt` reads its input to the end before it takes the tree's start lock, so a
//! prompt whose text is still being typed holds no start of the tree.

mod support;

use std::process::Child;
use std::time::{Duration, Instant};

use support::runs::lock_files;
use support::start::{PROMPT_TABLE, at, said, spawned, without_a_role};
use support::steps::{marks, with_steps};

/// A process of this test's own, ended and waited on when the test ends.
struct Own(Child);

impl Drop for Own {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Whether the file at `path` is locked by another, tried at once.
fn locked(path: &std::path::Path) -> bool {
    std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .is_ok_and(|file| file.try_lock().is_err())
}

#[test]
fn a_prompt_waiting_on_its_input_holds_no_start_of_the_tree() {
    // Mutation: a prompt that takes the start lock before it reads its input holds it while the
    // input stays open, so the start waits on it and does not end within the bound.
    let d = with_steps(PROMPT_TABLE, &[marks("a", "")], &[]);
    let root = d.path();
    without_a_role(root);
    let first = at(root, "startup");
    assert_eq!(first.status.code(), Some(0), "{}", said(&first));
    // A prompt whose input is open and holds nothing yet, as a person typing it leaves it.
    let mut prompt = Own(spawned(root, &["prompt", "--text"]));
    let start_lock = &lock_files(root)[2];
    // Time for the prompt to take any lock it takes before its input ends.
    let until = Instant::now() + Duration::from_secs(3);
    while Instant::now() < until && !locked(start_lock) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut start = Own(spawned(root, &[]));
    {
        use std::io::Write;
        let mut input = start.0.stdin.take().unwrap();
        input.write_all(b"{\"source\":\"resume\"}").unwrap();
    }
    let until = Instant::now() + Duration::from_secs(30);
    let mut ended = None;
    while Instant::now() < until {
        if let Some(status) = start.0.try_wait().unwrap() {
            ended = Some(status);
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        ended.is_some_and(|status| status.success()),
        "the start ended while the prompt waited on its input: {ended:?}"
    );
    // The prompt's input closed, it reads its text and ends.
    drop(prompt.0.stdin.take());
    let status = prompt.0.wait().unwrap();
    assert!(status.success(), "{status:?}");
}
