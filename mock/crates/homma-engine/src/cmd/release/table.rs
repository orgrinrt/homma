//! What the workspace's `[release]` table declares.

use anyhow::{Context, Result};
use homma_api::ReleaseConfig;

/// The workspace's `[release]` table, each key at its default where it or the table is absent.
/// An error where the table does not read.
pub(super) fn declared(release: Option<&toml::Value>) -> Result<ReleaseConfig> {
    match release {
        Some(v) => v.clone().try_into().context("reading `[release]`"),
        None => Ok(ReleaseConfig::default()),
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
