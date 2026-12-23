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

/// The frame as one search prints through it.
#[derive(Debug, Clone)]
pub struct Frame<'r> {
    /// The workspace root, or the directory that stands for it, whose repository keeps a rest.
    root:   &'r Path,
    more:   MoreConfig,
    format: OutputFormat,
}

impl<'r> Frame<'r> {
    /// The frame at `root`, by the `[more]` table of `cfg` where there is a manifest.
    ///
    /// # Errors
    /// The table does not read.
    pub fn of(root: &'r Path, cfg: Option<&Config>, format: OutputFormat) -> Result<Self> {
        Ok(Self {
            root,
            more: more::settings(cfg)?,
            format,
        })
    }

    /// Print `answer`, after what a model `made` of it where one did: the document whole, or what a
    /// person reads of it, cut at the cap.
    ///
    /// # Errors
    /// A stream cannot be written.
    pub fn say<T: Serialize + HumanRender>(
        &self,
        answer: &T,
        made: Option<&str>,
    ) -> Result<Outcome> {
        let (cut, answer) = match self.format {
            OutputFormat::Json => (Cut::Never, Answer::of(document(answer)?)),
            OutputFormat::Human => (Cut::AtTheCap, read(answer, made)?),
        };
        more::said(self.root, &self.more, cut, &answer)
    }
}

/// `answer` as a person reads it, after what a model `made` of it.
pub(super) fn read<T: HumanRender>(answer: &T, made: Option<&str>) -> Result<Answer> {
    let own = to_a_person(answer)?;
    Ok(match made {
        Some(made) => Answer::made(made.to_string()).and(own),
        None => Answer::of(own),
    })
}
