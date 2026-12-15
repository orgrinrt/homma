//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! homma's roots outside any repository, one resolution for every kind of root `renki-dirs` names.
//!
//! A root of kind `K` is homma's own variable for it when that is set and not empty (`HOMMA_CACHE`,
//! `HOMMA_STATE`), else the XDG variable with `homma` under it, else the platform's directory under the
//! home directory. The table is `renki-dirs`'s; what is read here is the environment. The tools fetch
//! into the cache root, and the nudges keep their record in the state root for a workspace in no
//! repository.

use std::ffi::OsStr;
use std::path::PathBuf;

use notko::{Maybe, Outcome};
use renki_dirs::{DirKind, EnvName, Host, Namespace, Root, Short, Sources};

/// The namespace and the short name, which are the launcher's own.
const NAME: &str = "homma";

/// The root of kind `K` on this machine.
///
/// # Errors
///
/// When a variable holds something that is not text, or neither the XDG variable nor `HOME` is set.
pub fn root<K: DirKind>() -> Result<PathBuf, String> {
    let own = std::env::var_os(env_name::<K>()?);
    let xdg = std::env::var_os(K::XDG_VAR);
    let home = std::env::var_os("HOME");
    root_from::<K>(own.as_deref(), xdg.as_deref(), home.as_deref())
}

fn env_name<K: DirKind>() -> Result<String, String> {
    match Short::new(NAME) {
        Outcome::Ok(short) => Ok(EnvName::<K>::of(short).to_string()),
        Outcome::Err(e) => Err(format!("`{NAME}` is not a short name: {e:?}")),
    }
}

// FIXME(renki_hands_a_host_the_cache_root_its_launcher_resolves): for the cache, this copies renki
// 0.0.3's `pub(crate)` `cache_root` (its `cache.rs`, `root_of` and `root_from`), since the host half of
// renki's extension api resolves no cache of its own, and a change to renki's precedence is a change
// this must follow by hand. The upstream change that removes the copy is renki exposing the cache root to
// a host, or `extension::locate` taking the host's short name and namespace and resolving the cache
// itself. The state root is homma's alone and is not a copy.
/// [`root`] over the three values it reads, so it is testable without setting the environment.
///
/// # Errors
///
/// As [`root`].
pub fn root_from<K: DirKind>(
    own: Option<&OsStr>,
    xdg: Option<&OsStr>,
    home: Option<&OsStr>,
) -> Result<PathBuf, String> {
    fn text<'a>(name: &str, v: Option<&'a OsStr>) -> Result<Maybe<&'a str>, String> {
        match v {
            None => Ok(Maybe::Isnt),
            Some(s) => {
                s.to_str()
                    .map(Maybe::Is)
                    .ok_or_else(|| format!("{name} is set to something that is not text"))
            },
        }
    }
    let sources = Sources {
        own:  text(&env_name::<K>()?, own)?,
        xdg:  text(K::XDG_VAR, xdg)?,
        home: text("HOME", home)?,
    };
    let ns = match Namespace::new(NAME) {
        Outcome::Ok(ns) => ns,
        Outcome::Err(e) => return Err(format!("`{NAME}` is not a directory name: {e:?}")),
    };
    match Root::<K, Host>::resolve(ns, sources) {
        Outcome::Ok(root) => Ok(PathBuf::from(root.to_string())),
        Outcome::Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
#[path = "dirs_tests.rs"]
mod tests;
