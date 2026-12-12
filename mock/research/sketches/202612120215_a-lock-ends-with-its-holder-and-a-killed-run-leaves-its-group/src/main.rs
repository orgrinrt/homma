//! Whether the system's lock on a file is seen free once the process that held it is killed,
//! whether a program that process started keeps it, and whether that program is still found by
//! the process group of the killed holder.
//!
//! A holder, started in a session of its own as a start's process of the steps would be, takes
//! the lock std's `File::try_lock` takes, starts `sleep` as a step would, and waits. The sketch
//! then kills the holder outright and asks: is the lock free, is the group still there, and once
//! the group's last program is killed, is the group gone. Run twice: with the lock's descriptor
//! closed on exec, as std opens every file, and with it handed to the program.

use std::fs::{File, TryLockError};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// The state letter of `pid` in `/proc/<pid>/stat`, or none where there is no such process.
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

/// Whether any process is in the group `pgid`, by the signal 0 the system checks and does not send.
fn group_there(pgid: i32) -> bool {
    unsafe { libc::kill(-pgid, 0) == 0 }
}

/// The holder: takes the lock, hands it on or not, starts the program and says both ids.
fn holder(lock: &str, ready: &str, hand: bool) -> ! {
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock)
        .unwrap();
    file.try_lock().expect("the holder takes the lock first");
    if hand {
        // Clear the close-on-exec flag, so the program started below keeps the descriptor.
        unsafe {
            let fd = file.as_raw_fd();
            let flags = libc::fcntl(fd, libc::F_GETFD);
            libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC);
        }
    }
    let child = Command::new("sleep")
        .arg("30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    std::fs::write(ready, format!("{} {}", std::process::id(), child.id())).unwrap();
    std::thread::sleep(Duration::from_secs(60));
    std::process::exit(0);
}

fn case(dir: &Path, hand: bool) {
    let lock = dir.join(format!("run-{hand}.lock"));
    let ready = dir.join(format!("ready-{hand}"));
    let me = std::env::current_exe().unwrap();
    let mut cmd = Command::new(me);
    cmd.args([
        "holder",
        lock.to_str().unwrap(),
        ready.to_str().unwrap(),
        if hand { "hand" } else { "keep" },
    ])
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
    let label = if hand { "handed to the program" } else { "closed on exec" };
    println!("[{label}] holder {h}, program {c}, group {h}");
    println!("  while the holder lives: lock free = {}", free(&lock));
    unsafe { libc::kill(h, libc::SIGKILL) };
    let _ = holder.wait();
    println!(
        "  the holder killed and reaped: lock free = {}, group there = {}, program state = {:?}",
        free(&lock),
        group_there(h),
        state(c)
    );
    unsafe { libc::kill(-h, libc::SIGKILL) };
    let mut gone_after = None;
    for n in 0 .. 50 {
        if !group_there(h) {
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
        holder(&args[2], &args[3], args[4] == "hand");
    }
    let dir: PathBuf = std::env::temp_dir().join(format!("sketch-lock-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    println!(
        "this process is pid {}, the system's pid 1 is {:?}",
        std::process::id(),
        std::fs::read_to_string("/proc/1/comm").map(|s| s.trim().to_string())
    );
    case(&dir, false);
    case(&dir, true);
    let _ = std::fs::remove_dir_all(&dir);
}
