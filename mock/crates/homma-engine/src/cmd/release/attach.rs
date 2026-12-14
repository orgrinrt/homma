//! Whether a release attaches the files it built, and what a run says of them.

use anyhow::{Context, Result};
use homma_api::ReleaseConfig;
use homma_core::release::built_build::BuiltFile;
use homma_core::release::built_rows::{self, Row};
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

/// What a run says of the files it built: where it kept those it did not attach, and whether it
/// attached them or why it attached nothing, and last the rows of the files as the tag's message
/// holds them. Nothing where no file was declared.
pub(super) fn lines(done: &Released, declared: bool, no_attach: bool) -> Vec<String> {
    said(
        &done.built,
        done.attached,
        &done.plan.tag,
        declared,
        no_attach,
        &done.rows,
    )
}

/// The lines for the built files `built`, kept where the run did not `attach` them to the release
/// of `tag`, and then the lines of their `rows`.
fn said(
    built: &[BuiltFile],
    attached: bool,
    tag: &str,
    declared: bool,
    no_attach: bool,
    rows: &[Row],
) -> Vec<String> {
    if built.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for f in built {
        // an attached file's copy is taken away, so only a file not attached is kept
        let kept = if attached { String::new() } else { format!(", kept at {}", f.kept.display()) };
        out.push(format!("built `{}` {}{kept}", f.name, f.sha256));
    }
    out.push(if attached {
        format!("attached {} file(s) to the release of `{tag}`", built.len())
    } else if no_attach && declared {
        "attached nothing: `--no-attach` was given".to_string()
    } else {
        "attached nothing: the workspace declares no `[release] attach = true`".to_string()
    });
    out.extend(built_rows::text(rows).lines().map(str::to_string));
    out
}

#[cfg(test)]
#[path = "attach_tests.rs"]
mod tests;
