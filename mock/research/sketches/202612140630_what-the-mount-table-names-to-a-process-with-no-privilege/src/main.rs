//! What the mount table the system gives a process with no privilege names,
//! read against the device of each entry and of its parent.
//!
//! The sketch reads `/proc/self/mountinfo` as it was started, then drops every
//! privilege it has (supplementary groups, group and user to the overflow ids,
//! every capability gone with the user), shows that it lost them by being
//! refused a directory only a privileged process opens, and reads the table
//! again. For every entry the table names it compares the device the table
//! gives with the device `stat` gives the mount point and its parent, and says
//! which entries the device alone finds and which only the table finds. It
//! counts the entries whose root within their file system is not `/`, the mark
//! a bind mount of a directory carries in that table. It mounts nothing.
//!
//! Run it as the machine's privileged user, so the drop is a real one:
//! `cargo run --offline` from this directory.

use std::collections::BTreeSet;
use std::ffi::CString;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// One line of the table: its mount id, its parent's, the device as the table
/// gives it, the root within the file system and the mount point.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Entry {
    id:     u32,
    parent: u32,
    device: (u32, u32),
    root:   String,
    point:  String,
}

/// Reads the table the system gives this process.
fn table() -> Vec<Entry> {
    let text = fs::read_to_string("/proc/self/mountinfo").expect("the mount table reads");
    text.lines()
        .map(|line| {
            let fields: Vec<&str> = line.split(' ').collect();
            let (major, minor) = fields[2].split_once(':').expect("a device is major:minor");
            Entry {
                id:     fields[0].parse().expect("a mount id"),
                parent: fields[1].parse().expect("a parent id"),
                device: (
                    major.parse().expect("a major"),
                    minor.parse().expect("a minor"),
                ),
                root:   unescape(fields[3]),
                point:  unescape(fields[4]),
            }
        })
        .collect()
}

/// The table writes a space, a tab, a newline and a backslash as three octal
/// digits after a backslash.
fn unescape(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 4 <= bytes.len() {
            let digits = &field[i + 1 .. i + 4];
            if let Ok(value) = u8::from_str_radix(digits, 8) {
                out.push(value);
                i += 4;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The device `stat` gives a path, as the table writes it.
fn device_of(path: &Path) -> Option<(u32, u32)> {
    let dev = fs::symlink_metadata(path).ok()?.dev();
    Some((libc::major(dev) as u32, libc::minor(dev) as u32))
}

/// The capabilities this process holds in effect, as its status gives them.
fn effective_caps() -> String {
    fs::read_to_string("/proc/self/status")
        .expect("the status reads")
        .lines()
        .find(|l| l.starts_with("CapEff:"))
        .map(|l| l.trim_start_matches("CapEff:").trim().to_owned())
        .unwrap_or_default()
}

/// Drops the groups, the group and the user to the overflow ids.
fn drop_privilege() {
    let nobody = 65534;
    // SAFETY: plain system calls on this process's own credentials.
    unsafe {
        assert_eq!(libc::setgroups(0, std::ptr::null()), 0, "the groups drop");
        assert_eq!(libc::setgid(nobody), 0, "the group drops");
        assert_eq!(libc::setuid(nobody), 0, "the user drops");
    }
}

/// Whether a directory only a privileged process may open opens.
fn opens(path: &str) -> bool {
    let c = CString::new(path).expect("a path holds no nul");
    // SAFETY: a call of `opendir` on a valid string, closed at once.
    unsafe {
        let dir = libc::opendir(c.as_ptr());
        if dir.is_null() {
            false
        } else {
            libc::closedir(dir);
            true
        }
    }
}

fn main() {
    let guarded = "/root";
    let before = table();
    // SAFETY: reads this process's own ids.
    let (uid, euid) = unsafe { (libc::getuid(), libc::geteuid()) };
    println!(
        "started as uid {uid} euid {euid}, CapEff {}, {guarded} opens: {}",
        effective_caps(),
        opens(guarded)
    );
    println!("the table as started: {} entries", before.len());

    drop_privilege();
    // SAFETY: reads this process's own ids.
    let (uid, euid) = unsafe { (libc::getuid(), libc::geteuid()) };
    println!(
        "dropped to uid {uid} euid {euid}, CapEff {}, {guarded} opens: {}",
        effective_caps(),
        opens(guarded)
    );

    let after = table();
    let seen_before: BTreeSet<&Entry> = before.iter().collect();
    let seen_after: BTreeSet<&Entry> = after.iter().collect();
    println!(
        "the table with no privilege: {} entries, {} the same as started, {} only as started, {} only now",
        after.len(),
        seen_before.intersection(&seen_after).count(),
        seen_before.difference(&seen_after).count(),
        seen_after.difference(&seen_before).count()
    );

    let mut by_device = 0;
    let mut table_only = 0;
    let mut table_disagrees = 0;
    for entry in &after {
        let point = Path::new(&entry.point);
        let parent = point.parent().unwrap_or(point);
        let own = device_of(point);
        let above = device_of(parent);
        let found = if point == parent {
            "the root of the tree"
        } else if own.is_some() && own != above {
            by_device += 1;
            "its device differs from its parent's"
        } else {
            table_only += 1;
            "only the table names it"
        };
        if own != Some(entry.device) {
            table_disagrees += 1;
        }
        println!(
            "  {} root {} table {:?} stat {:?} parent {:?}: {found}",
            entry.point, entry.root, entry.device, own, above
        );
    }
    let binds = after.iter().filter(|e| e.root != "/").count();
    println!("found by device: {by_device}; found by the table alone: {table_only}");
    println!("entries whose stat device is not the table's (a mount over it): {table_disagrees}");
    println!("entries whose root is not /, a bind mount's mark: {binds}");

    // The contrast: a directory that is no mount point is not named, and its
    // device is its parent's.
    let plain = Path::new("/usr/bin");
    let named = after.iter().any(|e| Path::new(&e.point) == plain);
    println!(
        "contrast {}: named {named}, device {:?}, parent {:?}",
        plain.display(),
        device_of(plain),
        device_of(plain.parent().unwrap_or(plain))
    );
}
