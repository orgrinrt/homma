//! Whether the system's lock on a file is seen free once the process that held it is killed,
//! whether a program that process started keeps it, whether that program is still found by its
//! process group once the holder is gone, and whether a group's leader can be told apart from a
//! group with no leader. And whether a lock handed across an exec to a process that marks it
//! closed on exec again, and starts a program of its own, is held by that process alone.
//!
//! A holder, started in a session of its own as a start's process of the steps would be, takes
//! the lock std's `File::try_lock` takes, starts `sleep` as a step would, and waits. The sketch
//! then kills the holder outright and asks: is the lock free, is the group still there, is there
//! a process with the group's number, and is it the leader with the start time it had. Four
//! cases: the descriptor closed on exec, the program in the holder's group; the descriptor
//! handed to the program; the program in a group of its own; and the hand-over as a start makes
//! it, to a runner that closes the descriptor on exec again and starts a program of its own.
//! Nothing here prints a process id or names a process of the machine.

use std::fs::{File, TryLockError};
use std::os::fd::{AsRawFd, FromRawFd};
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
    /// The descriptor handed to a runner that closes it on exec again and starts a program of
    /// its own in a group of its own; the holder then ends.
    HandOver,
}

impl Case {
    fn word(self) -> &'static str {
        match self {
            Self::ClosedOnExec => "closed",
            Self::HandedOn => "handed",
            Self::OwnGroup => "own",
            Self::HandOver => "handover",
        }
    }
}

fn set_cloexec(fd: i32, on: bool) {
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFD);
        let next = if on { flags | libc::FD_CLOEXEC } else { flags & !libc::FD_CLOEXEC };
        libc::fcntl(fd, libc::F_SETFD, next);
    }
}

fn sleeper(own_group: bool) -> std::process::Child {
    let mut cmd = Command::new("sleep");
    cmd.arg("30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if own_group {
        cmd.process_group(0);
    }
    cmd.spawn().unwrap()
}

/// The runner of the hand-over: takes the descriptor whose number it is given, marks it closed on
/// exec again, starts its program and says both ids.
fn runner(fd: i32, ready: &str) -> ! {
    // Owned from here, so it closes when this process ends however it ends.
    let file = unsafe { File::from_raw_fd(fd) };
    set_cloexec(file.as_raw_fd(), true);
    let child = sleeper(true);
    std::fs::write(ready, format!("{} {}", std::process::id(), child.id())).unwrap();
    std::thread::sleep(Duration::from_secs(60));
    drop(file);
    std::process::exit(0);
}

/// The holder: takes the lock, hands it on or not, starts the program, and says the ids the
/// sketch watches in its ready file, which only the sketch reads.
fn holder(lock: &str, ready: &str, case: &str) -> ! {
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock)
        .unwrap();
    file.try_lock().expect("the holder takes the lock first");
    if case == "handover" {
        // Hand the descriptor across an exec to the runner, by its number, then end.
        set_cloexec(file.as_raw_fd(), false);
        let me = std::env::current_exe().unwrap();
        Command::new(me)
            .args(["runner", &file.as_raw_fd().to_string(), ready])
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        std::process::exit(0);
    }
    if case == "handed" {
        set_cloexec(file.as_raw_fd(), false);
    }
    let child = sleeper(case == "own");
    std::fs::write(ready, format!("{} {}", std::process::id(), child.id())).unwrap();
    std::thread::sleep(Duration::from_secs(60));
    std::process::exit(0);
}

fn ids(ready: &Path) -> (i32, i32) {
    for _ in 0 .. 100 {
        if let Ok(text) = std::fs::read_to_string(ready)
            && let Some((h, c)) = text.split_once(' ')
        {
            return (h.parse().unwrap(), c.parse().unwrap());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("the holder said its ids");
}

fn gone_after(group: i32) -> Option<u32> {
    for n in 0 .. 50 {
        if !group_there(group) {
            return Some(n);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    None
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
    println!("[{case:?}]");
    if case == Case::HandOver {
        // The holder hands the lock on and ends by itself, as a start does.
        let _ = holder.wait();
        let (r, c) = ids(&ready);
        println!(
            "  the start ended, the runner holding the lock: lock free = {}",
            free(&lock)
        );
        unsafe { libc::kill(r, libc::SIGKILL) };
        let mut freed_after = None;
        for n in 0 .. 50 {
            if free(&lock) {
                freed_after = Some(n);
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        println!(
            "  the runner killed, its program running on in its own group (state {:?}): lock free after {:?} checks a tenth of a second apart",
            state(c),
            freed_after
        );
        unsafe { libc::kill(-c, libc::SIGKILL) };
        println!(
            "  the program's group killed: gone after {:?} checks",
            gone_after(c)
        );
        return;
    }
    let (h, c) = ids(&ready);
    // The group the program is in: the holder's, or its own.
    let group = if case == Case::OwnGroup { c } else { h };
    let leader_start = started(group);
    println!("  while the holder lives: lock free = {}", free(&lock));
    unsafe { libc::kill(h, libc::SIGKILL) };
    let _ = holder.wait();
    let still = started(group);
    println!(
        "  the holder killed and reaped: lock free = {}, the program's group answers = {}, a process has the group's number = {}, that process has the leader's start time = {}, program state = {:?}",
        free(&lock),
        group_there(group),
        still.is_some(),
        still.is_some() && still == leader_start,
        state(c),
    );
    unsafe { libc::kill(-group, libc::SIGKILL) };
    println!(
        "  the group killed: gone after {:?} checks a tenth of a second apart, lock free = {}",
        gone_after(group),
        free(&lock)
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("holder") => holder(&args[2], &args[3], &args[4]),
        Some("runner") => runner(args[2].parse().unwrap(), &args[3]),
        _ => {},
    }
    println!(
        "the system reports a boot id: {}",
        std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .is_ok_and(|s| !s.trim().is_empty())
    );
    let dir: PathBuf = std::env::temp_dir().join(format!("sketch-lock-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    run(&dir, Case::ClosedOnExec);
    run(&dir, Case::HandedOn);
    run(&dir, Case::OwnGroup);
    run(&dir, Case::HandOver);
    let _ = std::fs::remove_dir_all(&dir);
}
