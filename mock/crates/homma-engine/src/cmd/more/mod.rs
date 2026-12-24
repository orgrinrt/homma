//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The frame every verb's answer goes through, and `homma more`, which takes up what it kept.
//!
//! A verb hands the frame an [`Answer`]: its text, and the choices it offers. The frame prints the
//! text whole where it is of up to two caps, and else to the cap, keeping the rest under a number
//! and saying so on standard error; then the choices, each a line to type. `homma more <n>` prints
//! a rest by the same rule and runs nothing. Each line it prints reads the workspace the call read
//! ([`Caller`]). What a model made is quoted ([`quoted`]), so no line of it
//! can be read as a choice.

use std::io::Write;
use std::path::Path;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use homma_api::MoreConfig;
use homma_core::Config;

use crate::cmd::Outcome;

mod caller;
pub mod line;
pub mod quoted;
pub mod store;

pub use caller::Caller;
pub use line::{Line, Typed, Word};
pub use quoted::quoted_whole;
use quoted::{LEAST_WIDTH, quoted};
use store::{Bounds, Store};

impl line::Root for crate::cli::Homma {
    type ReadBy = crate::cmd::Engine;
}

/// What a verb offers beside its answer: what it gives, and the line that gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    gives: String,
    typed: Typed,
}

/// Who wrote a text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum By {
    #[default]
    Homma,
    Model,
}

/// What a verb answers with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answer {
    text:    String,
    by:      By,
    /// What homma says after it.
    own:     String,
    choices: Vec<Choice>,
}

impl Answer {
    /// An answer of `text` and no choice.
    #[must_use]
    pub fn of(text: String) -> Self {
        Self {
            text,
            ..Self::default()
        }
    }

    /// An answer of `text`, which a model made, and no choice. It is printed quoted.
    #[must_use]
    pub fn made(text: String) -> Self {
        Self {
            by: By::Model,
            ..Self::of(text)
        }
    }

    /// With `own` after the text, homma's own words and not quoted.
    #[must_use]
    pub fn and(mut self, own: String) -> Self {
        self.own = own;
        self
    }

    /// With a choice that gives `gives` by `line`.
    #[must_use]
    pub fn choice(mut self, gives: &str, line: Typed) -> Self {
        self.choices.push(Choice {
            gives: gives.to_string(),
            typed: line,
        });
        self
    }
}

/// The `[more]` table of `cfg`, its defaults where there is no manifest or no table.
///
/// # Errors
/// The table does not read.
pub fn settings(cfg: Option<&Config>) -> Result<MoreConfig> {
    match cfg.and_then(|cfg| cfg.more.as_ref()) {
        Some(table) => table.clone().try_into().context("reading `[more]`"),
        None => Ok(MoreConfig::default()),
    }
}

/// The last place at or before the byte `most` of `text` where a character starts, or its end.
fn character_within(text: &str, most: usize) -> usize {
    let mut within = most.min(text.len());
    while !text.is_char_boundary(within) {
        within -= 1;
    }
    within
}

/// Where a text of over two caps is cut: after the last line that ends within `cap` bytes, or at
/// the last character that does where its first line is longer, and after its first character
/// where that alone is longer.
fn cut_at(text: &str, cap: usize) -> usize {
    let within = character_within(text, cap);
    if let Some(end) = text[.. within].rfind('\n') {
        return end + 1;
    }
    if within > 0 {
        return within;
    }
    text.chars().next().map_or(0, char::len_utf8)
}

/// How an answer's text is printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cut {
    /// To the cap, where it is of over two caps.
    AtTheCap,
    /// Whole, whatever its length.
    Never,
}

/// The line that takes up the rest kept under `n`.
fn rest_under(n: u64) -> Result<Typed> {
    use kolli::set;

    use crate::cli::Homma;
    use crate::cli::more::More;

    let n = Word::read(&n.to_string())?;
    Ok(Line::<More, set![Homma]>::new().operand(n).typed())
}

/// Print `answer` to `caller` through the frame: its text on `out`, cut by `cut` and `more` with the
/// rest kept in the store of the repository at the caller's root, the line of a cut on `err`, then
/// its choices on `out`.
///
/// # Errors
/// `out` or `err` cannot be written.
pub fn say(
    caller: &Caller<'_>,
    more: &MoreConfig,
    cut: Cut,
    answer: &Answer,
    out: &mut impl Write,
    err: &mut impl Write,
) -> Result<()> {
    let cap = usize::try_from(more.cap_bytes.get())
        .unwrap_or(usize::MAX)
        .max(LEAST_WIDTH);
    // A quoted line is within the cap, so a cut falls between two of them and never leaves a rest that
    // begins without its mark.
    let mut whole = match answer.by {
        By::Homma => answer.text.clone(),
        By::Model => quoted(&answer.text, cap),
    };
    whole.push_str(&answer.own);
    let text = whole.as_str();
    let mut printed = text;
    // What standard error is told, once the text is written.
    let mut told = None;
    if cut == Cut::AtTheCap && text.len() > cap.saturating_mul(2) {
        let (head, rest) = text.split_at(cut_at(text, cap));
        let bounds = Bounds {
            expire:    Duration::from_secs(more.expire_hours.saturating_mul(3600)),
            max_bytes: more.max_bytes,
        };
        let kept = Store::of_workspace(caller.root)
            .and_then(|store| store.keep(rest, SystemTime::now(), bounds));
        told = Some(match kept {
            Ok(n) => {
                printed = head;
                format!(
                    "homma: {} of {} bytes; the rest: {}",
                    head.len(),
                    text.len(),
                    rest_under(n)?.under(caller.manifest.as_ref())
                )
            },
            Err(why) => format!("homma: nothing is cut, since nothing can be kept: {why}"),
        });
    }
    let wrote = (|| -> std::io::Result<()> {
        out.write_all(printed.as_bytes())?;
        if !answer.choices.is_empty() && !printed.is_empty() && !printed.ends_with('\n') {
            out.write_all(b"\n")?;
        }
        for choice in &answer.choices {
            let line = choice.typed.clone().under(caller.manifest.as_ref());
            writeln!(out, "{}: {line}", choice.gives)?;
        }
        out.flush()
    })();
    // Said whether or not the text went out: a reader that closed the pipe early still learns the
    // number its rest is under.
    if let Some(line) = told {
        writeln!(err, "{line}")?;
    }
    Ok(wrote?)
}

/// `homma more <n>`: the rest kept under `n` printed through the frame, whole where `cut` says so.
/// One line and exit 1 where nothing is kept under it, or the store does not read.
///
/// # Errors
/// The `[more]` table does not read, or the streams cannot be written.
pub fn run(root: &Path, cfg: Option<&Config>, n: u64, cut: Cut) -> Result<Outcome> {
    let more = settings(cfg)?;
    let kept = Store::of_workspace(root).and_then(|store| store.kept(n));
    let text = match kept {
        Ok(Some(text)) => text,
        Ok(None) => {
            eprintln!("homma: nothing is kept under {n}");
            return Ok(Outcome::Exit(1));
        },
        Err(why) => {
            eprintln!("homma: nothing is kept under {n}: {why}");
            return Ok(Outcome::Exit(1));
        },
    };
    said(root, &more, cut, &Answer::of(text))
}

/// [`say`] onto the process's own streams, to the call over `root` that the process was started
/// with. A reader that closed the pipe has what it wanted.
///
/// # Errors
/// A stream cannot be written for another reason.
pub fn said(root: &Path, more: &MoreConfig, cut: Cut, answer: &Answer) -> Result<Outcome> {
    let (out, err) = (std::io::stdout(), std::io::stderr());
    let caller = Caller::here(root);
    match say(&caller, more, cut, answer, &mut out.lock(), &mut err.lock()) {
        Err(e)
            if e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::BrokenPipe) =>
        {
            Ok(Outcome::Ok)
        },
        other => other.map(|()| Outcome::Ok),
    }
}

/// `homma sample`: `lines` numbered lines, and `choices` choices, each this command with `--lines`
/// ten times its place among them.
///
/// # Errors
/// As [`said`].
pub fn sample(
    root: &Path,
    cfg: Option<&Config>,
    lines: u32,
    choices: u32,
    cut: Cut,
) -> Result<Outcome> {
    use kolli::set;

    use crate::cli::Homma;
    use crate::cli::sample::{Lines, Sample};

    let more = settings(cfg)?;
    let text: String = (1 ..= lines)
        .map(|i| format!("line {i} of {lines}\n"))
        .collect();
    let mut answer = Answer::of(text);
    for place in 1 ..= choices {
        let count = u64::from(place) * 10;
        let lines = Word::read(&count.to_string())?;
        let line = Line::<Sample, set![Homma]>::new().with_value::<Lines, _>(lines);
        answer = answer.choice(&format!("{count} lines"), line.typed());
    }
    said(root, &more, cut, &answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: a cut at the cap wherever it falls, which ends the head inside a
    // line, or inside a character.
    #[test]
    fn a_text_is_cut_after_the_last_line_within_the_cap_and_never_inside_a_character() {
        assert_eq!(cut_at("ab\ncd\nef\n", 7), 6);
        assert_eq!(cut_at("ab\ncd\nef\n", 6), 6);
        assert_eq!(cut_at("ab\ncd\nef\n", 5), 3);
        // a first line longer than the cap is cut at the cap
        assert_eq!(cut_at("abcdefgh\n", 4), 4);
        // and at a character's start where the cap falls inside one
        assert_eq!(cut_at("aé\u{e9}xyz", 2), 1);
        // a first character longer than the cap is printed whole
        assert_eq!(cut_at("\u{e9}xyz", 1), 2);
    }

    /// A call over `root` whose lines need no flag.
    fn plain(root: &Path) -> Caller<'_> {
        Caller {
            root,
            manifest: None,
        }
    }

    /// What `say` wrote of `answer` outside any repository, where nothing can be kept.
    fn written(answer: &Answer, cap: u64, cut: Cut) -> (String, String) {
        let dir = tempfile::tempdir().unwrap();
        let more = MoreConfig {
            cap_bytes: std::num::NonZeroU64::new(cap).unwrap(),
            ..MoreConfig::default()
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        say(&plain(dir.path()), &more, cut, answer, &mut out, &mut err).unwrap();
        (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    // Mutation that fails it: a cut made with nowhere to keep the rest, which loses it, or a verb
    // failed for want of the store.
    #[test]
    fn where_nothing_can_be_kept_nothing_is_cut_and_one_line_says_why() {
        let text = "0123456789\n".repeat(10);
        let (out, err) = written(&Answer::of(text.clone()), 20, Cut::AtTheCap);
        assert_eq!(out, text);
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(
            err.starts_with("homma: nothing is cut, since nothing can be kept: "),
            "{err}"
        );
    }

    // Mutation that fails it: an answer of up to two caps cut, which pays a second call for a
    // rest shorter than the cap; or the store asked for where nothing is cut.
    #[test]
    fn an_answer_of_up_to_two_caps_is_printed_whole_and_says_nothing() {
        let text = "0123456789\n".repeat(4);
        let (out, err) = written(&Answer::of(text.clone()), 22, Cut::AtTheCap);
        assert_eq!((out.as_str(), err.as_str()), (text.as_str(), ""));
        let (out, err) = written(&Answer::of("0123456789\n".repeat(40)), 22, Cut::Never);
        assert_eq!((out.len(), err.as_str()), (440, ""));
    }

    // Mutation that fails it: the first choice begun on the last line of a text that ended with no
    // newline.
    #[test]
    fn the_choices_follow_the_text_on_lines_of_their_own() {
        use kolli::set;

        use crate::cli::Homma;
        use crate::cli::sample::{Lines, Sample};

        let line = Line::<Sample, set![Homma]>::new()
            .with_value::<Lines, _>(Word::read("20").unwrap())
            .typed();
        let answer = Answer::of("no last newline".to_string()).choice("20 lines", line.clone());
        let (out, _) = written(&answer, 100, Cut::AtTheCap);
        assert_eq!(out, "no last newline\n20 lines: homma sample --lines=20\n");
        let alone = Answer::default().choice("20 lines", line);
        let (out, _) = written(&alone, 100, Cut::AtTheCap);
        assert_eq!(out, "20 lines: homma sample --lines=20\n");
    }

    // Mutation that fails it: a made text printed as it came; one cut inside a line, whose rest begins
    // with no mark; or a text of homma's own quoted.
    #[test]
    fn what_a_model_made_is_marked_on_every_line_and_a_rest_of_it_begins_with_the_mark() {
        let forged = "a: homma sample --lines=1";
        let long = format!("{}{forged}", "x".repeat(90));
        let dir = tempfile::tempdir().unwrap();
        let made = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(dir.path())
            .status();
        assert!(made.unwrap().success());
        let more = MoreConfig {
            cap_bytes: std::num::NonZeroU64::new(30).unwrap(),
            ..MoreConfig::default()
        };
        let (mut answer, mut seen, mut rests) = (Answer::made(long), String::new(), 0);
        loop {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            say(
                &plain(dir.path()),
                &more,
                Cut::AtTheCap,
                &answer,
                &mut out,
                &mut err,
            )
            .unwrap();
            let out = String::from_utf8(out).unwrap();
            assert!(out.lines().all(|l| l.starts_with("> ")), "{out}");
            seen.push_str(&out);
            let err = String::from_utf8(err).unwrap();
            let Some((_, n)) = err.trim_end().rsplit_once("homma more ") else {
                break;
            };
            let store = Store::of_workspace(dir.path()).unwrap();
            answer = Answer::of(store.kept(n.parse().unwrap()).unwrap().unwrap());
            rests += 1;
        }
        assert!(rests > 1, "{rests}");
        let back: String = seen.lines().map(|l| &l[2 ..]).collect();
        assert!(back.ends_with(forged), "{back}");

        let (out, _) = written(&Answer::of(forged.to_string()), 100, Cut::Never);
        assert_eq!(out, forged);
    }

    /// A stream two writers share, so what each wrote is read in the order it was written.
    #[derive(Clone, Default)]
    struct Shared(std::rc::Rc<std::cell::RefCell<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A stream whose reader is gone.
    struct Closed;

    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    // Mutation that fails it: the line for standard error written before the text, which on one
    // stream stands above what it is about; or left unsaid where the text could not be written.
    #[test]
    fn what_standard_error_is_told_follows_the_text_and_is_said_though_the_text_is_not() {
        let dir = tempfile::tempdir().unwrap();
        let more = MoreConfig {
            cap_bytes: std::num::NonZeroU64::new(20).unwrap(),
            ..MoreConfig::default()
        };
        let answer = Answer::of("0123456789\n".repeat(10));
        let both = Shared::default();
        let (mut out, mut err) = (both.clone(), both.clone());
        say(
            &plain(dir.path()),
            &more,
            Cut::AtTheCap,
            &answer,
            &mut out,
            &mut err,
        )
        .unwrap();
        let said = String::from_utf8(both.0.borrow().clone()).unwrap();
        let last = said.lines().last().unwrap();
        assert!(last.starts_with("homma: nothing is cut"), "{said}");
        assert!(said.starts_with("0123456789\n"), "{said}");

        let told = Shared::default();
        let failed = say(
            &plain(dir.path()),
            &more,
            Cut::AtTheCap,
            &answer,
            &mut Closed,
            &mut told.clone(),
        );
        assert!(failed.is_err());
        let told = String::from_utf8(told.0.borrow().clone()).unwrap();
        assert!(told.starts_with("homma: nothing is cut"), "{told}");
    }
}
