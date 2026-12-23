//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The populations a status covers, and the ones a call asked it for.

/// One population, named on the line by its key in the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Population {
    /// The forges the manifest declares.
    Forges,
    /// The repositories, with their branches.
    Repos,
    /// What the manifest's injected tools said.
    Injected,
    /// The agent surfaces of each repository.
    Agent,
    /// The shared tool configs of each repository.
    Configs,
    /// The working tree of each repository.
    Worktrees,
    /// The build directories other than the workspace's own.
    StrayTargets,
}

/// The populations a call named, every one of them where it named none.
#[derive(Debug, Clone, Default)]
pub struct Selection {
    named: Vec<Population>,
}

impl Selection {
    /// The selection of `named`.
    #[must_use]
    pub const fn of(named: Vec<Population>) -> Self {
        Self {
            named,
        }
    }

    /// Whether `population` was named, which it is not where none was.
    #[must_use]
    pub fn names(&self, population: Population) -> bool {
        self.named.contains(&population)
    }

    /// What `read` gives, where `population` is to be read.
    pub fn read<T>(&self, population: Population, read: impl FnOnce() -> T) -> Option<T> {
        (self.named.is_empty() || self.names(population)).then(read)
    }
}
