//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The agent files a session is given.
//!
//! A class with an agent facet has a file where the session may dispatch the class, or where its
//! main thread runs the class's facet, and only then. [`Facets`] holds the two: the classes the
//! session may dispatch and the template its main thread runs. A session with no binding holds
//! neither, and is given no file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{AgentsError, GENERATED_SUFFIX, Personas};
use crate::seats::Rows;

/// What decides which agent files a session is given.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facets {
    /// The ids of the classes it may dispatch.
    dispatched: BTreeSet<String>,
    /// The template of the facet its main thread runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    main:       Option<String>,
}

impl Facets {
    /// The classes `dispatched` and the template `main` of the main thread's facet.
    #[must_use]
    pub fn of(dispatched: impl IntoIterator<Item = String>, main: Option<String>) -> Self {
        Self {
            dispatched: dispatched.into_iter().collect(),
            main,
        }
    }

    /// Every class of `rows` dispatched: the set the generation of every class gives.
    #[must_use]
    pub fn every(rows: &Rows) -> Self {
        Self::of(rows.classes().keys().cloned(), None)
    }

    /// The templates of the files given: those of the classes dispatched, and the main thread's
    /// where a class of `rows` names it.
    #[must_use]
    pub fn templates<'a>(&'a self, rows: &'a Rows) -> BTreeSet<&'a str> {
        let mut given: BTreeSet<&str> = self
            .dispatched
            .iter()
            .filter_map(|class| rows.classes().get(class.as_str()))
            .filter_map(|class| class.agent.as_deref())
            .collect();
        if let Some(main) = self.main.as_deref() {
            if rows
                .classes()
                .values()
                .any(|class| class.agent.as_deref() == Some(main))
            {
                given.insert(main);
            }
        }
        given
    }
}

impl Personas {
    /// What the generation gives a session of `facets`, nothing written: the name and the bytes of
    /// each agent file, in the order of their names, and the templates no class names.
    ///
    /// Two classes naming one template are refused, and so is a class naming a template that is
    /// not authored, whether or not the session is given the class.
    ///
    /// # Errors
    /// Two classes name one template, a class names one that is not authored, or a template does
    /// not render.
    pub fn files_of(
        &self,
        rows: &Rows,
        facets: &Facets,
    ) -> Result<(Vec<(String, String)>, Vec<String>), AgentsError> {
        let given = facets.templates(rows);
        let mut named: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for class in rows.classes().values() {
            if let Some(t) = &class.agent {
                named.entry(t).or_default().push(class.id.clone());
            }
        }
        let mut rendered = Vec::new();
        for (template, classes) in &named {
            if classes.len() > 1 {
                return Err(AgentsError::Shared {
                    template: (*template).to_string(),
                    classes:  classes.clone(),
                });
            }
            let Some(p) = self.personas.iter().find(|p| p.name == *template) else {
                return Err(AgentsError::NoTemplate {
                    class:    classes[0].clone(),
                    template: (*template).to_string(),
                });
            };
            if given.contains(template) {
                rendered.push((p.name.clone(), p.rendered()?));
            }
        }
        let unnamed = self
            .personas
            .iter()
            .filter(|p| !named.contains_key(p.name.as_str()))
            .map(|p| p.name.clone())
            .collect();
        Ok((rendered, unnamed))
    }

    /// The generated personas in `dst` that a session of `facets` is not given, or whose template
    /// is gone: what the generation would not write now. Reported, never removed here.
    ///
    /// # Errors
    /// `dst` cannot be read.
    pub fn unclaimed_of(
        &self,
        rows: &Rows,
        dst: &Path,
        facets: &Facets,
    ) -> Result<Vec<String>, AgentsError> {
        if !dst.is_dir() {
            return Ok(Vec::new());
        }
        let unreadable = |cause| {
            AgentsError::Unreadable {
                path: dst.to_path_buf(),
                cause,
            }
        };
        let given = facets.templates(rows);
        let mut stray = Vec::new();
        for entry in fs::read_dir(dst).map_err(unreadable)? {
            let path = entry.map_err(unreadable)?.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path
                .file_name()
                .and_then(|f| f.to_str())
                .and_then(|f| f.strip_suffix(GENERATED_SUFFIX))
            else {
                continue;
            };
            if !given.contains(name) || !self.personas.iter().any(|p| p.name == name) {
                stray.push(name.to_string());
            }
        }
        stray.sort();
        Ok(stray)
    }
}
