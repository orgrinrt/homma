//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma rules ...`: the workspace's own rule corpus.
//!
//! `about` answers what governs a subject, for a caller who does not know the
//! filename and would not think to look for it. `render` writes the cards a
//! session loads, and `load` counts them, for the role the binding record
//! names.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use homma_api::session::{Place, RoleName, Session};
use homma_core::Config;
use homma_org::rules::{Corpus, Principles};
use serde::Serialize;

use crate::cli::{OutputFormat, PrinciplesArgs, SessionArgs};
use crate::cmd::{seat, skills};
use crate::output::{HumanRender, emit};

/// Where the corpus is authored, relative to the workspace root.
const AUTHORED: &str = ".shared/rules";
/// Where the generated cards go, relative to the workspace root.
const GENERATED: &str = ".claude/rules";

fn authored_dir(cfg: &Config) -> PathBuf {
    cfg.workspace.path.join(AUTHORED)
}

fn load(dir: &Path) -> Result<Corpus> {
    Corpus::load(dir).with_context(|| format!("reading the rule corpus at {}", dir.display()))
}

/// The rules authored under the workspace, without the principles.
pub(crate) fn authored(cfg: &Config) -> Result<Corpus> {
    load(&authored_dir(cfg))
}

/// The rules and, where their directory is named, the principles: every card a
/// session loads, each rule's roles checked against the role rows there are.
/// Gives the corpus and the ids of the role rows.
fn load_cards(cfg: &Config, manifest: &Path, p: &PrinciplesArgs) -> Result<(Corpus, Vec<String>)> {
    let mut corpus = load(&authored_dir(cfg))?;
    if let (Some(dir), Some(card_prefix), Some(title_prefix)) =
        (&p.principles, &p.principle_prefix, &p.principle_title)
    {
        let dir = cfg.workspace.path.join(dir);
        corpus
            .load_principles(&dir, &Principles {
                card_prefix,
                title_prefix,
            })
            .with_context(|| format!("reading the principles at {}", dir.display()))?;
    }
    let src = seat::source(cfg, manifest)?;
    let roles: Vec<String> = match homma_org::seats::load(&src.content) {
        Ok(rows) => rows.roles().keys().cloned().collect(),
        Err(refused) => {
            let lines: Vec<String> = refused.iter().map(ToString::to_string).collect();
            bail!("the role rows could not be read:\n{}", lines.join("\n"));
        },
    };
    let known: Vec<&str> = roles.iter().map(String::as_str).collect();
    corpus.check_roles(&known)?;
    Ok((corpus, roles))
}

/// The session of this command: `--role`, else the role the binding record
/// names, else none; `--place`, else the cloud variable.
///
/// A role read from the record is answered from it, and the one line is said
/// on the error stream, beside the report, where the rows now compose the bound
/// seat otherwise.
fn current_session(cfg: &Config, manifest: &Path, args: &SessionArgs) -> Result<Session> {
    let role = match &args.role {
        Some(r) => Some(r.clone()),
        None => {
            match seat::bound_record(&cfg.workspace.path)? {
                Some(r) => {
                    if seat::otherwise(cfg, manifest, &r)? {
                        eprintln!("{}", seat::OTHERWISE);
                    }
                    if crate::cmd::surface::home_moved(cfg)? {
                        eprintln!(
                            "{}",
                            homma_org::surface_keys::Said::HOME_IS_ANOTHER_SEAT_S.as_str()
                        );
                    }
                    Some(r.role)
                },
                None => None,
            }
        },
    };
    let cloud = std::env::var(&cfg.session.cloud_var).ok();
    Ok(Session {
        role,
        place: args
            .place
            .unwrap_or_else(|| Place::from_cloud_var(cloud.as_deref())),
    })
}

/// How a session reads in a report: its role, or `any` for one with none.
fn role_word(role: Option<&RoleName>) -> &str {
    role.map_or("any", RoleName::as_str)
}

/// Refuse a session bound to a role no row answers, naming the roles there are.
fn known_role(session: &Session, roles: &[String]) -> Result<()> {
    let Some(r) = &session.role else {
        return Ok(());
    };
    if !roles.iter().any(|k| k == r.as_str()) {
        bail!(
            "no role row is `{r}`; the roles there are: {}",
            roles
                .iter()
                .map(|k| format!("`{k}`"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    Ok(())
}

pub mod render {
    use super::*;

    /// What the generation pass wrote.
    #[derive(Debug, Serialize)]
    pub struct RenderReport {
        pub authored:  String,
        pub generated: String,
        /// The role the cards were chosen for, `any` for a session with none.
        pub role:      String,
        pub place:     Place,
        pub cards:     Vec<String>,
        /// Rules whose cards this session does not load. Discovery still
        /// answers for them.
        pub withheld:  Vec<String>,
        /// Cards in the generated tree that no authored rule claims.
        pub unclaimed: Vec<String>,
    }

    impl HumanRender for RenderReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            write!(
                out,
                "{} cards from {} into {} for {} {}",
                self.cards.len(),
                self.authored,
                self.generated,
                self.role,
                self.place
            )?;
            if !self.withheld.is_empty() {
                write!(
                    out,
                    "\n\n{} rules not for this session, no card written: {}",
                    self.withheld.len(),
                    self.withheld.join(", ")
                )?;
            }
            if !self.unclaimed.is_empty() {
                // Named rather than removed: the generated tree is the
                // always-loaded set, and this pass cannot tell a card not moved
                // to the authored side yet from something else entirely.
                write!(
                    out,
                    "\n\nin the generated tree and authored nowhere, left alone: {}",
                    self.unclaimed.join(", ")
                )?;
            }
            Ok(())
        }
    }

    pub fn run(
        cfg: &Config,
        manifest: &Path,
        args: &SessionArgs,
        principles: &PrinciplesArgs,
        format: OutputFormat,
    ) -> Result<()> {
        let (corpus, roles) = load_cards(cfg, manifest, principles)?;
        let session = current_session(cfg, manifest, args)?;
        known_role(&session, &roles)?;
        let src = authored_dir(cfg);
        let dst = cfg.workspace.path.join(GENERATED);
        let written = corpus
            .render_cards(&dst, &session)
            .with_context(|| format!("generating cards into {}", dst.display()))?;
        let unclaimed = corpus.unclaimed(&dst)?;
        emit(
            &RenderReport {
                authored: src.display().to_string(),
                generated: dst.display().to_string(),
                role: role_word(session.role.as_ref()).to_string(),
                place: session.place,
                cards: written
                    .iter()
                    .filter_map(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()))
                    .collect(),
                withheld: corpus.withheld(&session).map(|r| r.name.clone()).collect(),
                unclaimed,
            },
            format,
        )?;
        Ok(())
    }
}

pub mod load {
    use homma_org::rules::admits;

    use super::*;

    /// One card and what it costs a session that loads it.
    #[derive(Debug, Serialize)]
    pub struct CardSize {
        pub name:  String,
        pub bytes: usize,
    }

    /// What one kind of session loads.
    #[derive(Debug, Serialize)]
    pub struct Row {
        /// The role, `any` for a session with none, which takes every role.
        pub role:         String,
        pub place:        Place,
        /// The cards loaded at the start of a session: those with no `paths:`
        /// scope.
        pub cards:        usize,
        pub bytes:        usize,
        /// The admitted cards loaded only against matching files.
        pub scoped_cards: usize,
        pub scoped_bytes: usize,
        /// The loaded cards, largest first. Left out of the table over every
        /// kind of session, where it would be a page of names per row.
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
                write!(
                    out,
                    "{} {}: {} cards, {} bytes",
                    row.role, row.place, row.cards, row.bytes
                )?;
                if row.scoped_cards > 0 {
                    write!(
                        out,
                        ", and {} cards, {} bytes against matching files",
                        row.scoped_cards, row.scoped_bytes
                    )?;
                }
                for c in &row.names {
                    write!(out, "\n  {:>7}  {}", c.bytes, c.name)?;
                }
            }
            Ok(())
        }
    }

    /// The cards one session loads, counted from the card text itself. A card
    /// with a `paths:` scope is admitted but not loaded at the start of a
    /// session, so it is counted apart.
    fn row(corpus: &Corpus, session: &Session, names: bool) -> Result<Row> {
        let mut loaded = Vec::new();
        let mut scoped_cards = 0;
        let mut scoped_bytes = 0;
        for r in corpus
            .rules
            .iter()
            .chain(&corpus.principles)
            .filter(|r| admits(session, &r.meta))
        {
            let bytes = corpus.card_bytes(r)?;
            if r.meta.paths.is_empty() {
                loaded.push(CardSize {
                    name: r.name.clone(),
                    bytes,
                });
            } else {
                scoped_cards += 1;
                scoped_bytes += bytes;
            }
        }
        let bytes = loaded.iter().map(|c| c.bytes).sum();
        let cards = loaded.len();
        loaded.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
        Ok(Row {
            role: role_word(session.role.as_ref()).to_string(),
            place: session.place,
            cards,
            bytes,
            scoped_cards,
            scoped_bytes,
            names: if names { loaded } else { Vec::new() },
        })
    }

    pub fn run(
        cfg: &Config,
        manifest: &Path,
        args: &SessionArgs,
        principles: &PrinciplesArgs,
        all: bool,
        format: OutputFormat,
    ) -> Result<()> {
        let (corpus, roles) = load_cards(cfg, manifest, principles)?;
        let rows = if all {
            let mut sessions = vec![None];
            for r in &roles {
                sessions.push(Some(RoleName::new(r).context("a role row's id")?));
            }
            let mut rows = Vec::new();
            for role in sessions {
                for place in Place::ALL {
                    rows.push(row(
                        &corpus,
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
            vec![row(&corpus, &session, true)?]
        };
        emit(
            &LoadReport {
                rows,
            },
            format,
        )?;
        Ok(())
    }
}

pub mod about {
    use super::*;

    /// The rules that answer a subject.
    #[derive(Debug, Serialize)]
    pub struct AboutReport {
        pub query: String,
        pub hits:  Vec<Hit>,
    }

    /// One rule that answers, and how much of the query it answered.
    #[derive(Debug, Serialize)]
    pub struct Hit {
        pub name:    String,
        pub fires:   String,
        pub topics:  Vec<String>,
        pub matched: usize,
        /// The skills citing this rule, so a session already in the domain is
        /// told what to read next rather than having to know it exists.
        /// Derived, never declared: a `skills` field on a rule is a second copy
        /// of what the skill already says and would go stale on its own.
        pub skills:  Vec<String>,
    }

    impl HumanRender for AboutReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            if self.hits.is_empty() {
                // Named as a fact about the corpus rather than about the
                // question. A rule may govern this and simply not say so in its
                // topics, and reporting "nothing governs it" would be a claim
                // the search cannot support.
                return write!(
                    out,
                    "no rule declares a topic matching `{}`.\nthat is a fact about the topics, \
                     not about whether anything governs this: try another wording, or \
                     `rules find` over the bodies.",
                    self.query
                );
            }
            writeln!(out, "rules about `{}`:", self.query)?;
            for h in &self.hits {
                writeln!(out)?;
                writeln!(out, "  {}", h.name)?;
                writeln!(out, "    fires {}", h.fires)?;
                writeln!(out, "    topics: {}", h.topics.join(", "))?;
                if h.skills.is_empty() {
                    write!(out, "    no skill bears on it")?;
                } else {
                    write!(out, "    skills: {}", h.skills.join(", "))?;
                }
            }
            Ok(())
        }
    }

    pub fn run(cfg: &Config, query: &str, format: OutputFormat) -> Result<()> {
        let corpus = load(&authored_dir(cfg))?;
        // The skill corpus is optional here rather than required. A workspace
        // may have rules and no skills, and refusing to answer what governs a
        // subject because nothing elaborates it would be the wrong refusal.
        let skills = skills::load(&skills::authored_dir(cfg)).ok();
        let hits = corpus
            .about(query)
            .into_iter()
            .map(|(r, matched)| {
                Ok(Hit {
                    name: r.name.clone(),
                    fires: r.meta.fires.clone(),
                    topics: r.meta.topics.clone(),
                    matched,
                    skills: match &skills {
                        Some(s) => s.bearing_on(&r.name)?,
                        None => Vec::new(),
                    },
                })
            })
            .collect::<Result<Vec<_>>>()?;
        emit(
            &AboutReport {
                query: query.to_string(),
                hits,
            },
            format,
        )?;
        Ok(())
    }
}
