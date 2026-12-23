//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! `homma release auth`: the publish credentials, wired to the terminal,
//! the store this machine holds them in, and the live registries. The
//! logic is `homma_core::release::auth`.

use std::io::{BufRead, Write};
use std::path::PathBuf;

use anyhow::{Result, anyhow};
use homma_core::Config;
use homma_core::release::auth::flow::{self, Ports, Prompt};
use homma_core::release::auth::store::default_store;
use homma_core::release::auth::{ENTRIES, Live, Store, entry};
use homma_core::release::day::Day;

use super::{Report, finish};
use crate::cmd::{Globals, Outcome};

/// A verb of `release auth` with what its line gave.
pub(crate) enum AuthOp {
    Status,
    Fix {
        name:       String,
        no_browser: bool,
    },
    Forget {
        name: String,
    },
    Expiry {
        name: String,
        date: String,
    },
    Token {
        name: String,
    },
    Npmrc,
    Env,
    Diagnose {
        name: String,
    },
}

/// The terminal: prompts on stderr, so a verb's own stdout stays the
/// answer, and a secret read with echo off where the terminal allows it.
struct Terminal;

impl Terminal {
    fn read_line(&self, ask: &str) -> String {
        eprint!("{ask}");
        let _ = std::io::stderr().flush();
        let mut s = String::new();
        let _ = std::io::stdin().lock().read_line(&mut s);
        s.trim_end_matches(['\r', '\n']).to_string()
    }

    fn stty(arg: &str) -> bool {
        std::process::Command::new("stty")
            .arg(arg)
            .stdin(std::process::Stdio::inherit())
            .status()
            .is_ok_and(|s| s.success())
    }
}

impl Prompt for Terminal {
    fn say(&self, text: &str) {
        eprintln!("{text}");
    }

    fn secret(&self, ask: &str) -> String {
        let hidden = Self::stty("-echo");
        let s = self.read_line(ask);
        if hidden {
            Self::stty("echo");
            eprintln!();
        }
        s
    }

    fn line(&self, ask: &str) -> String {
        self.read_line(ask)
    }

    fn open(&self, url: &str) -> bool {
        let program = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        std::process::Command::new(program)
            .arg(url)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    fn hand_over(&self, argv: &[&str], vars: &[(&str, &str)]) -> Result<(), String> {
        let (program, args) = argv.split_first().ok_or("no command")?;
        std::process::Command::new(program)
            .args(args)
            .envs(vars.iter().copied())
            .status()
            .map(|_| ())
            .map_err(|e| format!("{program} did not start: {e}"))
    }
}

/// The store, given each registry's `token_env` for a machine with no
/// keychain.
fn store(cfg: &Config) -> Box<dyn Store> {
    let vars = ENTRIES
        .iter()
        .filter_map(|e| {
            cfg.registry(e.key)
                .and_then(|r| r.token_env.clone())
                .map(|v| (e.key.to_string(), v))
        })
        .collect();
    default_store(vars, cfg.auth.service_prefix())
}

/// Where the npmrc goes: `[auth] npmrc`, against the workspace root where
/// relative, else under the cache directory, never inside a repository.
pub(crate) fn npmrc_path(cfg: &Config) -> Result<PathBuf> {
    if let Some(p) = &cfg.auth.npmrc {
        return Ok(if p.is_relative() { cfg.workspace.path.join(p) } else { p.clone() });
    }
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .ok_or_else(|| {
            anyhow!("no cache directory: set `[auth] npmrc`, or XDG_CACHE_HOME or HOME")
        })?;
    Ok(cache.join("homma").join("npmrc"))
}

/// Print one bare answer for a pipe: a token or a path, never wrapped.
fn bare(text: &str) -> Result<Outcome> {
    println!("{text}");
    Ok(Outcome::Ok)
}

fn refused(why: String) -> Result<Outcome> {
    eprintln!("{why}");
    Ok(Outcome::ReportedFailure)
}

/// Run `op`, or the group's own walk where the line names no verb, with its own `--no-browser`.
pub(crate) fn run(
    globals: &Globals,
    cfg: &Config,
    op: Option<&AuthOp>,
    no_browser: bool,
) -> Result<Outcome> {
    let store = store(cfg);
    let store = store.as_ref();
    let today = Day::today();
    let ports = Ports {
        store,
        probe: &Live,
        prompt: &Terminal,
    };
    match op {
        None => {
            let ok = flow::all(ENTRIES, &ports, today, !no_browser);
            Ok(if ok { Outcome::Ok } else { Outcome::ReportedFailure })
        },
        Some(AuthOp::Status) => {
            let (lines, ok) = flow::status(ENTRIES, store, &Live, today);
            finish(globals, Report {
                ok,
                lines,
            })
        },
        Some(AuthOp::Fix {
            name,
            no_browser,
        }) => {
            let Some(e) = entry(name) else {
                return refused(format!("no registry called {name}"));
            };
            let st = flow::fix(e, &ports, today, !no_browser);
            Ok(if st.state.needs_work() { Outcome::ReportedFailure } else { Outcome::Ok })
        },
        Some(AuthOp::Forget {
            name,
        }) => {
            match store.forget(name) {
                Ok(gone) => {
                    finish(globals, Report {
                        ok:    true,
                        lines: vec![format!(
                            "{} {name}",
                            if gone { "dropped" } else { "nothing stored for" }
                        )],
                    })
                },
                Err(why) => refused(why.to_string()),
            }
        },
        Some(AuthOp::Expiry {
            name,
            date,
        }) => {
            match flow::expiry(ENTRIES, store, name, date, today) {
                Ok(line) => {
                    finish(globals, Report {
                        ok:    true,
                        lines: vec![line],
                    })
                },
                Err(why) => refused(why),
            }
        },
        Some(AuthOp::Token {
            name,
        }) => {
            match flow::token(ENTRIES, store, name) {
                Ok(t) => bare(&t),
                Err(why) => refused(why),
            }
        },
        Some(AuthOp::Npmrc) => {
            let at = npmrc_path(cfg)?;
            match flow::write_npmrc(&at, store) {
                Ok(()) => bare(&at.display().to_string()),
                Err(why) => refused(why),
            }
        },
        Some(AuthOp::Env) => {
            finish(globals, Report {
                ok:    true,
                lines: flow::env_lines(ENTRIES, store, "homma release auth"),
            })
        },
        Some(AuthOp::Diagnose {
            name,
        }) => {
            match flow::diagnose(ENTRIES, store, &Live, name, today) {
                Ok(lines) => {
                    finish(globals, Report {
                        ok: true,
                        lines,
                    })
                },
                Err(why) => refused(why),
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::recording::{Seen, ran};

    fn op(args: &[&str]) -> Seen {
        let mut line = vec!["release"];
        line.extend_from_slice(args);
        ran(&line)
    }

    #[test]
    fn the_npmrc_is_the_configured_path_against_the_root_or_under_the_cache() {
        let mut cfg = Config::parse(
            "[workspace]\nname = \"w\"\npath = \"/ws\"\n\n[auth]\nnpmrc = \"keep/npmrc\"\n",
        )
        .unwrap();
        assert_eq!(npmrc_path(&cfg).unwrap(), PathBuf::from("/ws/keep/npmrc"));
        cfg.auth.npmrc = None;
        let default = npmrc_path(&cfg).unwrap();
        assert!(default.ends_with("homma/npmrc"), "{}", default.display());
        // a token inside a working tree is one `git add -A` from published
        let here = std::env::current_dir().unwrap();
        assert!(!default.starts_with(&here), "{}", default.display());
    }

    #[test]
    fn every_verb_of_the_python_parses_under_release() {
        let seen = op(&["auth"]);
        assert_eq!(seen.ran, "release auth");
        assert!(!seen.on("no-browser"));
        assert_eq!(op(&["auth", "status"]).ran, "release auth status");
        let seen = op(&["auth", "fix", "jsr", "--no-browser"]);
        assert_eq!(seen.ran, "release auth fix");
        assert!(seen.on("no-browser"));
        assert!(op(&["auth", "--no-browser"]).on("no-browser"));
        for (verb, ran) in [
            (&["auth", "token", "crates-io"][..], "release auth token"),
            (&["auth", "npmrc"], "release auth npmrc"),
            (&["auth", "env"], "release auth env"),
        ] {
            assert_eq!(op(verb).ran, ran, "{verb:?}");
        }
        let seen = op(&["versions", "homma"]);
        assert_eq!(seen.ran, "release versions");
        assert_eq!(seen.one("repo"), Some("homma"));
        assert!(!seen.on("all"));
        assert!(op(&["versions", "--all"]).on("all"));
        assert_eq!(
            op(&["versions", "plan", "homma"]).ran,
            "release versions plan"
        );
        let seen = op(&["versions", "retag", "--apply"]);
        assert_eq!(seen.ran, "release versions retag");
        assert_eq!(seen.one("repo"), None);
        assert!(seen.on("apply"));
        let seen = op(&["versions", "tag", "homma", "--manifest", "x/Cargo.toml"]);
        assert_eq!(seen.ran, "release versions tag");
        assert_eq!(seen.one("manifest"), Some("x/Cargo.toml"));
        let seen = op(&["estate"]);
        assert_eq!(seen.ran, "release estate");
        assert_eq!(seen.one("json"), None);
        assert_eq!(op(&["estate", "jumps"]).ran, "release estate jumps");
        assert_eq!(
            op(&["estate", "--json", "out.json"]).one("json"),
            Some("out.json")
        );
    }
}
