//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma rules load`: what a session loads, of every corpus.
//!
//! The one entry of what a session loads. It prints, a row for each kind, the
//! cards, the principles, the skills and the modes the session admits through
//! the one function that admits an item, each item with its bytes. The render
//! verbs write what it prints.

use homma_org::admit::admits;
use homma_org::modes::Modes;
use homma_org::skills::Skills;

use super::*;
use crate::cli::ModesArgs;

/// The kinds of item a session loads, in the order a report lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    /// A rule's card.
    Card,
    /// A principle's card.
    Principle,
    /// A skill, charged by its description.
    Skill,
    /// A mode's skill, charged by its description.
    Mode,
}

impl ItemKind {
    const ALL: [Self; 4] = [Self::Card, Self::Principle, Self::Skill, Self::Mode];

    const fn word(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Principle => "principle",
            Self::Skill => "skill",
            Self::Mode => "mode",
        }
    }

    /// Whether an item of this kind is a card, which a `paths:` scope can gate
    /// to load only against matching files. A skill or a mode has no such scope.
    const fn is_card(self) -> bool {
        matches!(self, Self::Card | Self::Principle)
    }
}

/// One item and what it costs a session that loads it.
#[derive(Debug, Serialize)]
pub struct CardSize {
    pub name:  String,
    pub bytes: usize,
}

/// What one kind of session loads of one kind of item.
#[derive(Debug, Serialize)]
pub struct Row {
    /// The role, `any` for a session with none, which takes every role.
    pub role:         String,
    pub place:        Place,
    pub kind:         ItemKind,
    /// The items of the kind loaded at the start of a session: for a card, those
    /// with no `paths:` scope.
    pub cards:        usize,
    pub bytes:        usize,
    /// The admitted cards loaded only against matching files, on a card row
    /// alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scoped_cards: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scoped_bytes: Option<usize>,
    /// The loaded items, largest first. Left out of the table over every kind of
    /// session, where it would be a page of names per row.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names:        Vec<CardSize>,
}

/// What the sessions load.
#[derive(Debug, Serialize)]
pub struct LoadReport {
    pub rows: Vec<Row>,
}

impl HumanRender for LoadReport {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        for (i, row) in self.rows.iter().enumerate() {
            if i > 0 {
                writeln!(out)?;
            }
            let word = row.kind.word();
            write!(
                out,
                "{} {} {word}: {} {word}s, {} bytes",
                row.role, row.place, row.cards, row.bytes
            )?;
            if let Some(scoped) = row.scoped_cards.filter(|n| *n > 0) {
                write!(
                    out,
                    ", and {scoped} {word}s, {} bytes against matching files",
                    row.scoped_bytes.unwrap_or(0)
                )?;
            }
            for c in &row.names {
                write!(out, "\n  {:>7}  {}", c.bytes, c.name)?;
            }
        }
        Ok(())
    }
}

/// An item admitted, with what it costs and whether a `paths:` scope gates it.
struct Item {
    name:   String,
    bytes:  usize,
    scoped: bool,
}

/// Every corpus a session loads from.
struct Corpora {
    cards:  Corpus,
    skills: Skills,
    /// The modes whose skills are written, none where `--no-effort` asked for
    /// none.
    modes:  Modes,
}

impl Corpora {
    /// The items of `kind` that `session` loads.
    fn admitted(&self, kind: ItemKind, session: &Session) -> Result<Vec<Item>> {
        let cards = |rules: &[homma_org::rules::Rule]| -> Result<Vec<Item>> {
            rules
                .iter()
                .filter(|r| admits(session, &r.meta))
                .map(|r| {
                    Ok(Item {
                        name:   r.name.clone(),
                        bytes:  self.cards.card_bytes(r)?,
                        scoped: !r.meta.paths.is_empty(),
                    })
                })
                .collect()
        };
        Ok(match kind {
            ItemKind::Card => cards(&self.cards.rules)?,
            ItemKind::Principle => cards(&self.cards.principles)?,
            ItemKind::Skill => {
                self.skills
                    .skills
                    .iter()
                    .filter(|s| admits(session, &s.meta))
                    .map(|s| {
                        Item {
                            name:   s.name.clone(),
                            bytes:  s.meta.description.len(),
                            scoped: false,
                        }
                    })
                    .collect()
            },
            ItemKind::Mode => {
                self.modes
                    .admitted(session)
                    .map(|m| {
                        Item {
                            name:   self.modes.skill_name(m),
                            bytes:  Modes::description(m).len(),
                            scoped: false,
                        }
                    })
                    .collect()
            },
        })
    }

    /// One row a kind for one session: what it loads of each. An item with a
    /// `paths:` scope is admitted but not loaded at the start of a session, so a
    /// card row counts it apart.
    fn rows(&self, session: &Session, names: bool) -> Result<Vec<Row>> {
        ItemKind::ALL
            .into_iter()
            .map(|kind| {
                let (scoped, mut loaded): (Vec<Item>, Vec<Item>) = self
                    .admitted(kind, session)?
                    .into_iter()
                    .partition(|i| i.scoped);
                let bytes = loaded.iter().map(|i| i.bytes).sum();
                let cards = loaded.len();
                loaded.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
                Ok(Row {
                    role: role_word(session.role.as_ref()).to_string(),
                    place: session.place,
                    kind,
                    cards,
                    bytes,
                    scoped_cards: kind.is_card().then_some(scoped.len()),
                    scoped_bytes: kind.is_card().then(|| scoped.iter().map(|i| i.bytes).sum()),
                    names: if names {
                        loaded
                            .into_iter()
                            .map(|i| {
                                CardSize {
                                    name:  i.name,
                                    bytes: i.bytes,
                                }
                            })
                            .collect()
                    } else {
                        Vec::new()
                    },
                })
            })
            .collect()
    }
}

/// The skills authored where `skills render` reads them, none where there is no
/// such directory: a content repository may have rules and no skills.
fn skills_of(cfg: &Config) -> Result<Skills> {
    let dir = skills::authored_dir(cfg);
    if !dir.is_dir() {
        return Ok(Skills::default());
    }
    skills::load(&dir)
}

pub fn run(
    cfg: &Config,
    manifest: &Path,
    args: &SessionArgs,
    principles: &PrinciplesArgs,
    modes: &ModesArgs,
    all: bool,
    format: OutputFormat,
) -> Result<()> {
    let (cards, roles) = load_cards(cfg, manifest, principles)?;
    let skills = skills_of(cfg)?;
    let modes_read = skills::modes(cfg, modes)?;
    let known: Vec<&str> = roles.iter().map(String::as_str).collect();
    skills.check_roles(&known)?;
    modes_read.check_roles(&known)?;
    // A change of effort that would not keep the cache leaves no mode skill, so
    // a session loads none.
    let modes = if modes.no_effort { Modes::default() } else { modes_read };
    let corpora = Corpora {
        cards,
        skills,
        modes,
    };
    let rows = if all {
        let mut sessions = vec![None];
        for r in &roles {
            sessions.push(Some(RoleName::new(r).context("a role row's id")?));
        }
        let mut rows = Vec::new();
        for role in sessions {
            for place in Place::ALL {
                rows.extend(corpora.rows(
                    &Session {
                        role: role.clone(),
                        place,
                    },
                    false,
                )?);
            }
        }
        rows
    } else {
        let session = current_session(cfg, manifest, args)?;
        known_role(&session, &roles)?;
        corpora.rows(&session, true)?
    };
    emit(
        &LoadReport {
            rows,
        },
        format,
    )?;
    Ok(())
}
