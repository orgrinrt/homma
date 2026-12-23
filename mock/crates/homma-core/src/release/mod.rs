//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The release: a gate that measures a commit, the record and the commit
//! status a run leaves, and the merge, tag, changelog, GitHub release and
//! registry publish that carry `dev` onto `main`. `DEEPDIVE_release.md` in
//! this crate's design is the whole of it; each module here is one section.

mod as_found;
pub mod auth;
pub mod badges;
pub mod built;
pub mod built_attach;
pub mod built_build;
pub mod built_rows;
mod bump;
pub mod changelog;
pub mod check;
pub mod day;
pub mod estate;
pub mod gate;
pub mod git;
pub mod held;
pub mod history;
pub mod hygiene;
pub mod kind;
pub mod landing;
mod leads;
pub mod lines;
pub mod locks;
pub mod numbers;
pub mod packages;
pub mod plan;
mod plan_display;
mod plan_error;
pub mod pre_release;
pub mod publish;
pub mod registry;
pub mod resume;
pub mod riders;
pub mod run;
mod run_error;
pub mod sequence;
pub mod sh;
pub mod status;
pub mod tagline;
pub mod texts;
pub mod toml_doc;
pub mod tree;
pub mod version;
pub mod version_lines;
pub mod workspace;
pub mod writes;
