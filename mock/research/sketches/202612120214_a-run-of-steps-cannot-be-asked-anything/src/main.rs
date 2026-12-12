//! Whether a program run by a start's steps can be made to wait on an answer.
//!
//! Each case starts a child and watches it for a bounded number of checks, and
//! says whether it ended by itself, was stopped by the system, or was still
//! going when the watch ended. Nothing here reaches a network: git is asked
//! for a credential of a host by `git credential fill`, the same path a fetch
//! takes when a server asks for one, with a configuration of the sketch's own
//! in a directory of its own.
//!
//! Run it twice: as it is, with no terminal, and under a pseudo-terminal
//! (`script -qec <binary> /dev/null`), where the cases that need a terminal
//! say what they see.

use std::io::{IsTerminal, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// How the child was found once the watch ended.
#[derive(Debug)]
enum Seen {
    /// It ended by itself, with this exit and these last lines of its errors.
    Ended(Option<i32>, String),
    /// The system stopped it (state `T`), as a read of a terminal from a
    /// background group is stopped.
    Stopped,
    /// It was still running when the watch ended, and was ended by the sketch.
    StillGoing,
}

/// The state letter of `pid` in `/proc/<pid>/stat`.
fn state(pid: u32) -> Option<char> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after = stat.rsplit_once(") ")?.1;
    after.chars().next()
}

/// Watch `child` for up to `checks` checks a tenth of a second apart.
fn watch(mut child: Child, checks: u32) -> Seen {
    for _ in 0 .. checks {
        if let Ok(Some(status)) = child.try_wait() {
            let mut err = String::new();
            if let Some(mut e) = child.stderr.take() {
                use std::io::Read;
                let _ = e.read_to_string(&mut err);
            }
            let last: Vec<&str> = err.lines().rev().take(2).collect();
            return Seen::Ended(
                status.code(),
                last.into_iter().rev().collect::<Vec<_>>().join(" | "),
            );
        }
        if state(child.id()) == Some('T') {
            let _ = child.kill();
            let _ = child.wait();
            return Seen::Stopped;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
    Seen::StillGoing
}

/// How a child is started relative to the sketch's own session.
#[derive(Clone, Copy, Debug)]
enum Place {
    /// A process group of its own, in the sketch's session: what a start does today.
    OwnGroup,
    /// A session of its own, with no controlling terminal.
    OwnSession,
}

fn placed(mut cmd: Command, place: Place) -> Command {
    match place {
        Place::OwnGroup => {
            cmd.process_group(0);
        },
        Place::OwnSession => unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        },
    }
    cmd
}

/// The child that opens the controlling terminal and reads one byte from it.
fn reads_the_terminal() {
    match std::fs::File::open("/dev/tty") {
        Ok(mut tty) => {
            use std::io::Read;
            let mut b = [0u8; 1];
            match tty.read(&mut b) {
                Ok(n) => eprintln!("read {n} bytes from the terminal"),
                Err(e) => eprintln!("the read failed: {e}"),
            }
            std::process::exit(0);
        },
        Err(e) => {
            eprintln!("the terminal did not open: {e}");
            std::process::exit(3);
        },
    }
}

/// A scratch directory of the sketch's own, with an empty global git config.
fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sketch-asked-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("gitconfig"), "").unwrap();
    dir
}

/// A program at `path` that writes `marker` when it runs, then does `then`.
fn program(path: &Path, marker: &Path, then: &str) {
    let text = format!("#!/bin/sh\necho ran >> '{}'\n{then}\n", marker.display());
    std::fs::write(path, text).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// `git credential fill` for an https host, in `place`, with git's global config at `global` and
/// the variables `vars` set (an empty value set as empty) and `unset` taken out.
fn fill(dir: &Path, place: Place, vars: &[(&str, &str)], unset: &[&str]) -> Seen {
    let mut cmd = Command::new("git");
    cmd.args(["credential", "fill"])
        .env("GIT_CONFIG_GLOBAL", dir.join("gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("HOME", dir)
        .env_remove("GIT_TERMINAL_PROMPT")
        .env_remove("GIT_ASKPASS")
        .env_remove("SSH_ASKPASS")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    for name in unset {
        cmd.env_remove(name);
    }
    for (k, v) in vars {
        cmd.env(k, v);
    }
    let mut child = placed(cmd, place).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    input
        .write_all(b"protocol=https\nhost=example.invalid\n\n")
        .unwrap();
    drop(input);
    watch(child, 50)
}

fn marked(marker: &Path) -> bool {
    let ran = marker.exists();
    let _ = std::fs::remove_file(marker);
    ran
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("reads-the-terminal") {
        reads_the_terminal();
    }
    let terminal = std::io::stdin().is_terminal();
    println!("the sketch's own input is a terminal: {terminal}");

    // 1. A child that reads the terminal, in a group of its own and in a session of its own.
    let me = std::env::current_exe().unwrap();
    for place in [Place::OwnGroup, Place::OwnSession] {
        let mut cmd = Command::new(&me);
        cmd.arg("reads-the-terminal")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let child = placed(cmd, place).spawn().unwrap();
        println!(
            "1. a child reading the terminal, {place:?}: {:?}",
            watch(child, 30)
        );
    }

    let dir = scratch();
    let marker = dir.join("asked");

    // 2. git asked for a credential with no helper and no ask program.
    for place in [Place::OwnGroup, Place::OwnSession] {
        println!(
            "2. git asks with nothing configured, {place:?}: {:?}",
            fill(&dir, place, &[], &[])
        );
    }
    println!(
        "2. the same with GIT_TERMINAL_PROMPT=0, OwnGroup: {:?}",
        fill(&dir, Place::OwnGroup, &[("GIT_TERMINAL_PROMPT", "0")], &[])
    );

    // 3. An ask program in git's own configuration, with GIT_ASKPASS unset and set empty.
    let ask = dir.join("ask");
    program(&ask, &marker, "echo someone");
    std::fs::write(
        dir.join("gitconfig"),
        format!("[core]\n\taskPass = {}\n", ask.display()),
    )
    .unwrap();
    let seen = fill(&dir, Place::OwnSession, &[], &[]);
    println!(
        "3. core.askPass set, GIT_ASKPASS unset: {seen:?}, the ask program ran: {}",
        marked(&marker)
    );
    let seen = fill(&dir, Place::OwnSession, &[("GIT_ASKPASS", "")], &[]);
    println!(
        "3. core.askPass set, GIT_ASKPASS empty: {seen:?}, the ask program ran: {}",
        marked(&marker)
    );
    let seen = fill(
        &dir,
        Place::OwnSession,
        &[("SSH_ASKPASS", ask.to_str().unwrap())],
        &[],
    );
    println!(
        "3. SSH_ASKPASS set, nothing else: {seen:?}, the ask program ran: {}",
        marked(&marker)
    );
    let seen = fill(
        &dir,
        Place::OwnSession,
        &[("SSH_ASKPASS", ask.to_str().unwrap()), ("GIT_ASKPASS", "")],
        &[],
    );
    println!(
        "3. SSH_ASKPASS set, GIT_ASKPASS empty: {seen:?}, the ask program ran: {}",
        marked(&marker)
    );

    // 4. A credential helper that never answers, with every ask turned off.
    let helper = dir.join("helper");
    program(&helper, &marker, "sleep 30");
    std::fs::write(
        dir.join("gitconfig"),
        format!("[credential]\n\thelper = {}\n", helper.display()),
    )
    .unwrap();
    let seen = fill(
        &dir,
        Place::OwnSession,
        &[("GIT_TERMINAL_PROMPT", "0"), ("GIT_ASKPASS", "")],
        &[],
    );
    println!(
        "4. a helper that never answers, prompts and ask programs off: {seen:?}, the helper ran: {}",
        marked(&marker)
    );

    let _ = std::fs::remove_dir_all(&dir);
}
