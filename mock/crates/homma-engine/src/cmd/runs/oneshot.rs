//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `oneshot`, the one command that takes nothing of the root's flags.

use std::path::Path;

use anyhow::Result;
use kolli::{Bound, Runs, set};

use super::given;
use crate::cli::Homma;
use crate::cli::oneshot::{Model, Oneshot, SystemPrompt};
use crate::cmd::{Engine, Outcome};

/// No logging is started here, whatever the line or the environment says: the client library writes the
/// header of the key to a logger at its debug level.
impl Runs<Oneshot, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, Oneshot, set![Homma]>) -> Result<Outcome> {
        let model = given(args.flag::<Model, _>(), "--model")?;
        let prompt = given(args.flag::<SystemPrompt, _>(), "--system-prompt-file")?;
        Ok(Outcome::Exit(
            homma_oneshot::answer(model, Path::new(prompt)).say(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    thread_local! {
        static STARTED: Cell<bool> = const { Cell::new(false) };
    }

    /// Whether logging was started for `line`, read and run as `main` does.
    fn logs(line: &[&str]) -> bool {
        STARTED.set(false);
        let kolli::Outcome::Ok(_) = kolli::read(line, &mut Engine::new(|_| STARTED.set(true)))
        else {
            panic!("{line:?} was not read");
        };
        STARTED.get()
    }

    // Mutation: a body that takes the root's flags starts logging, and at its debug level the key's
    // header is a line of it.
    #[test]
    fn oneshot_starts_no_logging_however_much_the_line_asks_for() {
        let oneshot = ["-vvv", "oneshot", "--model", "m", "--system-prompt-file", "/no/such/file"];
        assert!(!logs(&oneshot));
        // the control: a command beside it, over a manifest that is not there
        assert!(logs(&["-vvv", "--config", "/no/such/file", "status"]));
    }
}
