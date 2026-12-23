//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use kolli::{Number, Text, set};

use super::*;
use crate::cli::recording::ran;
use crate::cli::values::{AtLeastOne, FilePath};
use crate::cli::{Config, Homma, local, sample, what};

fn text(text: &str) -> Word<Text> {
    Word::read(text).unwrap()
}

impl<C: Command, P: Trail, G: Settled, O: Filled> Line<C, P, G, O>
where
    C::Flags: Places,
{
    /// Every word of the line, the program's name first.
    fn words(&self) -> Vec<String> {
        [Self::names(), self.after()].concat()
    }
}

// Mutation that fails it: the flag put after `--`, where the reader takes it for an operand, or a line
// under it that the reader refuses beside the command's own flags.
#[test]
fn a_line_under_a_flag_of_the_root_is_read_back_with_its_own_words() {
    use crate::cli::diff::{Diff, Hunk};

    let flag = Above::of::<Homma, Config, _>(&Word::read("a b/homma.toml").unwrap());
    let line = Line::<Diff, set![Homma]>::new()
        .with_one_of::<Hunk, _>(Word::read("a b:3").unwrap())
        .operands(
            ["-x y", "land"]
                .map(|path| Word::read(path).unwrap())
                .into(),
        )
        .unwrap();
    let typed = line.typed().under(Some(&flag));
    assert_eq!(
        typed.to_string(),
        "homma diff '--config=a b/homma.toml' '--hunk=a b:3' -- '-x y' land"
    );
    let words = ["diff", "--config=a b/homma.toml", "--hunk=a b:3", "--", "-x y", "land"];
    let seen = ran(&words);
    assert_eq!(seen.ran, "diff");
    assert_eq!(seen.all("hunk"), ["a b:3"]);
    assert_eq!(seen.all("path"), ["-x y", "land"]);
}

// Mutation that fails it: the flag put before the names, so the line no longer begins with the verb, or
// after the line's own words.
#[test]
fn a_flag_of_the_root_stands_after_the_names_and_before_every_other_word() {
    let flag = Above::of::<Homma, Config, _>(&Word::read("a b/homma.toml").unwrap());
    let set = Line::<local::Set, set![local::Local, Homma]>::new()
        .operand(text("-x y"))
        .operand(text("land"));
    assert_eq!(
        set.typed().under(Some(&flag)).to_string(),
        "homma local set '--config=a b/homma.toml' -- '-x y' land"
    );
    let bare = Line::<sample::Sample, set![Homma]>::new().typed();
    assert_eq!(
        bare.clone().under(Some(&flag)).to_string(),
        "homma sample '--config=a b/homma.toml'"
    );
    assert_eq!(bare.clone().under(None), bare);
}

// Mutation that fails it: the trail written nearest first, which gives `sample homma`, or a
// value put after its flag as a word of its own.
#[test]
fn a_line_names_the_commands_from_the_root_and_writes_a_value_onto_its_flag() {
    let line = Line::<sample::Sample, set![Homma]>::new()
        .with_value::<sample::Lines, _>(Word::read("40").unwrap());
    assert_eq!(line.words(), ["homma", "sample", "--lines=40"]);
    assert_eq!(line.typed().to_string(), "homma sample --lines=40");
}

// Mutation that fails it: no `--` before an operand that opens with a dash, which the reader
// takes for a flag, or a value cut at its space.
#[test]
fn a_line_is_read_back_by_the_reader_as_the_words_it_was_built_of() {
    let line = Line::<what::What, set![Homma]>::new()
        .with::<what::NoMock, _>()
        .with_value::<what::Brief, _>(Word::read("a b").unwrap());
    let seen = read_back(&line.words());
    assert_eq!(seen.ran, "what");
    assert!(seen.on("no-mock"));
    assert_eq!(seen.one("brief"), Some("a b"));

    let line = Line::<local::Set, set![local::Local, Homma]>::new()
        .operand(text("-x y"))
        .operand(text("land"));
    let seen = read_back(&line.words());
    assert_eq!(seen.ran, "local set");
    assert_eq!(seen.one(local::Key::NAME), Some("-x y"));
    assert_eq!(seen.one(local::Setting::NAME), Some("land"));
}

/// What the reader ran of `words`, the program's name first among them.
fn read_back(words: &[String]) -> crate::cli::recording::Seen {
    let after: Vec<&str> = words[1 ..].iter().map(String::as_str).collect();
    ran(&after)
}

// Mutation that fails it: a flag of either kind written with its value as a word of its own, or
// the operands written in another order than they were given.
#[test]
fn a_needed_and_an_attached_flag_and_each_kind_of_operand_are_read_back() {
    use crate::cli::summarise;

    let line = Line::<summarise::Summarise, set![Homma]>::new()
        .with_value::<summarise::Brief, _>(text("what is kept"))
        .operand(Word::read("-a file").unwrap());
    let seen = read_back(&line.words());
    assert_eq!(
        (seen.ran, seen.one("brief")),
        ("summarise", Some("what is kept"))
    );
    assert_eq!(seen.one("file"), Some("-a file"));

    let line = Line::<local::Set, set![local::Local, Homma]>::new()
        .operand(Word::read("tools.msg.as").unwrap())
        .operand(Word::read("a name").unwrap());
    let seen = read_back(&line.words());
    assert_eq!(seen.ran, "local set");
    assert_eq!(seen.one(local::Key::NAME), Some("tools.msg.as"));
    assert_eq!(seen.one(local::Setting::NAME), Some("a name"));

    #[cfg(feature = "search")]
    {
        use crate::cli::search;

        let line = Line::<search::Search, set![Homma]>::new()
            .with_value::<search::Spoken, _>(text("false"));
        let seen = read_back(&line.words());
        assert_eq!(seen.ran, "search");
        assert_eq!(seen.search.unwrap().spoken.as_deref(), Some("false"));
    }
}

// Mutation that fails it: `--` written only before a word that opens with a dash, under which an
// operand that is a command's name runs that command.
#[test]
fn an_operand_named_as_a_command_beside_it_is_an_operand() {
    use crate::cli::release::versions::Versions;
    use crate::cli::release::{Release, Repo};

    let line = Line::<Versions, set![Release, Homma]>::new().operand(Word::read("plan").unwrap());
    let words = line.words();
    assert_eq!(words, ["homma", "release", "versions", "--", "plan"]);
    let after: Vec<&str> = words[1 ..].iter().map(String::as_str).collect();
    let seen = ran(&after);
    assert_eq!(seen.ran, "release versions");
    assert_eq!(seen.one(<Repo as Operand>::NAME), Some("plan"));
}

// Mutation that fails it: a word made of any text, which the reader refuses once it is typed.
#[test]
fn a_text_its_value_type_refuses_and_one_with_a_nul_make_no_word() {
    assert!(matches!(
        Word::<Number>::read("many"),
        Err(Unread::Refused(_))
    ));
    assert!(matches!(
        Word::<AtLeastOne>::read("0"),
        Err(Unread::Refused(_))
    ));
    assert!(matches!(
        Word::<FilePath>::read(""),
        Err(Unread::Refused(_))
    ));
    assert!(matches!(Word::<Text>::read("a\0b"), Err(Unread::Nul)));
    assert!(Word::<Text>::read("").is_ok());
}

// Mutation that fails it: a quote inside a word closed and not opened again, a `$` or a glob
// left where a shell expands it, or a newline left as it is, which is two lines.
#[cfg(unix)]
#[test]
fn a_typed_line_is_one_line_a_shell_reads_back_as_the_words_it_was_built_of() {
    read_back_by_a_shell(
        &Line::<what::What, set![Homma]>::new()
            .with_value::<what::Brief, _>(Word::read("a b's \"so\" $HOME *").unwrap()),
    );
    read_back_by_a_shell(
        &Line::<local::Set, set![local::Local, Homma]>::new()
            .operand(text("-x y"))
            .operand(text("two\nlines, a \\n, it's\t\u{1b}[1m \u{85}7")),
    );
}

/// Holds `line` to one line that a shell reads back as its words.
#[cfg(unix)]
fn read_back_by_a_shell<C: Command, P: Trail, G: Settled, O: Filled>(line: &Line<C, P, G, O>)
where
    C::Flags: Places,
{
    let typed = line.typed().to_string();
    assert!(!typed.chars().any(char::is_control), "{typed:?}");
    let script = format!("printf '%s\\0' {typed}");
    let out = std::process::Command::new("bash")
        .args(["--noprofile", "--norc", "-c", &script])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let mut read: Vec<&str> = std::str::from_utf8(&out.stdout)
        .unwrap()
        .split('\0')
        .collect();
    assert_eq!(read.pop(), Some(""));
    assert_eq!(read, line.words());
}

// Mutation that fails it: a word with a space, a quote or a `$` left bare, which a shell reads
// as two words, an open string or a variable.
#[test]
fn a_word_a_shell_would_read_as_more_than_itself_is_in_single_quotes() {
    assert_eq!(quoted("plain-word_1./x=y"), "plain-word_1./x=y");
    assert_eq!(quoted("two words"), "'two words'");
    assert_eq!(quoted("it's"), "'it'\\''s'");
    assert_eq!(quoted("$HOME"), "'$HOME'");
    assert_eq!(quoted("a*"), "'a*'");
    assert_eq!(quoted("a\nb"), "$'a\\nb'");
    assert_eq!(quoted(""), "''");
}

// Mutation that fails it: a list written in another order, with no `--` before a word of it that opens
// with a dash, or a word more than the reader takes.
#[test]
fn a_list_and_one_of_a_flag_given_many_times_are_read_back_and_a_crowded_list_is_none() {
    use crate::cli::diff::{Diff, Hunk};

    let place = Word::read("a b:3").unwrap();
    let paths = ["-x y", "land"].map(|path| Word::read(path).unwrap());
    let line = Line::<Diff, set![Homma]>::new()
        .with_one_of::<Hunk, _>(place)
        .operands(paths.into())
        .unwrap();
    let seen = read_back(&line.words());
    assert_eq!(seen.ran, "diff");
    assert_eq!(seen.all("hunk"), ["a b:3"]);
    assert_eq!(seen.all("path"), ["-x y", "land"]);

    let crowd = |n: usize| (0 .. n).map(|_| Word::read("a").unwrap()).collect();
    let bare = || Line::<Diff, set![Homma]>::new();
    let most = crate::cli::bounds::PATHS;
    assert!(bare().operands(crowd(most)).is_ok());
    let refused = bare().operands(crowd(most + 1)).err().unwrap();
    assert_eq!(refused, Crowded {
        given: most + 1,
        most,
    });
}
