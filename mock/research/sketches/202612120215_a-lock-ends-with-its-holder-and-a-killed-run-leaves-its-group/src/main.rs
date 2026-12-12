//! Whether the system's lock on a file is seen free once the process that held it is killed,
//! whether a program that process started keeps it, and whether that program is still found by
//! its process group, and known by the start time of the group's leader, once the holder is gone.
//!
//! A holder, started in a session of its own as a start's process of the steps would be, takes
//! the lock std's `File::try_lock` takes, starts `sleep` as a step would, and waits. The sketch
//! then kills the holder outright and asks: is the lock free, is the group still there, does its
//! leader still have the start time it had, and once the group is killed, is it gone. Three
//! cases: the lock's descriptor closed on exec, as std opens every file, the program in the
//! holder's group; the descriptor handed to the program; and the program in a group of its own,
//! as each step runs. Nothing here prints a process id or names a process of the machine.

use std::fs::{File, TryLockError};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// Field 22 of `/proc/<pid>/stat`, the start time of `pid` in clock ticks since boot, or none
/// where there is no such process.
fn started(pid: i32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after = stat.rsplit_once(") ")?.1;
    // `after` begins at field 3; field 22 is the 20th of it.
    after.split_whitespace().nth(19)?.parse().ok()
}

/// The state letter of `pid`, or none where there is no such process.
fn state(pid: i32) -> Option<char> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(") ")?.1.chars().next()
}

/// Whether the lock on `path` is free: taken and let go at once from a descriptor of this
/// process's own.
fn free(path: &Path) -> bool {
    let file = File::options().write(true).open(path).unwrap();
    match file.try_lock() {
        Ok(()) => true,
        Err(TryLockError::WouldBlock) => false,
        Err(TryLockError::Error(e)) => panic!("the lock could not be asked: {e}"),
    }
}

/// Whether any process is in the group `pgid`, by the signal 0 the system checks and does not
/// send.
fn group_there(pgid: i32) -> bool {
    unsafe { libc::kill(-pgid, 0) == 0 }
}

/// How the holder starts its program.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    /// The descriptor closed on exec, the program in the holder's group.
    ClosedOnExec,
    /// The descriptor handed to the program.
    HandedOn,
    /// The descriptor closed on exec, the program in a group of its own.
    OwnGroup,
}

impl Case {
    fn word(self) -> &'static str {
        match self {
            Self::ClosedOnExec => "closed",
            Self::HandedOn => "handed",
            Self::OwnGroup => "own",
        }
    }
}

/// The holder: takes the lock, hands it on or not, starts the program and says both ids in its
/// ready file, which only the sketch reads.
fn holder(lock: &str, ready: &str, case: &str) -> ! {
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock)
        .unwrap();
    file.try_lock().expect("the holder takes the lock first");
    if case == "handed" {
        // Clear the close-on-exec flag, so the program started below keeps the descriptor.
        unsafe {
            let fd = file.as_raw_fd();
            let flags = libc::fcntl(fd, libc::F_GETFD);
            libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC);
        }
    }
    let mut cmd = Command::new("sleep");
    cmd.arg("30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if case == "own" {
        cmd.process_group(0);
    }
    let child = cmd.spawn().unwrap();
    std::fs::write(ready, format!("{} {}", std::process::id(), child.id())).unwrap();
    std::thread::sleep(Duration::from_secs(60));
    std::process::exit(0);
}

fn run(dir: &Path, case: Case) {
    let lock = dir.join(format!("run-{}.lock", case.word()));
    let ready = dir.join(format!("ready-{}", case.word()));
    let me = std::env::current_exe().unwrap();
    let mut cmd = Command::new(me);
    cmd.args(["holder", lock.to_str().unwrap(), ready.to_str().unwrap(), case.word()])
        .stdin(Stdio::null());
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut holder = cmd.spawn().unwrap();
    let mut ids = None;
    for _ in 0 .. 100 {
        if let Ok(text) = std::fs::read_to_string(&ready)
            && let Some((h, c)) = text.split_once(' ')
        {
            ids = Some((h.parse::<i32>().unwrap(), c.parse::<i32>().unwrap()));
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let (h, c) = ids.expect("the holder said its ids");
    // The group the program is in: the holder's, or its own.
    let group = if case == Case::OwnGroup { c } else { h };
    let leader_start = started(group);
    println!("[{case:?}]");
    println!("  while the holder lives: lock free = {}", free(&lock));
    unsafe { libc::kill(h, libc::SIGKILL) };
    let _ = holder.wait();
    let still = started(group);
    println!(
        "  the holder killed and reaped: lock free = {}, the program's group there = {}, program state = {:?}, the group's leader there with the start time it had = {}",
        free(&lock),
        group_there(group),
        state(c),
        still.is_some() && still == leader_start,
    );
    unsafe { libc::kill(-group, libc::SIGKILL) };
    let mut gone_after = None;
    for n in 0 .. 50 {
        if !group_there(group) {
            gone_after = Some(n);
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    println!(
        "  the group killed: group gone after {:?} checks a tenth of a second apart, program state = {:?}, lock free = {}",
        gone_after,
        state(c),
        free(&lock)
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("holder") {
        holder(&args[2], &args[3], &args[4]);
    }
    let dir: PathBuf = std::env::temp_dir().join(format!("sketch-lock-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    run(&dir, Case::ClosedOnExec);
    run(&dir, Case::HandedOn);
    run(&dir, Case::OwnGroup);
    let _ = std::fs::remove_dir_all(&dir);
}
