//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What `homma repo config check` tells a shell, through the built binary.
//!
//! The commit gate runs that command and decides from its exit code alone, so
//! the code is the whole interface between the two. Every piece of it was
//! covered and the thing they compose to was not: a wrong `Ok` in the dispatch
//! arm would leave every other test green while the gate allowed every commit
//! in a workspace missing every config.
//!
//! So these assert the code rather than the wording. The wording is what a
//! person reads and is asserted where it is built; this is what the gate reads.

use std::path::{Path, PathBuf};

use assert_cmd::Command;

fn bin() -> Command {
    Command::cargo_bin("homma-engine").expect("binary built")
}

const DENY: &str = "[bans]\nmultiple-versions = \"deny\"\n";

/// The rows of the ecosystems the fixtures name.
const ROWS: &str = "[rust]\nhas = [\"Cargo.toml\"]\n";

/// A workspace with one Rust member and the shared configs laid out under
/// `tag_dir`, which is empty for the untagged case.
///
/// The member is a real repository because that is what makes it a member:
/// homma finds members by looking for repositories under the root rather than
/// by reading a list, so a plain directory is not one and the command
/// correctly says there is no such member.
fn workspace(tag_dir: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let ws = dir.path().to_path_buf();
    let configs = if tag_dir.is_empty() {
        ws.join(".shared").join("configs")
    } else {
        ws.join(".shared").join("configs").join(tag_dir)
    };
    std::fs::create_dir_all(&configs).unwrap();
    std::fs::write(configs.join("deny.toml"), DENY).unwrap();
    std::fs::write(
        ws.join(".shared").join("configs").join("ecosystems.toml"),
        ROWS,
    )
    .unwrap();
    // The `[workspace]` table is required, whatever the real manifest's own
    // comment says about `content_repo` being the only key homma needs. Without
    // it the parse fails, reported at line 1 column 1 rather than at the table
    // that is missing.
    std::fs::write(
        ws.join("homma.toml"),
        "content_repo = \"git@example.invalid:woodland/glade-root.git\"\n\n[workspace]\nname = \
         \"t\"\n",
    )
    .unwrap();

    let repo = ws.join("acre");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("Cargo.toml"), "[package]\nname = \"acre\"\n").unwrap();
    git_init(&repo);
    (dir, ws)
}

fn git_init(at: &Path) {
    let ok = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(at)
        .status()
        .expect("git would not start");
    assert!(ok.success(), "git init failed in {}", at.display());
}

/// Run `repo config <verb>` for `acre` and return the exit code plus stdout.
///
/// The code, not `success()`. A boolean cannot tell `1` from `2`, and those are
/// two different things the gate does two different things about, so a helper
/// returning one leaves the whole split unpinned while reading as though the
/// file asserts it.
///
/// `None` is a signal death. Nothing here kills the child, so it never arrives,
/// and an arm asserting against it fails rather than passing on an absence.
fn run(ws: &Path, verb: &str) -> (Option<i32>, String) {
    let out = bin()
        .args(["--dir", ws.to_str().unwrap(), "repo", "config", verb, "--repo", "acre"])
        .output()
        .expect("the binary runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn a_repo_missing_a_required_config_exits_one() {
    let (_dir, ws) = workspace("rust_required");
    let (code, text) = run(&ws, "check");
    assert_eq!(
        code,
        Some(1),
        "the check ran and found the repo owing a config, which is exit 1 and \
         nothing else: zero would let the commit through, and two would tell the \
         gate the check never ran: {text}"
    );
    // The refusal a person sees has to say which repo and which config, or the
    // gate quotes an empty reason and stops them with no way to act.
    assert!(text.contains("acre"), "{text}");
    assert!(text.contains("deny.toml"), "{text}");
}

#[test]
fn a_workspace_whose_configs_are_in_order_exits_zero() {
    // The control. Without it the case above would pass against a command that
    // exits non-zero unconditionally, which would refuse every commit in every
    // repo and look exactly like the gate working.
    let (_dir, ws) = workspace("rust_required");
    std::fs::write(ws.join("acre").join("deny.toml"), DENY).unwrap();
    let (code, text) = run(&ws, "check");
    assert_eq!(code, Some(0), "a repo owing nothing was refused: {text}");
}

#[test]
fn a_manifest_that_does_not_parse_exits_two_rather_than_one() {
    // The arm the split exists for. A workspace manifest that does not parse is
    // the commonest way this command cannot run at all, and it is nothing the
    // repo being committed to can fix. One would put it in the same bucket as a
    // repo owing a config, and the gate would answer by naming
    // `homma repo config init`, which reads the same manifest through the same
    // function and fails identically.
    let (_dir, ws) = workspace("rust_required");
    // No `[workspace]` table, which is what the previous round found the parse
    // refusing, reported at line 1 column 1 rather than at the missing table.
    std::fs::write(
        ws.join("homma.toml"),
        "content_repo = \"git@example.invalid:woodland/glade-root.git\"\n",
    )
    .unwrap();
    let (code, text) = run(&ws, "check");
    assert_eq!(
        code,
        Some(2),
        "a command that could not run reported itself as one that ran and found \
         something, so the gate blames a repo for a fault in the workspace: {text}"
    );
}

/// The manifest of [`workspace`] with `rows` after its tables, and `local` beside it where given.
#[cfg(unix)]
fn with_built_rows(ws: &Path, rows: &str, local: Option<&str>) {
    let base = std::fs::read_to_string(ws.join("homma.toml")).unwrap();
    std::fs::write(ws.join("homma.toml"), format!("{base}{rows}")).unwrap();
    if let Some(local) = local {
        std::fs::write(ws.join("homma.local.toml"), local).unwrap();
    }
}

#[cfg(unix)]
const BUILT_ROW: &str = "[homma_built.x86_64-unknown-linux-gnu]\nrev = \
                         \"0123456789abcdef0123456789abcdef01234567\"\nurl = \
                         \"https://example.invalid/homma\"\nsha256 = \
                         \"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\"\n";

#[cfg(unix)]
#[test]
fn a_manifest_with_a_row_the_launcher_refuses_exits_two_and_names_the_key() {
    // The gate loads the manifest as every verb does, so a row the launcher would refuse is a
    // manifest the check cannot run on, which is not a repo owing a config.
    let (_dir, ws) = workspace("rust_required");
    std::fs::write(ws.join("acre").join("deny.toml"), DENY).unwrap();
    let short = BUILT_ROW.replace("0123456789abcdef0123456789abcdef01234567", "abc1234");
    with_built_rows(&ws, &short, None);
    let out = bin()
        .args(["--dir", ws.to_str().unwrap(), "repo", "config", "check", "--repo", "acre"])
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(
        said.contains("homma_built.x86_64-unknown-linux-gnu.rev"),
        "{said}"
    );
}

#[cfg(unix)]
#[test]
fn a_file_row_exits_two_in_the_manifest_and_zero_in_the_local_file() {
    let file_row = BUILT_ROW.replace("https://example.invalid/homma", "file:///opt/homma/engine");
    let (_dir, ws) = workspace("rust_required");
    std::fs::write(ws.join("acre").join("deny.toml"), DENY).unwrap();
    with_built_rows(&ws, &file_row, None);
    let (code, text) = run(&ws, "check");
    assert_eq!(
        code,
        Some(2),
        "a file: row of the committed manifest was let through: {text}"
    );

    // the same row in the local file, which the untracked words name, and the manifest's own https
    // row of the target: nothing the launcher refuses
    let (_dir, ws) = workspace("rust_required");
    std::fs::write(ws.join("acre").join("deny.toml"), DENY).unwrap();
    with_built_rows(&ws, BUILT_ROW, Some(&file_row));
    let (code, text) = run(&ws, "check");
    assert_eq!(
        code,
        Some(0),
        "rows the launcher accepts stopped the check: {text}"
    );
}

#[test]
fn init_places_it_and_the_check_then_passes() {
    let (_dir, ws) = workspace("rust_required");
    let (code, text) = run(&ws, "init");
    assert_eq!(code, Some(0), "placing what was missing failed: {text}");

    // Read back rather than trusting the report: a placement stage that
    // reported success and wrote nothing would satisfy an assertion about its
    // own output, which is the exact shape of a fail-open.
    let placed = ws.join("acre").join("deny.toml");
    assert_eq!(
        std::fs::read_to_string(&placed).expect("the config was placed"),
        DENY,
        "the placed file is not the shared copy"
    );

    let (code, text) = run(&ws, "check");
    assert_eq!(
        code,
        Some(0),
        "the check still refuses after the config was placed: {text}"
    );
}

#[test]
fn an_untagged_template_does_not_block() {
    // The state a workspace is in before its templates move into tag
    // directories, and the reason this can land on its own. An untagged
    // template is a fault in the shared directory rather than in any repo, so
    // blocking would refuse every commit everywhere for something no repo can
    // fix.
    let (_dir, ws) = workspace("");
    let (code, text) = run(&ws, "check");
    assert_eq!(
        code,
        Some(0),
        "an untagged template stopped a commit: {text}"
    );
    // Reported rather than passed over, because somebody still has to place it.
    assert!(text.contains("deny.toml"), "{text}");
}

/// What git answers in the member to `args`.
fn git(ws: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(ws.join("acre"))
        .output()
        .expect("git would not start");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The findings of `repo config <verb> --output json` for `acre`.
fn findings(ws: &Path, verb: &str) -> serde_json::Value {
    let out = bin()
        .args(["--dir", ws.to_str().unwrap(), "--output", "json"])
        .args(["repo", "config", verb, "--repo", "acre"])
        .output()
        .expect("the binary runs");
    let mut doc: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
    doc["repos"][0]["findings"].take()
}

#[test]
fn a_finding_is_read_by_its_fields_and_carries_the_line_beside() {
    // Mutation: a field left inside the sentence, so a caller matches words.
    let (_dir, ws) = workspace("rust_required");
    assert_eq!(
        findings(&ws, "check"),
        serde_json::json!([{
            "kind": "missing",
            "file": "deny.toml",
            "ecosystem": "rust",
            "severity": "required",
            "says": "deny.toml is missing, and is required here",
        }])
    );
    std::fs::write(ws.join("acre").join("deny.toml"), "another\n").unwrap();
    let differs = findings(&ws, "check");
    assert_eq!(differs[0]["kind"], "differs");
    assert_eq!(differs[0]["ecosystem"], "rust");
    assert!(
        differs[0].get("severity").is_none(),
        "a copy that is there was given the severity of a missing one: {differs}"
    );
    std::fs::write(ws.join("acre").join("deny.toml"), DENY).unwrap();
    assert_eq!(findings(&ws, "check"), serde_json::json!([]));
}

#[test]
fn what_init_places_is_staged_and_nothing_else_is() {
    // Mutation: the stage left out, or made of the whole tree.
    let (_dir, ws) = workspace("rust_required");
    std::fs::write(ws.join("acre").join("notes.md"), "mine\n").unwrap();
    assert_eq!(findings(&ws, "init")[0]["kind"], "placed");
    let staged = git(&ws, &["diff", "--cached", "--name-only"]);
    assert_eq!(staged, "deny.toml\n");
    let untracked = git(&ws, &["ls-files", "--others", "--exclude-standard"]);
    assert_eq!(untracked, "Cargo.toml\nnotes.md\n");
}

#[test]
fn a_config_the_repo_ignores_is_placed_and_not_staged() {
    // Mutation: the stage asked of git without asking what it ignores, which
    // git refuses.
    let (_dir, ws) = workspace("rust_required");
    std::fs::write(ws.join("acre").join(".gitignore"), "/deny.toml\n").unwrap();
    assert_eq!(findings(&ws, "init")[0]["kind"], "placed");
    assert!(ws.join("acre").join("deny.toml").is_file());
    assert_eq!(git(&ws, &["diff", "--cached", "--name-only"]), "");
}

#[test]
fn a_config_placed_and_not_staged_says_so_and_what_git_said() {
    // Mutation: the refusal of git dropped, which reads as staged.
    let (_dir, ws) = workspace("rust_required");
    std::fs::write(ws.join("acre").join(".git").join("index.lock"), "").unwrap();
    let found = findings(&ws, "init");
    assert_eq!(found[0]["kind"], "unstaged", "{found}");
    let says = found[0]["says"].as_str().unwrap();
    assert!(says.contains("index.lock"), "{says}");
    assert!(ws.join("acre").join("deny.toml").is_file(), "it was placed");
    // The next run finds the file there and matching and has nothing to say, so
    // this one's exit is what tells a caller that it is in no commit.
    std::fs::remove_file(ws.join("acre").join("deny.toml")).unwrap();
    let (code, text) = run(&ws, "init");
    assert_eq!(code, Some(1), "{text}");
}

#[test]
fn a_config_that_could_not_be_placed_exits_one() {
    let (_dir, ws) = workspace("rust_required");
    std::fs::create_dir(ws.join("acre").join("deny.toml")).unwrap();
    let (code, text) = run(&ws, "init");
    assert!(text.contains("could not place deny.toml"), "{text}");
    assert_eq!(code, Some(1), "{text}");
}

#[test]
fn a_member_with_no_repository_of_its_own_gets_the_file_and_no_index_does() {
    // Mutation: the stage made in whichever repository the directory lies in,
    // which is the workspace's own where the member's git directory is no
    // repository.
    let (_dir, ws) = workspace("rust_required");
    let git_dir = ws.join("acre").join(".git");
    std::fs::remove_dir_all(&git_dir).unwrap();
    std::fs::create_dir(&git_dir).unwrap();
    assert_eq!(findings(&ws, "init")[0]["kind"], "placed");
    let placed = ws.join("acre").join("deny.toml");
    assert!(placed.is_file());

    std::fs::remove_file(&placed).unwrap();
    git_init(&ws);
    assert_eq!(findings(&ws, "init")[0]["kind"], "placed");
    assert!(placed.is_file());
    let out = std::process::Command::new("git")
        .args(["diff", "--cached", "--name-only"])
        .current_dir(&ws)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "", "{out:?}");
}

#[cfg(unix)]
#[test]
fn a_member_that_could_not_be_compared_is_a_finding_with_no_file_and_exits_one() {
    // Mutation: the refusal of a whole member passed over by the exit, so a
    // caller told to run this hears that it worked.
    let (dir, ws) = workspace("rust_required");
    let outside = tempfile::tempdir().unwrap();
    let away = outside.path().join("acre");
    std::fs::rename(ws.join("acre"), &away).unwrap();
    std::os::unix::fs::symlink(&away, ws.join("acre")).unwrap();
    let found = findings(&ws, "init");
    assert_eq!(found[0]["kind"], "not_compared", "{found}");
    assert!(found[0].get("file").is_none(), "{found}");
    let says = found[0]["says"].as_str().unwrap();
    assert!(says.starts_with("not compared: "), "{says}");
    assert!(!away.join("deny.toml").exists(), "it was placed outside");
    let (code, text) = run(&ws, "init");
    assert_eq!(code, Some(1), "{text}");
    drop(dir);
}
