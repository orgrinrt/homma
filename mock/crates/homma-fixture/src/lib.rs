//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! What a test needs to stage the world outside the code under test.
//!
//! Taken only as a dev-dependency, and depending on nothing of homma's, so the
//! tests of any crate may take it.
//!
//! The tests of a binary run on many threads and each may fork. A script
//! written by the test process is open for writing while it is written, and a
//! fork on another thread in that moment carries the descriptor into its child
//! until the child's exec, so running the script then fails as busy. Written by
//! a child `sh`, the script is never open for writing in the test process at
//! all; and a file the code under test writes is written in a child by running
//! that test alone there.

pub mod wire;

use std::ffi::OsStr;
use std::marker::PhantomData;
use std::panic::PanicHookInfo;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Write `text` to `path`, creating its directory, and give it `mode`, all in a
/// child `sh`.
pub fn script(path: &Path, text: &str, mode: u32) {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let planted = Command::new("sh")
        .args(["-c", "printf '%s' \"$1\" > \"$2\" && chmod \"$3\" \"$2\"", "sh"])
        .arg(text)
        .arg(path)
        .arg(format!("{mode:o}"))
        .status()
        .unwrap();
    assert!(planted.success(), "{} was not planted", path.display());
}

/// The command that runs the one test `name` of the current test binary alone,
/// in a child. `module` is the test's `module_path!()`.
pub fn alone(module: &str, name: &str) -> Command {
    let exact = match module.split_once("::") {
        Some((_, path)) => format!("{path}::{name}"),
        None => name.to_string(),
    };
    alone_at(&exact)
}

/// The command that runs the one test at `path`, its path in the binary
/// without the crate's name, alone in a child.
fn alone_at(path: &str) -> Command {
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", path, "--test-threads", "1"]);
    cmd
}

/// Checks that a child [`alone`] started ran its one test and that it passed.
pub fn passed(out: &Output) {
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        said.lines()
            .any(|l| l.starts_with("test result: ok. 1 passed;")),
        "the child did not run its one test to a pass: {said}"
    );
}

/// The variable a child [`own_process`] starts is given, holding the path of
/// the one test it runs.
const OWN_PROCESS: &str = "HOMMA_FIXTURE_OWN_PROCESS";

/// The variable naming the file the child writes its process id to, where
/// [`own_process`] answers there.
const OWN_MARK: &str = "HOMMA_FIXTURE_OWN_MARK";

/// Tells apart the marks of the children one test process starts.
static MARKS: AtomicUsize = AtomicUsize::new(0);

/// Whether [`own_process`] has answered in this process: it answers once.
static TAKEN: AtomicBool = AtomicBool::new(false);

/// What a test changes the shared state of its process through, made only by
/// [`own_process`] in the process it starts for that test.
///
/// It is made once a process, and it is not `Send`: it stays on the thread it
/// was made on.
pub struct OwnProcess {
    _here: PhantomData<*const ()>,
}

/// The hook a test puts in place of the process's panic hook.
type PanicHook = Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static>;

impl OwnProcess {
    /// Set the variable `key` of this process to `value`.
    ///
    /// # Safety
    /// No other thread of this process reads or writes the environment while
    /// this runs. The child `own_process` starts runs one test alone, so a test
    /// that has started no thread of its own keeps this.
    pub unsafe fn set_var(&self, key: impl AsRef<OsStr>, value: impl AsRef<OsStr>) {
        // SAFETY: the caller's promise above.
        unsafe { std::env::set_var(key, value) }
    }

    /// Take the variable `key` out of this process.
    ///
    /// # Safety
    /// As for [`OwnProcess::set_var`].
    pub unsafe fn remove_var(&self, key: impl AsRef<OsStr>) {
        // SAFETY: the caller's promise above.
        unsafe { std::env::remove_var(key) }
    }

    /// Put `hook` in place of this process's panic hook.
    pub fn set_panic_hook(&self, hook: PanicHook) {
        std::panic::set_hook(hook);
    }

    /// Take this process's panic hook out, leaving the default in its place.
    pub fn take_panic_hook(&self) -> PanicHook {
        std::panic::take_hook()
    }
}

/// For a test that changes what every test of its process shares, the
/// environment above all: the [`OwnProcess`] to change it through, in the
/// process this starts for the test, and nothing anywhere else.
///
/// It is called on the test's own thread and reads the test's path from the
/// thread's name, which the runner sets with one test thread as with many, so
/// it takes no name and a test cannot give another's. Outside the child it
/// starts that child, checks with [`passed`] that its one test passed, that
/// its output names this test as passed, and that it left the mark it writes
/// only where it answers, and answers nothing, and the test returns: nothing
/// of its body ran in this process.
///
/// In the child it answers once: a second call there, on the test's own
/// thread or on a thread the test named for itself, fails, so one
/// [`OwnProcess`] is made a process.
///
/// # Panics
/// On a thread that is no test's, on a second call in the child, and where the
/// child failed, ran another test, or never answered.
pub fn own_process() -> Option<OwnProcess> {
    let path = std::thread::current()
        .name()
        .filter(|n| *n != "main")
        .expect("`own_process` is called on a test's own thread, named by the test's path")
        .to_string();
    if std::env::var_os(OWN_PROCESS).is_some_and(|v| v == path.as_str()) {
        assert!(
            !TAKEN.swap(true, Ordering::SeqCst),
            "`own_process` answered once in this process already: one `OwnProcess` is made a process"
        );
        if let Some(mark) = std::env::var_os(OWN_MARK) {
            std::fs::write(mark, std::process::id().to_string()).expect("the mark is written");
        }
        return Some(OwnProcess {
            _here: PhantomData,
        });
    }
    let mark = std::env::temp_dir().join(format!(
        "homma-fixture-own-{}-{}",
        std::process::id(),
        MARKS.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_file(&mark);
    let out = alone_at(&path)
        .env(OWN_PROCESS, &path)
        .env(OWN_MARK, &mark)
        .output()
        .unwrap();
    let left = std::fs::read_to_string(&mark);
    let _ = std::fs::remove_file(&mark);
    passed(&out);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.lines().any(|l| l == format!("test {path} ... ok")),
        "the child did not pass `{path}`: {said}"
    );
    let left = left.unwrap_or_else(|_| {
        panic!("the child ran a test that never reached `own_process`: {said}")
    });
    assert_ne!(
        left.trim(),
        std::process::id().to_string(),
        "the mark names this process, not a child"
    );
    None
}

#[cfg(test)]
mod tests;
