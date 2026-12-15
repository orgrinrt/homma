//! What git says of the files a start writes into a tree a session opens in.
//!
//! A start writes a tree's local settings, its wrappers and its agent files,
//! and must leave no untracked file and change no tracked one. This builds a
//! clone and a linked worktree of it under the directory it is handed, and
//! prints for each tree: its own git directory and the clone's common one,
//! whether the first lies under the second, what `check-ignore` answers for
//! each path a start would write, before and after the file is there, and what
//! `status --porcelain` shows once they are written. It does the same for
//! trees cut by other routes: a worktree on no branch, a sparse worktree and a
//! clone of the clone made from its directory. Last it shows where the
//! worktree's `info/exclude` lies, and what a line there does in every tree.
//!
//! Every git it starts has the variables git names as local to a repository
//! taken out, as homma's reader of git does.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The variables git names as local to a repository, that a hook would hand.
const LOCAL: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_PREFIX",
];

/// The paths a start writes into a tree, relative to its root.
const WRITTEN: &[&str] = &[
    ".claude/settings.local.json",
    ".claude/agents/reviewer.md",
    ".claude/hooks/member--check.sh",
];

/// `git <args>` in `dir`: its exit code and its standard output, trimmed.
fn git(dir: &Path, args: &[&str]) -> (i32, String) {
    let mut c = Command::new("git");
    for v in LOCAL {
        c.env_remove(v);
    }
    let out = c
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "sketch")
        .env("GIT_AUTHOR_EMAIL", "sketch@invalid")
        .env("GIT_COMMITTER_NAME", "sketch")
        .env("GIT_COMMITTER_EMAIL", "sketch@invalid")
        .args(args)
        .output()
        .expect("git runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
    )
}

/// `git <args>` in `dir`, which must exit 0.
fn ok(dir: &Path, args: &[&str]) -> String {
    let (code, out) = git(dir, args);
    assert_eq!(code, 0, "git {args:?} in {}", dir.display());
    out
}

/// Write `text` at `rel` under `root`, its directories made.
fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// Print what git says of the tree at `root`, named `name`.
fn report(name: &str, root: &Path) {
    let own = PathBuf::from(ok(root, &[
        "rev-parse",
        "--path-format=absolute",
        "--git-dir",
    ]));
    let common = PathBuf::from(ok(root, &[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ]));
    println!("{name}: git dir {}", own.display());
    println!("{name}: common git dir {}", common.display());
    println!(
        "{name}: git dir is the common one: {}, lies under it: {}",
        own == common,
        own.starts_with(&common)
    );
    for rel in WRITTEN.iter().chain([&".claude/settings.json"]) {
        let (code, _) = git(root, &["check-ignore", "-q", rel]);
        println!("{name}: check-ignore {rel} before it is written: exit {code}");
    }
    for rel in WRITTEN {
        put(root, rel, "{}\n");
    }
    for rel in WRITTEN {
        let (code, _) = git(root, &["check-ignore", "-q", rel]);
        println!("{name}: check-ignore {rel} once written: exit {code}");
    }
    put(root, ".claude/settings.json", "{\"changed\":true}\n");
    let status = ok(root, &["status", "--porcelain", "--untracked-files=all"]);
    println!("{name}: status once all four are written:");
    for line in status.lines() {
        println!("  {line}");
    }
    // The tracked file put back as it was committed, by writing its bytes.
    put(root, ".claude/settings.json", "{}\n");
    let status = ok(root, &["status", "--porcelain", "--untracked-files=all"]);
    println!("{name}: status with the tracked file written back: {status:?}");
}

fn main() {
    let base = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("a directory to build the fixture in"),
    );
    let clone = base.join("clone");
    let tree = base.join("tree");
    std::fs::create_dir_all(&clone).unwrap();
    ok(&clone, &["init", "-q", "-b", "main"]);
    put(
        &clone,
        ".gitignore",
        "/.claude/settings.local.json\n/.claude/agents/\n",
    );
    put(&clone, ".claude/settings.json", "{}\n");
    ok(&clone, &["add", ".gitignore", ".claude/settings.json"]);
    ok(&clone, &["commit", "-q", "-m", "a clone"]);
    ok(&clone, &[
        "worktree",
        "add",
        "-q",
        "-b",
        "work",
        tree.to_str().unwrap(),
    ]);

    report("clone", &clone);
    report("tree", &tree);

    // Trees cut by other routes: a worktree on no branch, a worktree that
    // checks out only the root's files, and a clone of the clone made from
    // its directory, which shares its objects and has a git directory of its
    // own.
    let detached = base.join("detached");
    ok(&clone, &[
        "worktree",
        "add",
        "-q",
        "--detach",
        detached.to_str().unwrap(),
    ]);
    report("detached", &detached);
    let sparse = base.join("sparse");
    ok(&clone, &[
        "worktree",
        "add",
        "-q",
        "-b",
        "sparse",
        sparse.to_str().unwrap(),
    ]);
    ok(&sparse, &[
        "sparse-checkout",
        "set",
        "--no-cone",
        "/.gitignore",
    ]);
    println!(
        "sparse: tracked .claude/settings.json in the working tree once sparse: {}",
        sparse.join(".claude/settings.json").exists()
    );
    report("sparse", &sparse);
    let copy = base.join("copy");
    ok(&base, &[
        "clone",
        "-q",
        "--shared",
        clone.to_str().unwrap(),
        copy.to_str().unwrap(),
    ]);
    report("copy", &copy);

    // A file under an ignored pattern that is tracked all the same.
    put(&clone, ".claude/agents/tracked.md", "kept\n");
    ok(&clone, &["add", "--force", ".claude/agents/tracked.md"]);
    ok(&clone, &[
        "commit",
        "-q",
        "-m",
        "a tracked file under an ignored pattern",
    ]);
    let (code, _) = git(&clone, &["check-ignore", "-q", ".claude/agents/tracked.md"]);
    println!("clone: check-ignore of a tracked file under an ignored pattern: exit {code}");
    let (code, _) = git(&clone, &[
        "check-ignore",
        "-q",
        "--no-index",
        ".claude/agents/tracked.md",
    ]);
    println!("clone: the same with --no-index: exit {code}");

    // Where the worktree's own exclude file lies, and what a line there does.
    let exclude = PathBuf::from(ok(&tree, &[
        "rev-parse",
        "--path-format=absolute",
        "--git-path",
        "info/exclude",
    ]));
    let common = PathBuf::from(ok(&tree, &[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ]));
    println!(
        "tree: info/exclude is {}, under the common git dir: {}",
        exclude.display(),
        exclude.starts_with(&common)
    );
    std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    std::fs::write(&exclude, "/.claude/hooks/\n").unwrap();
    for (name, root) in [
        ("clone", &clone),
        ("tree", &tree),
        ("detached", &detached),
        ("sparse", &sparse),
        ("copy", &copy),
    ] {
        let status = ok(root, &["status", "--porcelain", "--untracked-files=all"]);
        println!("{name}: status with a line in that exclude file: {status:?}");
    }
}
