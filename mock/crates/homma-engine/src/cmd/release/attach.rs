//! Whether a release attaches the files it built, and what a run says of them.

use anyhow::{Context, Result};
use homma_api::ReleaseConfig;
use homma_core::release::built_build::BuiltFile;
use homma_core::release::run::Released;

/// Whether the workspace declares that a release attaches, `[release] attach = true`: off
/// where the table is absent, and an error where the table does not read.
pub(super) fn declared(release: Option<&toml::Value>) -> Result<bool> {
    let table: ReleaseConfig = match release {
        Some(v) => v.clone().try_into().context("reading `[release]`")?,
        None => ReleaseConfig::default(),
    };
    Ok(table.attach)
}

/// Whether this run attaches: the workspace declares it and `--no-attach` was not given.
pub(super) fn attaches(declared: bool, no_attach: bool) -> bool {
    declared && !no_attach
}

/// What a run says of the files it built: where it kept them, whether it attached them or why it
/// attached nothing, and the rows last. Nothing where no file was declared.
pub(super) fn lines(done: &Released, declared: bool, no_attach: bool) -> Vec<String> {
    said(
        &done.built,
        done.attached,
        &done.plan.tag,
        &done.rows,
        declared,
        no_attach,
    )
}

/// The lines for the kept files `built`, whether the run `attached` them to the release of `tag`,
/// and its `rows`.
fn said(
    built: &[BuiltFile],
    attached: bool,
    tag: &str,
    rows: &str,
    declared: bool,
    no_attach: bool,
) -> Vec<String> {
    if built.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for f in built {
        out.push(format!(
            "built `{}` {}, kept at {}",
            f.name,
            f.sha256,
            f.kept.display()
        ));
    }
    out.push(if attached {
        format!("attached {} file(s) to the release of `{tag}`", built.len())
    } else if no_attach && declared {
        "attached nothing: `--no-attach` was given".to_string()
    } else {
        "attached nothing: the workspace declares no `[release] attach = true`".to_string()
    });
    out.push(rows.trim_end().to_string());
    out
}

#[cfg(test)]
#[path = "attach_tests.rs"]
mod tests;
