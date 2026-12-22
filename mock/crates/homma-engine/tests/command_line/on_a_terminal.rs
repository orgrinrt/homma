//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! How wide a screen is laid out where the stream it goes to is a terminal: to `COLUMNS` where that is
//! said, and whole where it is not. That a pipe is never cut is held beside the screen's other cases.

use std::io::Read;
use std::process::{Command, Stdio};

use super::pty::pair;

/// Which of the two streams of the engine is the terminal, the other a pipe.
#[derive(Clone, Copy)]
enum On {
    Output,
    Error,
}

/// What `args` prints on its terminal, with `COLUMNS` as given, or not set.
fn printed(args: &[&str], columns: Option<&str>, on: On) -> String {
    let (mut near, far) = pair();
    let mut command = Command::new(super::bin().get_program());
    command
        .args(["--dir", "/no/such/workspace"])
        .args(args)
        .env_remove("COLUMNS")
        .stdin(Stdio::null());
    if let Some(columns) = columns {
        command.env("COLUMNS", columns);
    }
    match on {
        On::Output => command.stdout(far).stderr(Stdio::null()),
        On::Error => command.stdout(Stdio::null()).stderr(far),
    };
    let mut child = command.spawn().expect("the engine starts");
    // The far end is the child's alone once the command that holds a copy is gone, so the near end reads
    // to an error when the child ends.
    drop(command);
    let mut said = Vec::new();
    let mut some = [0u8; 1024];
    while let Ok(n @ 1 ..) = near.read(&mut some) {
        said.extend_from_slice(&some[.. n]);
    }
    child.wait().expect("the engine ends");
    String::from_utf8(said).expect("text").replace("\r\n", "\n")
}

/// The end of the longest summary on the screen of `release`.
const END: &str = "the publishes and the badges\n";

/// Whether every row of a command on `screen` fits `width` columns. The summary under the usage line is
/// not a row and is not cut.
fn fits(screen: &str, width: usize) -> bool {
    screen
        .lines()
        .filter(|line| line.starts_with("  "))
        .all(|line| line.chars().count() <= width)
}

#[test]
fn help_on_a_terminal_that_says_its_width_fits_it() {
    let screen = printed(&["release", "--help"], Some("60"), On::Output);
    assert!(screen.starts_with("usage: homma release"), "{screen}");
    assert!(!screen.contains(END) && fits(&screen, 60), "{screen}");
}

#[test]
fn help_on_a_terminal_that_says_no_width_is_whole() {
    let screen = printed(&["release", "--help"], None, On::Output);
    assert!(screen.contains(END), "{screen}");
}

#[test]
fn the_screen_of_a_command_named_bare_asks_the_error_stream() {
    let screen = printed(&["release"], Some("60"), On::Error);
    assert!(screen.starts_with("usage: homma release"), "{screen}");
    assert!(!screen.contains(END) && fits(&screen, 60), "{screen}");
    // THE CONTROL: with no width said it is whole there too.
    assert!(printed(&["release"], None, On::Error).contains(END));
}
