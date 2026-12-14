//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The steps of a start in a fixture: rows, two seats of one content repository, and the verbs
//! that answer from the record, `plan`, `wait`, `show` and `held`.

use std::path::Path;

use super::seats::run_git;
use super::start::{TABLE, content, run};
use super::surface::edit;

/// The variable the fixture's `[session] role_var` names.
pub const ROLE: &str = "FIXTURE_START_ROLE";

/// A step row: its id and its text, `run` the program and its arguments, `fields` written after.
pub fn step(id: &str, run: &[&str], fields: &str) -> (String, String) {
    let argv: Vec<String> = run.iter().map(|a| format!("{a:?}")).collect();
    let row = format!(
        "[[start_step]]\nid = \"{id}\"\ndescription = \"d\"\nrun = [{}]\n{fields}\n",
        argv.join(", ")
    );
    (id.to_string(), row)
}

/// A check row: its id and its text, `check` the program and its arguments, no `run`, `fields`
/// written after.
pub fn check_row(id: &str, check: &[&str], fields: &str) -> (String, String) {
    let argv: Vec<String> = check.iter().map(|a| format!("{a:?}")).collect();
    let row = format!(
        "[[start_step]]\nid = \"{id}\"\ndescription = \"d\"\ncheck = [{}]\n{fields}\n",
        argv.join(", ")
    );
    (id.to_string(), row)
}

/// A step that writes its own id on a line of `ran` under the root, and so shows it ran.
pub fn marks(id: &str, fields: &str) -> (String, String) {
    step(id, &["sh", "-c", &format!("echo {id} >> ran")], fields)
}

/// The fixture, under `table`, whose seat `builder_seat` runs the steps `own` and whose seat
/// `reviewer_seat`, bound by the role `reviewer`, runs the steps `other`. The role `builder` is
/// the key's and the variable [`ROLE`] overrides it.
pub fn with_steps(
    table: &str,
    own: &[(String, String)],
    other: &[(String, String)],
) -> tempfile::TempDir {
    let list = |rows: &[(String, String)]| {
        let ids: Vec<String> = rows.iter().map(|(id, _)| format!("\"{id}\"")).collect();
        ids.join(", ")
    };
    let rows: String = own
        .iter()
        .chain(other)
        .map(|(_, row)| row.as_str())
        .collect();
    let rows = format!(
        "{rows}\n[[seat_class]]\nid = \"launching\"\ndescription = \"d\"\nsteps = [{}]\n\n\
         [[seat_class]]\nid = \"reviewing\"\ndescription = \"d\"\nsteps = [{}]\n\n[[seat]]\nid = \
         \"reviewer_seat\"\ndescription = \"d\"\nclasses = [\"reading\", \"reviewing\"]\n\n\
         [[role]]\nid = \"reviewer\"\ndescription = \"d\"\nseat = \"reviewer_seat\"\n",
        list(own),
        list(other)
    );
    let d = content(table, &rows);
    edit(
        d.path(),
        "registry/classes.toml",
        "classes = [\"building\", \"reading\"]",
        "classes = [\"building\", \"reading\", \"launching\"]",
    );
    edit(
        d.path(),
        "homma.toml",
        "role = \"builder\"\n",
        &format!("role = \"builder\"\nrole_var = \"{ROLE}\"\n"),
    );
    run_git(d.path(), &["commit", "-qam", "the steps"]);
    d
}

/// The fixture under the plain table with the steps `own` and none for the other seat.
pub fn with_own(own: &[(String, String)]) -> tempfile::TempDir {
    with_steps(TABLE, own, &[])
}

/// What a program of a step wrote on its lines of `ran`, in order.
pub fn ran(root: &Path) -> Vec<String> {
    std::fs::read_to_string(root.join("ran"))
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

/// `homma start <verb>` over `root`, its input holding nothing.
pub fn verb(root: &Path, args: &[&str]) -> std::process::Output {
    run(root, args, "", &[])
}

/// `homma start wait`, which blocks until the steps end.
pub fn wait(root: &Path) -> std::process::Output {
    verb(root, &["wait"])
}

/// `homma start held`.
pub fn held(root: &Path) -> std::process::Output {
    verb(root, &["held"])
}

/// `homma start show`.
pub fn show(root: &Path) -> std::process::Output {
    verb(root, &["show"])
}

/// `homma start plan` with a name or with none.
pub fn plan(root: &Path, name: Option<&str>) -> std::process::Output {
    let mut args = vec!["plan"];
    args.extend(name);
    verb(root, &args)
}

/// The ids a `plan` printed, one a line.
pub fn planned(out: &std::process::Output) -> Vec<String> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

/// The outcome the record holds for the step `id`, and its kept lines.
pub fn outcome(root: &Path, id: &str) -> Option<(String, Vec<String>)> {
    let record = super::start::record(root)?;
    let steps = record.get("steps")?.as_array()?;
    let step = steps
        .iter()
        .find(|s| s.get("id").and_then(|i| i.as_str()) == Some(id))?;
    let kept = step
        .get("kept")
        .and_then(|k| k.as_array())
        .map(|k| {
            k.iter()
                .filter_map(|l| l.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Some((step.get("outcome")?.as_str()?.to_string(), kept))
}

/// The ids of the steps the record names, in its order.
pub fn named(root: &Path) -> Vec<String> {
    super::start::record(root)
        .and_then(|r| r.get("steps").and_then(|s| s.as_array().cloned()))
        .map(|s| {
            s.iter()
                .filter_map(|s| s.get("id").and_then(|i| i.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// The file of the step `id`'s output as `homma start show` names it, none where it names none.
pub fn step_file(root: &Path, id: &str) -> Option<std::path::PathBuf> {
    let shown = show(root);
    let opening = format!("# the file of the step `{id}`: ");
    String::from_utf8_lossy(&shown.stdout)
        .lines()
        .find_map(|l| l.strip_prefix(&opening).map(std::path::PathBuf::from))
}

/// What the file of the step `id`'s output holds, empty where there is no file.
pub fn step_output(root: &Path, id: &str) -> String {
    step_file(root, id)
        .and_then(|f| std::fs::read_to_string(f).ok())
        .unwrap_or_default()
}

/// Polls `done` every twentieth of a second until it holds, for at most `secs` seconds, and says
/// whether it held: the bound of a test that waits on another process.
pub fn within(secs: u64, mut done: impl FnMut() -> bool) -> bool {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < until {
        if done() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    done()
}

/// A step that waits for a file `go` under the root to appear, then ends, and a start that has
/// returned leaves it running.
pub fn waits_for_go(id: &str, fields: &str) -> (String, String) {
    step(
        id,
        &[
            "sh",
            "-c",
            "until [ -e go ] || [ ! -e .git/HEAD ]; do sleep 0.02; done; echo go >> ran",
        ],
        fields,
    )
}
