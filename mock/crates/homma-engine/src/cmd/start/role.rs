//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where the role of a start comes from beyond the option, the variable and the key: what names a
//! role of those three, and how a role found elsewhere is defined.

use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;

use crate::cmd::{Outcome, local, seat};

/// What the key and the variable name, the variable over the key.
pub(crate) enum Named {
    /// Neither names a role: a start looks further.
    None,
    /// The role the one of them that is set names.
    Role(String),
    /// The variable is set to nothing or to no text, which a bind refuses by its own line.
    Unreadable,
}

/// What the option, the variable and the key of `cfg` name, the option over the variable over the
/// key. A variable that is set and reads as no role is refused by the bind whether an option is
/// given or not, so it is named first.
pub(crate) fn named(cfg: &Config, option: Option<&str>) -> Named {
    let set = cfg.session.role_var.as_ref().and_then(std::env::var_os);
    let var = match set.as_ref().map(|v| v.to_str()) {
        Some(Some(role)) if !role.is_empty() => Some(role),
        Some(_) => return Named::Unreadable,
        None => None,
    };
    if let Some(role) = option.or(var) {
        return Named::Role(role.to_string());
    }
    cfg.session
        .role
        .as_ref()
        .map_or(Named::None, |r| Named::Role(r.as_str().to_string()))
}

/// The directory the manifest lies in, where the clone's own file lies.
pub(super) fn manifest_dir(manifest: &Path) -> &Path {
    manifest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

/// A role found in the start prompt or at a terminal defined locally: bound as a bind binds it
/// from the option, and, where the clone has its own file, written there as `[session] role`
/// through the writer `homma local set` uses so the next start finds it as the key; where it has
/// none, nothing is written and one line says how the role is kept.
///
/// What it answers with the outcome is the digest of the bytes the bind wrote into the binding
/// record, none where it wrote none.
///
/// # Errors
/// The clone's own file cannot be read or written.
pub(crate) fn define(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    role: &str,
) -> Result<(Outcome, Option<homma_org::agents::Digest>)> {
    let (bound, digest) = seat::bind_written(cfg, manifest, ws, Some(role))?;
    if !matches!(bound, Outcome::Ok) {
        return Ok((bound, digest));
    }
    let dir = manifest_dir(manifest);
    if homma_core::resolve::written(dir)?.is_some() {
        // The clone's own file is written only where git ignores it in the tree, asked as every
        // writer asks; where git does not, the role stays bound as the option for this start.
        if let Err(failure) = crate::cmd::ignored::require(dir, &[homma_core::local::LOCAL_FILE]) {
            if failure
                .downcast_ref::<crate::cmd::ignored::NotIgnored>()
                .is_none()
            {
                return Err(failure);
            }
            println!(
                "the role `{role}` is bound for this start only: the clone's own file is not \
                 ignored in this tree, so it is not written; keep the role with `homma local set \
                 session.role {role}` once an ignore file of the tree names it"
            );
            return Ok((Outcome::Ok, digest));
        }
        local::set(dir, "session.role", role)?;
    } else {
        println!(
            "the role `{role}` is bound for this start only: keep it with `homma local set \
             session.role {role}` once the clone has its own file"
        );
    }
    Ok((Outcome::Ok, digest))
}
