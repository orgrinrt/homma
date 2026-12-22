//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One question to a model's API, on a key of its own.
//!
//! [`ask`] makes the one request and [`read`] says what its answer means, as a [`Reply`]: the
//! answer, that the question cannot be served, or a fault. [`answer`] is the two behind what the
//! summarising pass gives a first command, and is the whole of the engine's `homma oneshot`.

mod answer;
mod ask;
mod reply;

pub use answer::answer;
pub use ask::{ADDRESS, Key, Question, ask};
pub use reply::{Reply, read};
