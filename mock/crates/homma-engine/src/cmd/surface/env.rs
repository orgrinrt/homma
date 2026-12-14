//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The environment the surface check reads its variables from: the process's own, with changes
//! made in memory over it, so a check can be run over an environment that differs from the real
//! one in a variable and nothing outside the check's own memory changes.

use std::collections::BTreeMap;
use std::ffi::OsString;

/// The variables a check reads: the process's, with the changes laid over them.
#[derive(Default)]
pub(crate) struct Env {
    /// A variable set to a text, or taken out where `None`, over the process's own.
    over: BTreeMap<String, Option<String>>,
}

impl Env {
    /// The process's own environment, changed in nothing.
    pub(crate) fn process() -> Self {
        Self::default()
    }

    /// This environment with `name` set to `value`, or taken out where it is `None`.
    pub(crate) fn with(mut self, name: &str, value: Option<&str>) -> Self {
        self.over
            .insert(name.to_string(), value.map(str::to_string));
        self
    }

    /// The value of `name`: the change laid over it, else the process's own.
    pub(crate) fn var_os(&self, name: &str) -> Option<OsString> {
        match self.over.get(name) {
            Some(laid) => laid.as_ref().map(OsString::from),
            None => std::env::var_os(name),
        }
    }

    /// The value of `name` where it is set to text.
    pub(crate) fn var(&self, name: &str) -> Option<String> {
        self.var_os(name).and_then(|v| v.into_string().ok())
    }
}
