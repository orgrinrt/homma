//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The pass over one repository, and which registrations count as homma's.

use super::*;

/// A `Root` over a test workspace, denying nothing that a test uses.
///
/// The real code path, not a variant of it: these go through
/// `Root::contain` exactly as production does, which is what makes the
/// containment they assert mean anything.
pub(crate) fn test_root(workspace: &Path) -> Root {
    Root::new(
        &homma_api::AbsPath::new(workspace).expect("a tempdir path is absolute"),
        homma_api::Denied::under_home(&homma_api::AbsPath::new("/nonexistent-home").unwrap()),
    )
    .expect("a tempdir is a legitimate root")
}

#[test]
fn matcher_detection_from_hook_body_directive() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("hook.sh");
    fs::write(
        &p,
        "#!/usr/bin/env bash\n# @matchers: Write, Edit\n# Some hook.\n",
    )
    .unwrap();
    let m = detect_matchers_from_hook_body(&p).unwrap();
    assert_eq!(m, vec!["Write".to_string(), "Edit".to_string()]);
}

#[test]
fn aggregate_repo_end_to_end_against_synthetic_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let workspace = dir.path();
    let repo_abs = workspace.join("acre");
    fs::create_dir_all(repo_abs.join(".claude/rules")).unwrap();
    fs::create_dir_all(repo_abs.join(".claude/hooks")).unwrap();

    // Stale aggregated rule from a prior homma version: must get
    // swept out on regen even though no new rule is being written.
    fs::create_dir_all(workspace.join(".claude/rules")).unwrap();
    fs::write(
        workspace.join(".claude/rules/acre--stale-rule.md"),
        "---\npaths:\n  - \"acre/**\"\n---\nLeftover.\n",
    )
    .unwrap();

    // Per-repo source rules still live in the repo; homma no longer
    // copies them. Verify by writing one and checking it does NOT
    // appear in the workspace .claude/rules/ post-aggregate.
    fs::write(
        repo_abs.join(".claude/rules/type-surface.md"),
        "---\npaths:\n  - \"crates/**/*.rs\"\n---\nBody.\n",
    )
    .unwrap();
    homma_fixture::script(
        &repo_abs.join(".claude/hooks/no-alloc.sh"),
        "#!/usr/bin/env bash\n# @matchers: Write, Edit\necho hi\n",
        0o755,
    );
    fs::write(
        repo_abs.join(".claude/settings.json"),
        r#"{"hooks":{"PreToolUse":[{"matcher":"Edit","hooks":[{"type":"command","command":".claude/hooks/no-alloc.sh"}]}]}}"#,
    )
    .unwrap();

    let mut settings = Vec::new();
    let a = aggregate_repo(&test_root(workspace), "acre", &repo_abs, &mut settings).unwrap();
    assert_eq!(a.hooks, 1);
    assert!(a.problems.is_empty(), "{:?}", a.problems);

    // Stale aggregated rule was cleaned.
    assert!(
        !workspace.join(".claude/rules/acre--stale-rule.md").exists(),
        "stale aggregated rule should have been cleaned by clean_stale"
    );
    // Repo-side rule was NOT propagated.
    assert!(
        !workspace
            .join(".claude/rules/acre--type-surface.md")
            .exists(),
        "homma no longer aggregates per-repo rules"
    );

    let hook = fs::read_to_string(workspace.join(".claude/hooks/acre--no-alloc.sh")).unwrap();
    assert!(hook.contains("REPO_REL='acre'"));
    assert!(hook.contains("ORIG_HOOK="));
    assert!(
        !hook.contains(workspace.to_str().unwrap()),
        "the wrapper baked the generating workspace's path"
    );

    assert_eq!(settings.len(), 1);
    assert_eq!(settings[0].event, "PreToolUse");
    assert_eq!(settings[0].matcher, "Edit");
    assert_eq!(
        settings[0].command, "\"${CLAUDE_PROJECT_DIR}\"/.claude/hooks/acre--no-alloc.sh",
        "the registered command must name the host's project-root placeholder rather \
         than this run's workspace",
    );
    assert!(
        !settings[0].command.contains(workspace.to_str().unwrap()),
        "expected no generating-workspace path in the command, got: {}",
        settings[0].command,
    );
}
