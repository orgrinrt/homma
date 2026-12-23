//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The one reader of a patch: a change as its files and their hunks.
//!
//! One call of git gives the listing of the files and the patch. Names, counts and what became of a
//! file are read from the listing, whose fields end in a zero byte and quote nothing, and the patch is
//! walked beside it, its sections in the same order.

use std::collections::VecDeque;
use std::ops::Range;
use std::path::Path;

use super::{GitError, git_bytes};

/// What a reading of a change asks git for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    /// The lines of context round a hunk.
    pub context: u32,
    /// Whether a file that moved is looked for, or is one new and one taken away.
    pub moved:   bool,
}

/// What became of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Became {
    Changed,
    New,
    TakenAway,
    /// It was at this path.
    Moved(String),
    /// A file that is a link now, or the other way, or a repository of its own.
    OfAnotherType,
}

/// One hunk of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    /// The line of the file after the change that it begins at, 0 in one taken away.
    pub line:    u64,
    /// What git says the hunk lies in, empty where it says nothing.
    pub heading: String,
    pub added:   u64,
    pub deleted: u64,
    /// Where it stands in the patch, its header with it.
    text:        Range<usize>,
}

/// What the patch says of a file: its headers, and its hunks. A file of another type has two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    head:      Range<usize>,
    pub hunks: Vec<Hunk>,
}

/// One file of a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// Its path from the top of the tree, the one after the change where it moved.
    pub path:     String,
    pub became:   Became,
    /// Its mode before and after, where a file that stays is of another.
    pub mode:     Option<(String, String)>,
    /// The lines added and taken away, none where git holds it as not text.
    pub counts:   Option<(u64, u64)>,
    pub sections: Vec<Section>,
}

impl FileChange {
    pub fn hunks(&self) -> impl Iterator<Item = &Hunk> {
        self.sections.iter().flat_map(|section| &section.hunks)
    }
}

/// A change: the patch as git wrote it, and its files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Patch {
    /// The bytes git wrote.
    pub bytes: Vec<u8>,
    /// They as text, each byte that is not UTF-8 replaced.
    pub text:  String,
    pub files: Vec<FileChange>,
}

impl Patch {
    /// Whether every byte of it is as it was in its text.
    #[must_use]
    pub fn is_text(&self) -> bool {
        self.bytes == self.text.as_bytes()
    }

    /// `hunk` as it stands in the patch.
    #[must_use]
    pub fn hunk(&self, hunk: &Hunk) -> &str {
        &self.text[hunk.text.clone()]
    }

    /// The headers of `section` as they stand in the patch.
    #[must_use]
    pub fn head(&self, section: &Section) -> &str {
        &self.text[section.head.clone()]
    }

    /// The lines `hunk` adds, each with its number in the file after the change.
    pub fn added(&self, hunk: &Hunk) -> impl Iterator<Item = (u64, &str)> {
        let mut at = hunk.line;
        self.hunk(hunk).lines().skip(1).filter_map(move |line| {
            let here = at;
            match line.as_bytes().first() {
                Some(b'-' | b'\\') => None,
                Some(b'+') => {
                    at += 1;
                    Some((here, &line[1 ..]))
                },
                _ => {
                    at += 1;
                    None
                },
            }
        })
    }
}

/// The change git gives for `of` at the paths of `specs`, every file where there are none.
///
/// What the person set for a diff is not used where it changes what is read.
///
/// # Errors
/// git refused, or its patch does not match its listing.
pub fn read(cwd: &Path, shape: Shape, of: &[&str], specs: &[&str]) -> Result<Patch, GitError> {
    let context = format!("--unified={}", shape.context);
    let mut args = vec![
        // how a name is written in the headers, and so in the digest
        "-c",
        "core.quotePath=true",
        "diff",
        "--raw",
        "--numstat",
        "--patch",
        "-z",
        &context,
        "--inter-hunk-context=0",
        if shape.moved { "--find-renames" } else { "--no-renames" },
        // git's own limit, which a setting may lower
        "-l1000",
        "--diff-algorithm=default",
        "--indent-heuristic",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        "--no-relative",
        "--submodule=short",
        "--ignore-submodules=untracked",
        "--abbrev=12",
        "--src-prefix=a/",
        "--dst-prefix=b/",
    ];
    args.extend_from_slice(of);
    args.push("--");
    args.extend_from_slice(specs);
    // read by git before its flags
    let mut out = git_bytes(cwd, &args, &[("GIT_DIFF_OPTS", "")])?;
    let listed = out
        .windows(2)
        .position(|two| two == [0, 0])
        .map_or(out.len(), |at| at + 2);
    let bytes = out.split_off(listed);
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let files = parsed(&String::from_utf8_lossy(&out), &text)
        .map_err(|why| GitError::Unread(why.into()))?;
    Ok(Patch {
        bytes,
        text,
        files,
    })
}

/// What the listing's first half says of one file.
struct Raw<'a> {
    path:   &'a str,
    before: &'a str,
    after:  &'a str,
    status: u8,
}

/// The next name of `fields`, which is never empty.
fn name<'a>(fields: &mut std::str::Split<'a, char>) -> Result<&'a str, &'static str> {
    let name = fields.next().filter(|name| !name.is_empty());
    name.ok_or("git's listing of the change ends inside a file")
}

/// The files `listing` names, without their sections: those it gives counts for, in its order. A file
/// whose time moved and whose text did not may be listed with none.
fn listed(listing: &str) -> Result<Vec<FileChange>, &'static str> {
    const SHORT: &str = "git's listing of the change ends inside a file";
    // in the order of the counts, so two names that read alike once a byte is replaced are not one
    let mut raws = VecDeque::new();
    let mut files = Vec::new();
    let mut fields = listing.split('\0');
    while let Some(field) = fields.next() {
        if field.is_empty() {
            continue;
        }
        if let Some(raw) = field.strip_prefix(':') {
            let words: Vec<&str> = raw.split(' ').collect();
            let [before, after, _, _, status] = words[..] else {
                return Err("git's listing of the change is of another form");
            };
            let status = *status.as_bytes().first().ok_or(SHORT)?;
            let mut path = name(&mut fields)?;
            if matches!(status, b'R' | b'C') {
                path = name(&mut fields)?;
            }
            raws.push_back(Raw {
                path,
                before,
                after,
                status,
            });
            continue;
        }
        let mut words = field.splitn(3, '\t');
        let (added, deleted) = (words.next().ok_or(SHORT)?, words.next().ok_or(SHORT)?);
        let (from, path) = match words.next().ok_or(SHORT)? {
            "" => (Some(name(&mut fields)?), name(&mut fields)?),
            path => (None, path),
        };
        while raws.front().is_some_and(|raw: &Raw<'_>| raw.path != path) {
            raws.pop_front();
        }
        let raw = raws
            .pop_front()
            .ok_or("git's listing of the change counts a file it does not list")?;
        files.push(FileChange {
            path:     path.to_string(),
            became:   match (raw.status, from) {
                (b'A', _) => Became::New,
                (b'D', _) => Became::TakenAway,
                (b'T', _) => Became::OfAnotherType,
                (_, Some(from)) => Became::Moved(from.to_string()),
                _ => Became::Changed,
            },
            mode:     (matches!(raw.status, b'M' | b'R') && raw.before != raw.after)
                .then(|| (raw.before.to_string(), raw.after.to_string())),
            // not text where git gives a dash for each
            counts:   added.parse().ok().zip(deleted.parse().ok()),
            sections: Vec::new(),
        });
    }
    Ok(files)
}

/// The line and the counts of a hunk's header after its `@@ -`, and its heading.
fn header(line: &str) -> Option<(u64, u64, u64, &str)> {
    let (places, heading) = line.split_once(" @@")?;
    let (old, new) = places.split_once(" +")?;
    let two = |place: &str| -> Option<(u64, u64)> {
        match place.split_once(',') {
            Some((at, count)) => Some((at.parse().ok()?, count.parse().ok()?)),
            None => Some((place.parse().ok()?, 1)),
        }
    };
    let ((_, before), (at, after)) = (two(old)?, two(new)?);
    Some((at, before, after, heading.trim()))
}

/// The sections of the patch `text`, in its order.
///
/// A hunk's lines are counted by its header, so none of them is read as a header itself.
fn sections(text: &str) -> Result<Vec<Section>, &'static str> {
    const OTHER: &str = "the patch git gave is of another form";
    let mut found: Vec<Section> = Vec::new();
    // the lines of the hunk still to come, of the file before and of the one after
    let (mut before, mut after) = (0u64, 0u64);
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let end = at + line.len();
        if line.starts_with("diff --git ") && (before, after) == (0, 0) {
            found.push(Section {
                head:  at .. end,
                hunks: Vec::new(),
            });
            at = end;
            continue;
        }
        let section = found.last_mut().ok_or(OTHER)?;
        let one_less = |left: u64| left.checked_sub(1).ok_or(OTHER);
        match (line.as_bytes()[0], section.hunks.last_mut()) {
            // said of the line before it, which may be the hunk's last
            (b'\\', Some(hunk)) => hunk.text.end = end,
            (sign, Some(hunk)) if (before, after) != (0, 0) => {
                hunk.text.end = end;
                match sign {
                    b'+' => {
                        after = one_less(after)?;
                        hunk.added += 1;
                    },
                    b'-' => {
                        before = one_less(before)?;
                        hunk.deleted += 1;
                    },
                    // a space, or nothing where the person has blank lines written bare
                    _ => (before, after) = (one_less(before)?, one_less(after)?),
                }
            },
            _ => {
                if let Some(rest) = line.strip_prefix("@@ -") {
                    let (line, old, new, heading) = header(rest).ok_or(OTHER)?;
                    (before, after) = (old, new);
                    section.hunks.push(Hunk {
                        line,
                        heading: heading.to_string(),
                        added: 0,
                        deleted: 0,
                        text: at .. end,
                    });
                } else if section.hunks.is_empty() && !line.starts_with("@@") {
                    section.head.end = end;
                } else {
                    return Err(OTHER);
                }
            },
        }
        at = end;
    }
    if (before, after) == (0, 0) {
        Ok(found)
    } else {
        Err("the patch git gave ends inside a hunk")
    }
}

/// The files of `listing`, each with its sections of the patch `text`.
fn parsed(listing: &str, text: &str) -> Result<Vec<FileChange>, &'static str> {
    const APART: &str = "the patch git gave does not match its listing of the files";
    let mut files = listed(listing)?;
    let mut sections = sections(text)?.into_iter();
    for file in &mut files {
        let wanted = if file.became == Became::OfAnotherType { 2 } else { 1 };
        file.sections.extend(sections.by_ref().take(wanted));
        if file.sections.len() != wanted {
            return Err(APART);
        }
    }
    if sections.next().is_some() { Err(APART) } else { Ok(files) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(patch: &str) -> Result<Vec<FileChange>, &'static str> {
        parsed(
            ":100644 100644 aa bb M\0f\0\
                1\t1\tf\0\0",
            patch,
        )
    }

    // Mutation that fails it: a hunk's lines told by how they look, by which the lines this one takes
    // away and adds are the headers of a file and of a hunk.
    #[test]
    fn a_line_of_a_hunk_that_looks_like_a_header_is_a_line() {
        let patch = "diff --git a/f b/f\nindex aa..bb 100644\n--- a/f\n+++ b/f\n\
                     @@ -1,3 +1,3 @@ fn here()\n one\n--- a/x\n+++ b/x\n two\n\
                     @@ -9 +9 @@\n-diff --git a b\n+@@ -1 +1 @@\n\\ No newline at end of file\n";
        let files = one(patch).unwrap();
        let hunks: Vec<_> = files[0]
            .hunks()
            .map(|h| (h.line, h.heading.as_str(), h.added, h.deleted))
            .collect();
        assert_eq!(hunks, [(1, "fn here()", 1, 1), (9, "", 1, 1)]);
        let read = Patch {
            bytes: patch.into(),
            text: patch.to_string(),
            files,
        };
        let section = &read.files[0].sections[0];
        let put_together: String = std::iter::once(read.head(section))
            .chain(section.hunks.iter().map(|hunk| read.hunk(hunk)))
            .collect();
        assert_eq!(
            put_together, patch,
            "every byte is of the head or of a hunk"
        );
        let added: Vec<_> = read.added(&section.hunks[0]).collect();
        assert_eq!(added, [(2, "++ b/x")]);
    }

    // Mutation that fails it: a blank line of context with no space before it, as a setting has git
    // write it, taken for no line of the hunk.
    #[test]
    fn a_blank_line_of_context_is_one_with_its_space_or_without() {
        for blank in ["\n", " \n"] {
            let patch = format!("diff --git a/f b/f\n@@ -1,2 +1,3 @@\n{blank}+x\n y\n");
            let files = one(&patch).unwrap();
            assert_eq!(files[0].hunks().map(|h| h.added).sum::<u64>(), 1);
        }
    }

    // Mutation that fails it: hunks put under whichever file comes, where git listed fewer files or
    // more than its patch has.
    #[test]
    fn a_patch_that_does_not_match_its_listing_is_refused() {
        let section = "diff --git a/f b/f\n@@ -1 +1 @@\n-x\n+y\n";
        assert!(one(section).is_ok());
        for patch in [
            String::new(),
            section.repeat(2),
            "diff --cc f\n".to_string(),
            section.replace("@@ -1 +1 @@", "@@ -1,2 +1 @@"),
            section.replace("@@ -1 +1 @@", "@@@ -1 -1 +1 @@@"),
            format!("{section}* Unmerged path f\n"),
        ] {
            assert!(one(&patch).is_err(), "{patch}");
        }
        assert!(
            parsed("1\t1\tf\0\0", section).is_err(),
            "no such file is listed"
        );
        assert!(
            parsed(":100644 100644 aa bb M\0", "").is_err(),
            "it ends early"
        );
    }

    // Mutation that fails it: a file listed with no counts waited for in the patch, which has none of
    // it.
    #[test]
    fn a_file_listed_without_counts_is_no_file_of_the_change() {
        assert_eq!(parsed(":100644 100644 aa 00 M\0f\0", "").unwrap(), []);
        assert_eq!(parsed("", "").unwrap(), []);
    }

    // Mutation that fails it: what became of a file looked up by its name, where two names read alike
    // once a byte is replaced.
    #[test]
    fn two_names_that_read_alike_keep_what_became_of_each() {
        let listing = ":100644 000000 aa 00 D\0a\u{fffd}\0:000000 100644 00 bb A\0a\u{fffd}\0\
                       0\t1\ta\u{fffd}\0\
                       1\t0\ta\u{fffd}\0\0";
        let became: Vec<_> = listed(listing)
            .unwrap()
            .into_iter()
            .map(|f| f.became)
            .collect();
        assert_eq!(became, [Became::TakenAway, Became::New]);
    }
}
