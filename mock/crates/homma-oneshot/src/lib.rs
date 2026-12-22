//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One question to a model's API, on a key of its own.
//!
//! [`ask`] makes the one request and [`read`] says what its answer means, as a [`Reply`]: the
//! answer, that the question cannot be served, or a fault. The program `homma-oneshot` is the two
//! behind the arguments the summarising pass gives.

mod ask;
mod reply;

pub use ask::{ADDRESS, Key, Question, ask};
pub use reply::{Reply, read};
