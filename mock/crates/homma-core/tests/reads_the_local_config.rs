//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! That `Git::identity` reads the clone's own configuration, never git's merged
//! view.
//!
//! The test needs a global configuration to exist, so that reporting one would
//! be observably wrong, and the only way to guarantee that on any machine is to
//! write one and point `GIT_CONFIG_GLOBAL` at it. Setting a variable is
//! process-wide: `homma_core::testing::global_config_paths` reads the same one,
//! and a test beside it would race with it. So the test sets it in a process of
//! its own, through the `OwnProcess` that `homma_fixture::own_process` gives it
//! there, as every test that writes its process's state does.

use homma_api::{AbsPath, CommitIdentity, Git};
use homma_core::repo::GixGit;

#[test]
fn the_clones_own_configuration_is_what_is_read() {
    let Some(own) = homma_fixture::own_process() else {
        return;
    };
    let d = tempfile::tempdir().unwrap();

    // A global identity that would be reported if the merged view were read.
    // Without this the assertion below says nothing: on a machine with no global
    // configuration, an implementation reading the merged view reports `None`
    // too, and the test passes green against the thing it exists to catch.
    let global = d.path().join("global.gitconfig");
    std::fs::write(
        &global,
        "[user]\n\tname = Global Person\n\temail = global@example.invalid\n",
    )
    .unwrap();
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe { own.set_var("GIT_CONFIG_GLOBAL", &global) };

    let repo = d.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let at = AbsPath::new(&repo).unwrap();
    let git = GixGit;
    git.init(&at).unwrap();

    assert_eq!(
        git.identity(&at).unwrap(),
        None,
        "a fresh clone configures no identity, whatever the global one says"
    );

    // Empty is not absent on disk, and it is not a value either.
    let cfg = repo.join(".git").join("config");
    let mut text = std::fs::read_to_string(&cfg).unwrap();
    text.push_str("[user]\n\tname = \n\temail = \n");
    std::fs::write(&cfg, text).unwrap();

    assert_eq!(
        git.identity(&at).unwrap(),
        None,
        "an empty configured value is not a value"
    );

    // And a real local one is read, so the assertions above are not passing
    // because the method always answers `None`.
    git.set_identity(
        &at,
        &CommitIdentity::same("Local Person", "local@example.invalid").unwrap(),
    )
    .unwrap();
    let got = git
        .identity(&at)
        .unwrap()
        .expect("a local identity is read");
    assert_eq!(got.author_email(), "local@example.invalid");
    assert_ne!(
        got.author_email(),
        "global@example.invalid",
        "the global one must never be what is reported"
    );
}
