//! Whether a release attaches the files it built, and what a run says of them.

use std::num::NonZeroU64;

use anyhow::{Context, Result};
use homma_api::ReleaseConfig;
use homma_core::release::built_build::BuiltFile;
use homma_core::release::built_rows::{self, Row};
use homma_core::release::resume::Finished;
use homma_core::release::run::Released;

/// What the workspace's `[release]` table declares, read once: whether a release attaches,
/// `attach = true`, off where the table is absent, and the bound of a forge release's body in
/// bytes, `body_max_bytes`, its default where the table is absent. An error where the table does
/// not read.
pub(super) fn declared(release: Option<&toml::Value>) -> Result<(bool, NonZeroU64)> {
    let table: ReleaseConfig = match release {
        Some(v) => v.clone().try_into().context("reading `[release]`")?,
        None => ReleaseConfig::default(),
    };
    Ok((table.attach, table.body_max_bytes))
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

/// What a run that finished a release its tag began says of it: the forge release, each file it
/// attached, found on the release already or left off with why, each package it published and the
/// badges, and last the rows the tag holds, those with no `url` among them.
pub(super) fn finished_lines(done: &Finished) -> Vec<String> {
    let tag = &done.tag;
    let mut out = vec![format!(
        "finished `{tag}` at {}: {} of {}",
        &done.tag_sha[.. 7],
        done.plan.name(),
        done.plan.tags().join(", ")
    )];
    out.push(if done.made_release {
        format!("made the forge release of `{tag}`")
    } else {
        format!("the forge release of `{tag}` was there")
    });
    out.extend(
        done.attached
            .iter()
            .map(|n| format!("attached `{n}` to the release of `{tag}`")),
    );
    out.extend(
        done.held
            .iter()
            .map(|n| format!("the release of `{tag}` held `{n}` already")),
    );
    out.extend(
        done.left_off
            .iter()
            .map(|l| format!("left off `{}`: {}", l.name, l.why)),
    );
    out.extend(
        done.published
            .iter()
            .map(|(r, n, v)| format!("published {n} {v} to {r}")),
    );
    out.push(format!("wrote the badges at {}", &done.badges_sha[.. 7]));
    out.extend(built_rows::text(&done.rows).lines().map(str::to_string));
    out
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
