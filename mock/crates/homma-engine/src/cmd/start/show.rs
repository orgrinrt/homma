//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start show`: the start record as it lies, and after it the file of each step's output,
//! one comment line a step, so what is printed still reads as the record, and last, as a comment
//! line, whether the calls pass, from `held`'s one function and no verdict of its own.

use std::path::Path;

use anyhow::{Context, Result};
use homma_core::Config;

use super::held;
use super::record::{self, Record};
use crate::cmd::Outcome;

/// The record printed whole, then the file of each step it names, or one line and exit 1 where no
/// start ran.
///
/// # Errors
/// The record cannot be read.
pub fn show(cfg: &Config, dir: Option<&Path>) -> Result<Outcome> {
    let Some(path) = record::path(cfg, dir)? else {
        println!("this tree is not the clone's, so no start is kept for it");
        return Ok(Outcome::Exit(1));
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let rec = match Record::parse(&text) {
                Ok(rec) => rec,
                Err(why) => {
                    println!("the start record does not read ({why}), so run `homma start` again");
                    return Ok(Outcome::Exit(1));
                },
            };
            print!("{text}");
            for step in &rec.steps {
                println!(
                    "# the file of the step `{}`: {}",
                    step.id,
                    record::step_file(&path, &step.id).display()
                );
            }
            // What is found under each root that no removal and no keep names, by name, or that
            // nothing is listed.
            for root in rec.found.iter().flat_map(|f| f.roots.iter()) {
                match &root.unread {
                    Some(why) => {
                        println!("# under the root `{}` nothing was read: {why}", root.root)
                    },
                    None => {
                        println!(
                            "# found under the root `{}` and named by no removal and no keep: {}",
                            root.root,
                            if root.entries.is_empty() {
                                "nothing".to_string()
                            } else {
                                root.entries.join(", ")
                            }
                        );
                    },
                }
            }
            if let Some(line) = &rec.unlisted {
                println!("# {line}");
            }
            // The rehearsal's file of the latest run, where one was made, after the files of the steps.
            if let Some(git_dir) = path.parent().and_then(Path::parent) {
                if let Ok(lines) = std::fs::read_to_string(record::rehearsal_in(git_dir)) {
                    println!("# the rehearsal of the latest run:");
                    for line in lines.lines() {
                        println!("# {line}");
                    }
                }
            }
            // Whether the calls pass, as `held`'s one function answers it, last.
            if let Some(tree) = record::judged(cfg, dir)? {
                match held::answer(cfg, &tree)? {
                    Some(said) => println!("# {}", said.line),
                    None => println!("# the calls pass"),
                }
            }
            Ok(Outcome::Ok)
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            println!("no start ran, so there is no record to show");
            Ok(Outcome::Exit(1))
        },
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}
