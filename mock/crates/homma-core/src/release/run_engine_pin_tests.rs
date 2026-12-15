//! The verb that moves an engine pin, over the remote a whole release leaves behind: the rows it
//! copies out of the tag are the rows the release wrote, and it builds nothing. The release runs
//! through the recorder of builds, as in `run_built_tests`.

use renki_config::{StackedBuilt, Walk};

use super::*;
use crate::engine_pin::{self, Asked};

/// The run's declaration, its file keyed by the key a repository that pins this tool reads its
/// rows under, the run attaching.
fn pinned() -> Run {
    let mut r = Run::on(
        declaring(&MANIFEST.replace("eng_built", "homma_built")),
        Calls::new(),
    );
    r.attach = true;
    r
}

/// What the launcher library reads of the rows of the manifest at `path`: target, commit, address
/// and digest, in the walk's order.
fn read(path: &Path) -> Vec<(String, String, String, String)> {
    renki::with_manifest(path, |stack| {
        let mut walk = StackedBuilt::new(stack, "homma_built");
        let mut rows = Vec::new();
        while let Some(step) = walk.step().map_or(None, Some) {
            let (_, target, row) = Result::from(step).map_err(|e| e.to_string())?;
            rows.push((
                target.to_string(),
                row.rev().to_string(),
                row.url().to_string(),
                row.sha256().to_string(),
            ));
        }
        Ok(rows)
    })
    .unwrap()
}

#[test]
fn the_rows_copied_from_the_tag_are_the_rows_the_release_wrote_and_nothing_is_built() {
    // Mutation: a row copied with another commit, address or digest than the writer's, a row
    // dropped, or a build started by the verb fails here.
    let r = pinned();
    let done = r.release().unwrap();
    assert_eq!(done.rows.len(), 1);
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("homma.toml");
    std::fs::write(&manifest, "homma_tag = \"v0.1.0\"\n").unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let url = format!("file://{}", r.f.origin().display());
    let calls_before = r.calls.log.borrow().len();
    assert!(calls_before > 0, "the release built through the recorder");
    let moved = engine_pin::run(&Asked {
        manifest: &manifest,
        release:  Some("v0.1.1"),
        url:      Some(&url),
        scratch:  scratch.path(),
    })
    .unwrap();
    assert!(moved.said.unwrap().ends_with("rows for x86_64-test"));
    let written = read(&manifest);
    let wrote = &done.rows[0];
    assert_eq!(written, [(
        wrote.target().to_owned(),
        wrote.rev().to_owned(),
        wrote.url().unwrap().to_owned(),
        wrote.sha256().to_owned()
    )]);
    assert_eq!(wrote.rev(), done.tag_sha);
    assert_eq!(
        r.calls.log.borrow().len(),
        calls_before,
        "the verb started no build"
    );
    assert!(std::fs::read_dir(scratch.path()).unwrap().next().is_none());
}
