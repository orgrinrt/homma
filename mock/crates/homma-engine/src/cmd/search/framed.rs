//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a search answers, whichever of its three it is, handed to the frame every verb's answer goes
//! through: the hits of the indexes, the places of a citation, or the lines of files.

use std::path::Path;

use anyhow::Result;
use homma_api::MoreConfig;
use homma_core::Config;
use serde::Serialize;

use crate::cli::OutputFormat;
use crate::cmd::Outcome;
use crate::cmd::more::{self, Answer, Cut};
use crate::output::{HumanRender, document, to_a_person};

/// An answer of a search, which the frame prints.
pub trait Answered: Serialize + HumanRender {
    /// What a model made of it, where one did, which a person reads before what is homma's own.
    fn made(&self) -> Option<&str> {
        None
    }
}

/// The frame as one search prints through it.
#[derive(Debug, Clone)]
pub struct Frame<'r> {
    /// The workspace root, or the directory that stands for it, whose repository keeps a rest.
    root:   &'r Path,
    more:   MoreConfig,
    format: OutputFormat,
}

impl<'r> Frame<'r> {
    /// The frame at `root`, by the `[more]` table of `cfg` where there is a manifest. A document of
    /// JSON is never cut, so no table is read for one.
    ///
    /// # Errors
    /// The table does not read.
    pub fn of(root: &'r Path, cfg: Option<&Config>, format: OutputFormat) -> Result<Self> {
        Ok(Self {
            root,
            more: match format {
                OutputFormat::Json => MoreConfig::default(),
                OutputFormat::Human => more::settings(cfg)?,
            },
            format,
        })
    }

    /// Print `answer`: the document whole, or what a person reads of it, cut at the cap.
    ///
    /// # Errors
    /// A stream cannot be written.
    pub fn say(&self, answer: &impl Answered) -> Result<Outcome> {
        let (cut, answer) = match self.format {
            OutputFormat::Json => (Cut::Never, Answer::of(document(answer)?)),
            OutputFormat::Human => (Cut::AtTheCap, read(answer)?),
        };
        more::said(self.root, &self.more, cut, &answer)
    }
}

/// `answer` as a person reads it.
pub(super) fn read(answer: &impl Answered) -> Result<Answer> {
    let own = to_a_person(answer)?;
    Ok(match answer.made() {
        Some(made) => Answer::made(made.to_string()).and(own),
        None => Answer::of(own),
    })
}
