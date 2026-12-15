//! What the workspace's `[release]` table declares.

use std::num::NonZeroU64;

use anyhow::{Context, Result};
use homma_api::ReleaseConfig;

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

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
