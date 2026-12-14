//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::fs::File;
use std::path::Path;
use std::time::{Duration, Instant};

use super::super::ended::Marked;
use super::super::programs;
use super::super::record::Outcome;

/// Whether a process whose command line is `words` is running, read from the system's table of
/// processes.
fn running(words: &[&str]) -> bool {
    let wanted = words.join("\0");
    std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| std::fs::read(e.path().join("cmdline")).ok())
        .any(|line| String::from_utf8_lossy(&line).trim_end_matches('\0') == wanted)
}

// Fails where a removal's child past its limit is not ended with its group by the runner of a
// step's programs, where it is read as passed, or where its line does not name the removal and its
// limit: with `Bound::Removal` read as no bound the test would wait on a program that does not end,
// so the run is bounded by the limit of 1 s and the assertion on the time allows 120 s.
#[test]
fn removal_past_its_limit_is_ended_with_its_group_and_fails_as_a_step_past_its_limit() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let lock = File::create(dir.join("run.lock")).unwrap();
    let marked = Marked {
        file: &lock,
        tree: &dir,
    };
    let output = tempfile::tempfile().unwrap();
    let home = dir.join("home");
    let config = dir.join("config");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&config).unwrap();
    // A program that does not end, run with a home, a configuration directory and a working
    // directory under the test's own temporary directory.
    let words = ["sleep", "637"];
    let argv: Vec<String> = [
        "env".to_string(),
        format!("HOME={}", home.display()),
        format!("XDG_CONFIG_HOME={}", config.display()),
        format!("CLAUDE_CONFIG_DIR={}", config.display()),
    ]
    .into_iter()
    .chain(words.iter().map(ToString::to_string))
    .collect();
    for under in [&home, &config, &dir] {
        assert!(
            under.starts_with(&dir),
            "{} lies outside the test's directory",
            under.display()
        );
    }
    assert!(
        !running(&words),
        "a program of this test's words runs already"
    );
    let started = Instant::now();
    let taken = programs::take(
        Path::new(&dir),
        &marked,
        "takes_too_long",
        1,
        &argv,
        Duration::from_secs(1),
        &output,
    )
    .unwrap();
    assert!(started.elapsed() < Duration::from_secs(120));
    assert_eq!(taken.outcome, Outcome::Failed);
    assert!(
        taken.lines.iter().any(|l| {
            l == "the removal `takes_too_long` ran past its `limit` of 1 s and was ended with its \
                group"
        }),
        "{:?}",
        taken.lines
    );
    assert!(!running(&words), "the program outlived its group's end");
}

// Fails where the child that lists what is found under the roots, past `[start] found_seconds`, is
// not ended with its group by the same runner, is read as passed, or names a limit other than the
// key: with `Bound::Found` read as no bound the test would wait on a program that does not end, so
// the run is bounded by the key's 1 s and the assertion on the time allows 120 s.
#[test]
fn removal_s_listing_past_found_seconds_is_ended_with_its_group_and_fails() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let lock = File::create(dir.join("run.lock")).unwrap();
    let marked = Marked {
        file: &lock,
        tree: &dir,
    };
    let output = tempfile::tempfile().unwrap();
    let home = dir.join("home");
    let config = dir.join("config");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&config).unwrap();
    let words = ["sleep", "641"];
    let argv: Vec<String> = [
        "env".to_string(),
        format!("HOME={}", home.display()),
        format!("XDG_CONFIG_HOME={}", config.display()),
        format!("CLAUDE_CONFIG_DIR={}", config.display()),
    ]
    .into_iter()
    .chain(words.iter().map(ToString::to_string))
    .collect();
    for under in [&home, &config, &dir] {
        assert!(
            under.starts_with(&dir),
            "{} lies outside the test's directory",
            under.display()
        );
    }
    assert!(
        !running(&words),
        "a program of this test's words runs already"
    );
    let started = Instant::now();
    let taken = programs::list(
        Path::new(&dir),
        &marked,
        1,
        &argv,
        Duration::from_secs(1),
        &output,
    )
    .unwrap();
    assert!(started.elapsed() < Duration::from_secs(120));
    assert_eq!(taken.outcome, Outcome::Failed);
    assert!(
        taken.lines.iter().any(|l| {
            l == "the listing of what is found under the roots ran past `[start] found_seconds` of \
                1 s and was ended with its group"
        }),
        "{:?}",
        taken.lines
    );
    assert!(!running(&words), "the program outlived its group's end");
}
