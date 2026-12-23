//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! How many each list of the command line holds. A line over one is refused naming it.

/// The words of a question.
pub const QUESTION_WORDS: usize = 64;

/// Names given one after another.
pub const NAMES: usize = 32;

/// The values of a flag that repeats.
pub const REPEATED: usize = 16;

/// What git hands a hook after its own arguments.
pub const HOOK_ARGS: usize = 32;

/// The paths a verb is given.
pub const PATHS: usize = 512;

/// The hunks a change is asked for by.
pub const HUNKS: usize = 512;
