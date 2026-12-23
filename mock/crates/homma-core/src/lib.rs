//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma-core`: workspace management for multi-repo Rust workspaces.
//!
//! The crate is the engine layer beneath the `homma` CLI. It parses
//! `homma.toml` and exposes typed config and forge-profile shapes. The
//! `mockspace-config` and `mockspace-template` crates are re-exported for
//! consumers that want to invoke mockspace's template engine over their
//! own template context; homma no longer ships a built-in bridge from its
//! workspace config to mockspace's canonical config since the v2 schema
//! split the render-context concern from the config-schema concern (see
//! mockspace spec §47).

pub mod change;
pub mod config;
#[cfg(unix)]
pub mod engine_behind;
#[cfg(unix)]
pub mod engine_pin;
pub mod forge;
pub mod hooks;
pub mod inherit;
pub mod inject;
pub mod layers;
pub mod local;
pub mod migrate;
pub mod milestone;
pub mod release;
pub mod repo;
pub mod resolve;
pub mod save;
pub mod scope;
pub mod swap;
pub mod testing;

pub use config::{
    Config,
    ConfigError,
    Defaults,
    ForgeConfig,
    ForgeKind,
    RegistryConfig,
    RepoConfig,
    WorkspaceConfig,
};
pub use forge::{
    CreateRepoSpec,
    Forge,
    ForgeError,
    ForgejoClient,
    GitHubClient,
    RepoMetadata,
    Visibility,
};
pub use inject::{Inject, Injected, StatusConfig};
pub use mockspace_config as mockspace;
pub use mockspace_template as template;
pub use repo::{Branch, GixRepo, MirrorOpts, Remote, RepoError, RepoOps, Status, TrackingStatus};
