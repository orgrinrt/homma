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

    /// Whether the call named no population, so that everything is read.
    #[must_use]
    pub const fn is_whole(&self) -> bool {
        self.named.is_empty()
    }

    /// Whether `population` was named, which it is not where none was.
    #[must_use]
    pub fn names(&self, population: Population) -> bool {
        self.named.contains(&population)
    }

    /// What `read` gives, where `population` is to be read.
    pub fn read<T>(&self, population: Population, read: impl FnOnce() -> T) -> Option<T> {
        (self.is_whole() || self.names(population)).then(read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: a population read and then left out, which costs what it was left out
    // to save.
    #[test]
    fn a_population_left_out_is_not_read_and_one_named_or_with_none_named_is() {
        let only = Selection::of(vec![Population::Repos]);
        let unread: Option<()> = only.read(Population::Agent, || panic!("read all the same"));
        assert!(unread.is_none());
        assert_eq!(only.read(Population::Repos, || 1), Some(1));
        assert_eq!(Selection::default().read(Population::Agent, || 2), Some(2));
        // With none named each is read, and none is one the call named.
        assert!(!Selection::default().names(Population::Agent));
    }
}
