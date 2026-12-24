//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A sandbox for the tests of a start's removals: one temporary directory holding a copy of the
//! built engine, a home, a configuration directory and a search path of its own, and the content
//! repository and the roots beside them. Every run of the copy is handed those as its home, its
//! configuration directory, its working directory and its search path, and asserts before it runs
//! that each lies under the temporary directory, so no removal a test runs can reach a path outside
//! it.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use rustix::process::{Signal, pidfd_send_signal};

use super::left::{Seen, held, seen};
use super::seats::run_git;
use super::start::{TABLE, content_in};

/// The programs the search path of the sandbox holds, each a link to the machine's own.
const PROGRAMS: [(&str, &str); 2] = [("git", "/usr/bin/git"), ("sh", "/bin/sh")];

/// One temporary directory and the places of a removal test under it.
pub struct Sandbox {
    /// The temporary directory every place lies under; dropped, it takes them all away.
    pub dir:    tempfile::TempDir,
    /// Its path, resolved.
    pub base:   PathBuf,
    /// The copy of the built engine.
    pub engine: PathBuf,
    /// The home.
    pub home:   PathBuf,
    /// The configuration directory, the host's and the variables' alike.
    pub config: PathBuf,
    /// The one directory of the search path.
    pub path:   PathBuf,
    /// The content repository, none until [`Self::content`] writes it.
    pub repo:   PathBuf,
}

impl Sandbox {
    /// A new sandbox: the built engine copied to `engine` under it, a home, a configuration
    /// directory and a search path holding links to the programs a start needs.
    pub fn at(engine: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let engine = base.join(engine);
        let home = base.join("home");
        let config = base.join("config");
        let path = base.join("path");
        let repo = base.join("repo");
        for made in [engine.parent().unwrap(), &home, &config, &path, &repo] {
            std::fs::create_dir_all(made).unwrap();
        }
        let built = assert_cmd::cargo::cargo_bin("homma-engine");
        std::fs::copy(&built, &engine).unwrap();
        for (name, target) in PROGRAMS {
            std::os::unix::fs::symlink(target, path.join(name)).unwrap();
        }
        Self {
            dir,
            base,
            engine,
            home,
            config,
            path,
            repo,
        }
    }

    /// A new sandbox with the engine copied to `engine/homma-engine` under it.
    pub fn new() -> Self {
        Self::at("engine/homma-engine")
    }

    /// Whether `path` lies under the sandbox, by its levels as written.
    pub fn holds(&self, path: &Path) -> bool {
        path.starts_with(&self.base) && !path.components().any(|c| c.as_os_str() == "..")
    }

    /// The path a row or a root writes as `path`, one beginning `~/` read under the sandbox's home.
    pub fn written(&self, path: &Path) -> PathBuf {
        path.strip_prefix("~")
            .map_or_else(|_| path.to_path_buf(), |rest| self.home.join(rest))
    }

    /// The content repository written with `start`, lines added to the start table, and `rows`
    /// appended to its classes, the class `taking` among them given to the seat the role binds.
    pub fn content(&self, start: &str, rows: &str) {
        let rows = format!("{rows}\n");
        content_in(&self.repo, &format!("{TABLE}{start}\n"), &rows);
        let classes = self.repo.join("registry/classes.toml");
        let text = std::fs::read_to_string(&classes).unwrap();
        let given = text.replace(
            "classes = [\"building\", \"reading\"]",
            "classes = [\"building\", \"reading\", \"taking\"]",
        );
        assert_ne!(given, text, "the fixture's seat holds the class `taking`");
        std::fs::write(&classes, given).unwrap();
        run_git(&self.repo, &["commit", "-qam", "taking"]);
    }

    /// The copy of the engine run with `args` from `cwd`, with the sandbox's home, configuration
    /// directory and search path and nothing else of the test's environment but `vars`. Each place
    /// and each variable naming a path is asserted to lie under the sandbox before it runs.
    pub fn engine(&self, cwd: &Path, args: &[&str], vars: &[(&str, &str)]) -> Command {
        for place in [&self.engine, &self.home, &self.config, &self.path, &cwd.to_path_buf()] {
            assert!(
                self.holds(place),
                "{} lies outside the sandbox",
                place.display()
            );
        }
        for (name, value) in vars {
            assert!(
                !value.starts_with('/') || self.holds(Path::new(value)),
                "{name} names {value} outside the sandbox"
            );
        }
        let mut cmd = Command::new(&self.engine);
        cmd.env_clear()
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("XDG_CACHE_HOME", self.base.join("cache"))
            .env("CLAUDE_CONFIG_DIR", &self.config)
            .env("PATH", &self.path)
            .env("FIXTURE_TOKEN", "set")
            .args(args)
            .current_dir(cwd);
        for (name, value) in vars {
            cmd.env(name, value);
        }
        cmd
    }

    /// The output of [`Self::engine`] run to its end.
    pub fn run(&self, cwd: &Path, args: &[&str], vars: &[(&str, &str)]) -> Output {
        let mut cmd = self.engine(cwd, args, vars);
        busy_retried(|| cmd.output())
    }

    /// `homma start <args>` over the content repository with `payload` on its input.
    pub fn start(&self, args: &[&str], payload: &str) -> Output {
        let manifest = self.repo.join("homma.toml");
        let mut all = vec!["--config", manifest.to_str().unwrap(), "start"];
        all.extend_from_slice(args);
        let mut cmd = self.engine(&self.repo, &all, &[]);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = busy_retried(|| cmd.spawn());
        child
            .stdin
            .take()
            .unwrap()
            .write_all(payload.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    /// A start that binds, then `homma start wait` until its steps and removals end.
    pub fn bind_and_wait(&self) -> Output {
        let out = self.start(&[], r#"{"source": "startup"}"#);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out));
        self.start(&["wait"], "")
    }

    /// The content repository with `roots` as `[start] removal_roots`, `start` added to the start
    /// table, the class `taking` removing `ids`, and the removal rows `rows`, each root and each path
    /// a row names asserted to lie under the sandbox before anything is written.
    pub fn given(&self, roots: &[&Path], start: &str, ids: &[&str], rows: &[String]) {
        for root in roots {
            assert!(
                self.holds(&self.written(root)),
                "{} lies outside the sandbox",
                root.display()
            );
        }
        for row in rows {
            for line in row.lines().filter(|l| l.starts_with("paths")) {
                for path in line.split('"').skip(1).step_by(2) {
                    assert!(
                        self.holds(&self.written(Path::new(path))),
                        "{path} lies outside the sandbox"
                    );
                }
            }
        }
        let quoted: Vec<String> = roots
            .iter()
            .map(|r| format!("{:?}", r.display().to_string()))
            .collect();
        let start = format!("removal_roots = [{}]\n{start}", quoted.join(", "));
        self.content(&start, &format!("{}\n{}", rows.join("\n"), taking(ids)));
    }

    /// The git directory of the content repository.
    pub fn git_dir(&self) -> PathBuf {
        let out = homma_core::testing::git_command()
            .args(["rev-parse", "--absolute-git-dir"])
            .current_dir(&self.repo)
            .output()
            .unwrap();
        PathBuf::from(String::from_utf8_lossy(&out.stdout).trim())
    }

    /// The record of the start, as a table.
    pub fn record(&self) -> toml::Value {
        let text = std::fs::read_to_string(self.git_dir().join("homma/start.toml")).unwrap();
        toml::from_str(&text).unwrap()
    }

    /// The record of the start written back as `change` leaves the table.
    pub fn record_changed(&self, change: impl FnOnce(&mut toml::Value)) {
        let mut rec = self.record();
        change(&mut rec);
        let text = toml::to_string(&rec).unwrap();
        std::fs::write(self.git_dir().join("homma/start.toml"), text).unwrap();
    }

    /// The record written back with the removal `id` marked running since a moment of 2026, as a
    /// process of the steps leaves it while the removal's child runs.
    pub fn removal_running(&self, id: &str) {
        self.record_changed(|rec| {
            let removals = rec["removals"].as_array_mut().unwrap();
            let removal = removals
                .iter_mut()
                .find(|r| r["id"].as_str() == Some(id))
                .unwrap();
            removal["outcome"] = toml::Value::String("running".into());
            removal.as_table_mut().unwrap().insert(
                "began".into(),
                toml::Value::String("2026-01-01T00:00:00Z".into()),
            );
        });
    }

    /// The file of the tree's run lock, which a process of the steps holds while it runs.
    pub fn run_lock(&self) -> PathBuf {
        self.git_dir().join("homma/start-run.lock")
    }

    /// `homma start held` over the content repository, with no call on its input.
    pub fn held(&self) -> Output {
        self.start(&["held"], "")
    }

    /// Per root of the listing of what is found, the root as written and the entries found there.
    pub fn found(&self) -> Vec<(String, Vec<String>)> {
        let rec = self.record();
        let roots = rec
            .get("found")
            .and_then(|f| f.get("roots"))
            .and_then(|r| r.as_array())
            .cloned()
            .unwrap_or_default();
        roots
            .iter()
            .map(|r| {
                let entries = r
                    .get("entries")
                    .and_then(|e| e.as_array())
                    .map(|e| {
                        e.iter()
                            .filter_map(|x| x.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                (r["root"].as_str().unwrap().to_string(), entries)
            })
            .collect()
    }

    /// Each path of the removal `id` with its outcome and why, as the record holds them.
    pub fn paths(&self, id: &str) -> Vec<(String, String, String)> {
        let rec = self.record();
        let removals = rec
            .get("removals")
            .and_then(|r| r.as_array())
            .cloned()
            .unwrap_or_default();
        let removal = removals
            .iter()
            .find(|r| r["id"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("no removal `{id}` in {rec:?}"));
        let word =
            |v: &toml::Value, k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        removal
            .get("paths")
            .and_then(|p| p.as_array())
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|p| (word(p, "path"), word(p, "outcome"), word(p, "why")))
            .collect()
    }

    /// The outcome of the removal `id` in the record.
    pub fn outcome(&self, id: &str) -> String {
        let rec = self.record();
        rec.get("removals")
            .and_then(|r| r.as_array())
            .and_then(|r| r.iter().find(|r| r["id"].as_str() == Some(id)))
            .and_then(|r| r["outcome"].as_str())
            .unwrap_or("")
            .to_string()
    }
}

impl Drop for Sandbox {
    /// Every process the sandbox's copy of the engine runs ended with its group, and where one leads
    /// a session of its own, as the process of the steps does, every process of that session, a
    /// step's program among them: a test whose assertion fails before its wait leaves none behind.
    /// Where the test's own group and session cannot be read nothing is ended, and the test fails
    /// saying so, or says so on its errors where it is failing already.
    fn drop(&mut self) {
        if let Err(why) = end_started(&self.engine, own()) {
            if std::thread::panicking() {
                eprintln!("{why}");
            } else {
                panic!("{why}");
            }
        }
    }
}

/// The processes of this machine whose executable is `engine`, or was before it was taken away,
/// by their ids.
pub fn running(engine: &Path) -> Vec<i32> {
    pids()
        .into_iter()
        .filter(|pid| {
            std::fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|exe| is_engine(&exe, engine))
        })
        .collect()
}

/// Whether `exe`, as `/proc` gives a process's executable, is `engine` or was before it was taken
/// away.
fn is_engine(exe: &Path, engine: &Path) -> bool {
    exe == engine || exe == PathBuf::from(format!("{} (deleted)", engine.display()))
}

/// The processes of this machine whose words hold `word`, by their ids.
pub fn naming(word: &str) -> Vec<i32> {
    pids()
        .into_iter()
        .filter(|pid| {
            std::fs::read(format!("/proc/{pid}/cmdline"))
                .is_ok_and(|words| String::from_utf8_lossy(&words).contains(word))
        })
        .collect()
}

/// The ids of every process of this machine.
fn pids() -> Vec<i32> {
    std::fs::read_dir("/proc")
        .map(|dir| {
            dir.flatten()
                .filter_map(|e| e.file_name().to_str()?.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// The group and the session of the test's own process, none where `/proc` does not give them.
pub fn own() -> Option<(i32, i32)> {
    let me = i32::try_from(std::process::id()).ok()?;
    seen(me).map(|s| (s.group, s.session))
}

/// The process `pid`, chosen where `/proc` gave `was` of it, sent the signal that ends it through a
/// descriptor taken on it, where what `/proc` gives of the number after the descriptor is taken is
/// still `was`, its executable, group, session and start time alike. A number given to another
/// process after `was` was read is never signalled. Whether a signal was sent.
pub fn end_held(pid: i32, was: &Seen) -> bool {
    held(pid, |now| now == was)
        .is_some_and(|process| pidfd_send_signal(&process, Signal::KILL).is_ok())
}

/// Each process of this machine whose reading answers `chosen`, ended through a descriptor on it.
fn end_each(chosen: impl Fn(&Seen) -> bool) {
    for pid in pids() {
        if let Some(was) = seen(pid).filter(|s| chosen(s)) {
            end_held(pid, &was);
        }
    }
}

/// The processes `engine` runs ended, each with every process of its group, and every process of a
/// session one of them leads, until none runs; never a process of the group or the session `own`
/// gives, the test's own. Each process is signalled through a descriptor on it, read again after
/// the descriptor is taken. Where `own` is none nothing is signalled, and the error says so.
///
/// # Errors
/// The test's own group and session were not read.
pub fn end_started(engine: &Path, own: Option<(i32, i32)>) -> Result<(), String> {
    let Some((own_group, own_session)) = own else {
        return Err(format!(
            "the test's own group and session cannot be read, so nothing `{}` runs is ended",
            engine.display()
        ));
    };
    let foreign = |s: &Seen| s.group != own_group && s.session != own_session;
    for _ in 0 .. 200 {
        let started = running(engine);
        if started.is_empty() {
            return Ok(());
        }
        for pid in started {
            let Some(was) = seen(pid) else {
                continue;
            };
            if was.session == pid && was.session != own_session {
                end_each(|s| s.session == was.session && foreign(s));
            }
            if was.group != own_group {
                end_each(|s| s.group == was.group && foreign(s));
            }
            if was.exe.as_deref().is_some_and(|exe| is_engine(exe, engine)) {
                end_held(pid, &was);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    Ok(())
}

/// What `spawn` gives, made again while the system says the copy of the engine is busy: a test
/// beside this one that forks while the copy's file is open for writing holds it open in its child
/// until that child runs its own program, a moment at most.
pub fn busy_retried<T>(mut spawn: impl FnMut() -> std::io::Result<T>) -> T {
    for _ in 0 .. 200 {
        match spawn() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(25));
            },
            other => return other.unwrap(),
        }
    }
    spawn().unwrap()
}

/// Writes `body` at `path`, its directories made.
pub fn plant(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// A removal row of `id` over `paths`, with a limit of 60 seconds.
pub fn removal(id: &str, paths: &[&str]) -> String {
    let quoted: Vec<String> = paths.iter().map(|p| format!("{p:?}")).collect();
    format!(
        "[[removal]]\nid = \"{id}\"\ndescription = \"d\"\nlimit = 60\npaths = [{}]\n",
        quoted.join(", ")
    )
}

/// The class `taking`, removing `removes`.
pub fn taking(removes: &[&str]) -> String {
    let quoted: Vec<String> = removes.iter().map(|p| format!("{p:?}")).collect();
    format!(
        "[[seat_class]]\nid = \"taking\"\ndescription = \"d\"\nremoves = [{}]\n",
        quoted.join(", ")
    )
}

/// What a run wrote on its output and its errors.
pub fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}
