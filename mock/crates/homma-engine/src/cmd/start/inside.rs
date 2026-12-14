//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start, a prompt or a wait made from inside the steps of the tree it judges: a program of the
//! steps that ran one would wait on itself, or bind under itself and run again for ever. Every
//! program of the steps is given `HOMMA_START_TREE`, the git directory of the tree whose start runs
//! it, and those three verbs, run where it names the tree they judge, refuse with exit 1 and one
//! line. In another tree they run as they do anywhere; `held`, `show`, `plan` and `field` only read,
//! and answer inside the steps as outside.

use super::hand::same;
use super::record::Judged;
use crate::cmd::Outcome;

/// The variable every program of the steps is given, naming the git directory of the tree whose
/// start runs it.
pub(crate) const TREE_VAR: &str = "HOMMA_START_TREE";

/// The variable the child of a removal and the child of the listing of what is found are given,
/// naming the run count of the record the process of the steps started them under: each writes its
/// part of the record only where the count is still that.
pub(crate) const RUN_VAR: &str = "HOMMA_START_RUN";

/// The line the three verbs refuse with inside the steps of their own tree.
const REFUSED: &str = "a step may not start, prompt or wait on a start of its own tree";

/// The refusal of a start, a prompt or a wait judging `tree` from inside the steps of that same
/// tree, its line printed; none where the variable is unset, empty or names another tree.
pub(crate) fn refused(tree: &Judged) -> Option<Outcome> {
    let named = std::env::var_os(TREE_VAR).filter(|v| !v.is_empty())?;
    if !same(std::path::Path::new(&named), tree.git_dir()) {
        return None;
    }
    println!("{REFUSED}");
    Some(Outcome::Exit(1))
}
