//! An index brought current before it is asked, through the index crate's own refresh under the
//! definition its file records; and where that cannot be, how far behind it is and why.
//!
//! Nothing here walks, lists or measures: the refresh and the measure are the index crate's, read
//! off the file itself. What is homma's is which of the two is tried and how the outcome is said.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use muisti::layer::{self, Index};
use muisti::repo::Words;
use muisti::{Embedder, Error};
use serde::Serialize;

use super::discover::Place;

/// How current a place was made before it was asked, where its file opened, and what the refresh
/// could not read.
pub type Opened = (Option<Currency>, Vec<String>);

/// What a run waits for other writers of its indexes, all of them together.
#[derive(Debug)]
pub(super) struct Wait {
    /// The most of it, as the run was given it.
    most: Duration,
    left: Duration,
}

impl Wait {
    /// A run's that waits at most `secs` seconds and has waited for nothing.
    pub(super) const fn of(secs: u64) -> Self {
        let most = Duration::from_secs(secs);
        Self {
            most,
            left: most,
        }
    }

    /// What `refresh` gives with no wait; and where another writer holds the index, what it gives with a
    /// wait of all that is left. What the second took is taken off what is left, the work after the wait
    /// with it, and one that waited in vain leaves nothing.
    pub(super) fn within<T>(
        &mut self,
        mut refresh: impl FnMut(Duration) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let tried = refresh(Duration::ZERO);
        if !matches!(tried, Err(Error::Busy(_))) || self.left.is_zero() {
            return tried;
        }
        let since = Instant::now();
        let waited = refresh(self.left);
        self.left = match waited {
            Err(Error::Busy(_)) => Duration::ZERO,
            _ => self.left.saturating_sub(since.elapsed()),
        };
        waited
    }
}

/// The indexes a run has brought current, by their files, and how each was. One is brought current
/// once, however many questions of the run ask it, and what is waited for them is one time for all.
#[derive(Debug)]
pub struct Brought {
    held: HashMap<PathBuf, Opened>,
    wait: Wait,
}

impl Brought {
    /// A run that has asked nothing yet, and waits at most `secs` seconds for other writers.
    #[must_use]
    pub fn waiting(secs: u64) -> Self {
        Self {
            held: HashMap::new(),
            wait: Wait::of(secs),
        }
    }

    /// The place's index opened, and brought current where the run has not done so, or the error that
    /// kept it shut; and how current it was made. Every way a search reaches a place goes through here,
    /// so a question and a listing open, refresh and say a place alike.
    pub fn open(&mut self, p: &Place) -> (Result<Index, Error>, Opened) {
        let opened = match &p.shut {
            // Stands in for the place so it stays a member; its line is the reason, not this error.
            Some(why) => Err(Error::Cache(why.clone())),
            None => layer::open(&p.index),
        };
        match opened {
            Ok(mut index) => {
                let wait = &mut self.wait;
                let how = self.held.entry(p.index.clone()).or_insert_with(|| {
                    let (c, caveats) = bring(&mut index, &mut Words, p.build.as_deref(), wait);
                    (Some(c), caveats)
                });
                (Ok(index), how.clone())
            },
            Err(e) => {
                let moves = other_format(&e, p.build.as_deref());
                (Err(e), (None, moves.into_iter().collect()))
            },
        }
    }
}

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
    /// Whether the index holds every file and commit as it is, refreshed or not.
    #[must_use]
    pub const fn is_current(&self) -> bool {
        matches!(
            self,
            Self::Refreshed { .. }
                | Self::Behind {
                    files: 0,
                    commits: 0,
                    ..
                }
        )
    }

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
                files: 0,
                commits: 0,
                why,
            } => format!("current by its files, not refreshed: {why}"),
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

/// The crate's words for a file that records no definition, with the command that writes one where
/// it is known.
fn undefined(e: &Error, build: Option<&str>) -> String {
    let writes = build
        .map(|b| format!("; {b} writes one"))
        .unwrap_or_default();
    format!("{e}{writes}")
}

/// Bring `index` current with `embedder`; where that cannot be, measure how far behind it is and
/// say why. The index stays open and readable either way, so it is asked as it stands after. A
/// file that records no definition is named with `build`, the command that writes one, where known.
/// Beside the outcome, what the refresh could not read, one sentence each.
fn bring<E: Embedder>(
    index: &mut Index,
    embedder: &mut E,
    build: Option<&str>,
    wait: &mut Wait,
) -> (Currency, Vec<String>) {
    let why = match wait.within(|wait| index.refresh_within(embedder, wait)) {
        Ok(done) => {
            return (
                Currency::Refreshed {
                    added:   done.added,
                    changed: done.changed,
                    removed: done.removed,
                    commits: done.commits,
                },
                done.caveats,
            );
        },
        Err(Error::Header {
            field: "model",
            stored,
            ..
        }) => {
            format!(
                "its vectors are `{stored}` and this search brings `{}`",
                embedder.model()
            )
        },
        Err(e @ Error::Busy(_)) => {
            format!(
                "another writer holds it, and a search waits {} s for all of them (`wait_secs` under \
                 `[search]`): {e}",
                wait.most.as_secs()
            )
        },
        Err(e @ Error::Undefined(_)) => {
            return (
                Currency::Unknown {
                    why: undefined(&e, build),
                },
                Vec::new(),
            );
        },
        Err(e) => e.to_string(),
    };
    let measured = match index.behind() {
        Ok(b) => {
            let mut why = why;
            for more in [b.definition.as_deref(), b.history.as_deref()]
                .into_iter()
                .flatten()
            {
                why.push_str("; ");
                why.push_str(more);
            }
            // Behind by nothing it could count, and with something it could not: `why` says what.
            if b.len() + b.commits == 0 && !b.is_current() {
                Currency::Unknown {
                    why,
                }
            } else {
                Currency::Behind {
                    files: b.len(),
                    commits: b.commits,
                    why,
                }
            }
        },
        Err(e @ Error::Undefined(_)) => {
            Currency::Unknown {
                why: format!("{why}; and measuring it: {}", undefined(&e, build)),
            }
        },
        Err(e) => {
            Currency::Unknown {
                why: format!("{why}; and measuring it: {e}"),
            }
        },
    };
    (measured, Vec::new())
}

/// For a file the crate refused as of another format than this build reads, its chunker or its
/// extraction, which way it is out and what moves it, read from the version the file holds and the
/// one the refusal says homma brought: an older one is written again by its own `build`, a newer
/// one is read by a build of homma against the crate's trunk. The question never writes it itself.
/// A version that does not read as a number gives no direction and no note.
pub fn other_format(e: &Error, build: Option<&str>) -> Option<String> {
    let Error::Header {
        field: field @ ("chunker" | "extraction"),
        stored,
        brought,
    } = e
    else {
        return None;
    };
    let (stored, reads): (u32, u32) = (stored.parse().ok()?, brought.parse().ok()?);
    match stored.cmp(&reads) {
        std::cmp::Ordering::Less => {
            Some(match build {
                Some(b) => {
                    format!(
                        "written again by {b}; homma reads {field} {reads}, so a build of the \
                         index crate older than that writes it to be refused again"
                    )
                },
                None => format!("of an older {field}; homma reads {field} {reads}"),
            })
        },
        std::cmp::Ordering::Greater => {
            Some(format!(
                "this build of homma reads {field} {reads}; a build of homma against the index \
                 crate's trunk reads it, and the file is left as it is"
            ))
        },
        std::cmp::Ordering::Equal => None,
    }
}
