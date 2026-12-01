//! How current an index was made before it was asked, read off the state the command gave it, and
//! what its line adds where it was not asked: the command that builds or rewrites it, and which way
//! a file of another format is out.
//!
//! Nothing here opens, refreshes or measures: the command does, and says the state. What is homma's
//! is how the state is said on the index's line.

use serde::Serialize;

use super::command::State;

/// How current an index was made for the question, or how far from current it was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Currency {
    /// Brought current: what the refresh moved, nothing at all where it was current already.
    Refreshed {
        added:   usize,
        changed: usize,
        removed: usize,
        /// Commits of a repository's history read, new to the index.
        commits: usize,
    },
    /// Not brought current, and measured.
    Behind {
        /// Files new, moved or gone since the index read them.
        files:   usize,
        /// Commits the index does not hold, where it keeps a history.
        commits: usize,
        /// Why it was not brought current.
        why:     String,
    },
    /// Not brought current, and not measurable.
    Unknown {
        /// Why neither could be done.
        why: String,
    },
}

impl Currency {
    /// The outcome as the index's line says it.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Refreshed {
                added: 0,
                changed: 0,
                removed: 0,
                commits: 0,
            } => "current".to_string(),
            Self::Refreshed {
                added,
                changed,
                removed,
                commits,
            } => {
                let read = if *commits > 0 {
                    format!(", {} read", counted(*commits, "commit"))
                } else {
                    String::new()
                };
                format!(
                    "brought current: {added} added, {changed} changed, {removed} removed{read}"
                )
            },
            Self::Behind {
                files,
                commits,
                why,
            } => {
                let behind = if *commits > 0 {
                    format!(
                        "{} and {}",
                        counted(*files, "file"),
                        counted(*commits, "commit")
                    )
                } else {
                    counted(*files, "file")
                };
                format!("behind by {behind}, not brought current: {why}")
            },
            Self::Unknown {
                why,
            } => format!("how far behind is not known: {why}"),
        }
    }
}

/// `n` of `what`, in its number.
fn counted(n: usize, what: &str) -> String {
    if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") }
}

/// The state the command gave an index as how current it was made, where it was asked, and the
/// notes its line adds: for a file that records no definition, `build` as the command that writes
/// one; for one not built, `build` as the command that builds it; for one of another format, which
/// way it is out and what moves it.
#[must_use]
pub fn of(state: &State, build: Option<&str>) -> (Option<Currency>, Vec<String>) {
    match state {
        State::Current => {
            (
                Some(Currency::Refreshed {
                    added:   0,
                    changed: 0,
                    removed: 0,
                    commits: 0,
                }),
                Vec::new(),
            )
        },
        State::Refreshed {
            added,
            changed,
            removed,
            commits,
        } => {
            (
                Some(Currency::Refreshed {
                    added:   *added,
                    changed: *changed,
                    removed: *removed,
                    commits: *commits,
                }),
                Vec::new(),
            )
        },
        State::Behind {
            files,
            commits,
            why,
        } => {
            (
                Some(Currency::Behind {
                    files:   *files,
                    commits: *commits,
                    why:     why.clone().unwrap_or_default(),
                }),
                Vec::new(),
            )
        },
        State::Unknown {
            why,
        } => {
            let writes = build
                .map(|b| format!("; {b} writes one"))
                .unwrap_or_default();
            (
                Some(Currency::Unknown {
                    why: format!("{why}{writes}"),
                }),
                Vec::new(),
            )
        },
        State::NotBuilt => {
            (
                None,
                build.map(|b| format!("built by {b}")).into_iter().collect(),
            )
        },
        State::OtherFormat {
            field,
            stored,
            reads,
        } => {
            (
                None,
                other_format(field, *stored, *reads, build)
                    .into_iter()
                    .collect(),
            )
        },
        State::Refused {
            ..
        } => (None, Vec::new()),
    }
}

/// For a file of another format than the command reads, its chunker or its extraction, which way it
/// is out and what moves it, from the version the file holds and the one the command reads: an
/// older one is written again by its own `build`, a newer one is read by a command built from the
/// index crate's trunk. The question never writes it itself.
#[must_use]
pub fn other_format(field: &str, stored: u32, reads: u32, build: Option<&str>) -> Option<String> {
    match stored.cmp(&reads) {
        std::cmp::Ordering::Less => {
            Some(match build {
                Some(b) => {
                    format!(
                        "written again by {b}; the command reads {field} {reads}, so a build of \
                         the index crate older than that writes it to be refused again"
                    )
                },
                None => format!("of an older {field}; the command reads {field} {reads}"),
            })
        },
        std::cmp::Ordering::Greater => {
            Some(format!(
                "the command reads {field} {reads}; a command built from the index crate's trunk \
                 reads it, and the file is left as it is"
            ))
        },
        std::cmp::Ordering::Equal => None,
    }
}
