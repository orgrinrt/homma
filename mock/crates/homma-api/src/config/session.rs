//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[session]`: how a session is told apart, and the role a start binds.

use serde::{Deserialize, Serialize};

use crate::session::RoleName;

/// The variable a cloud session is marked by until a manifest names its own.
///
/// FIXME(homma_live_defaults_still_name_its_workspace_maintainer_and): the
/// value homma has always read, kept until every manifest that relies on it sets
/// `[session] cloud_var`; then it becomes neutral.
const DEFAULT_CLOUD_VAR: &str = "CLAUSE_CLOUD";

/// `[session]`: how a session is told apart, and the role a start binds.
///
/// A key it does not know is refused; no key says where registry rows lie,
/// since they lie where the registry reads them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SessionConfig {
    /// The environment variable that is `1` in a cloud session.
    pub cloud_var: String,
    /// The role a start binds, a role row's id; its value usually lies in a
    /// clone's local overlay.
    pub role:      Option<RoleName>,
    /// The environment variable whose value, where it is set, is the role in
    /// the key's place. No default: unset, no variable is read. A start refuses
    /// it where it is set and empty.
    pub role_var:  Option<String>,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            cloud_var: DEFAULT_CLOUD_VAR.to_string(),
            role:      None,
            role_var:  None,
        }
    }
}
