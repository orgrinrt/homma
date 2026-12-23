use std::collections::BTreeMap;

use homma_api::HookEntry;

use super::*;

fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let out = sh::run(d.path(), "git", &["init", "--quiet", "-b", "main"]).unwrap();
    assert!(out.ok());
    d
}

fn table(events: &[&str]) -> Hooks {
    let mut declared = BTreeMap::new();
    for e in events {
        declared.insert(e.to_string(), vec![
            HookEntry::new("true", Vec::new()).unwrap(),
        ]);
    }
    Hooks::new(declared).unwrap()
}

fn set_hooks_path(d: &Path, value: &str) {
    assert!(
        sh::run(d, "git", &["config", "core.hooksPath", value])
            .unwrap()
            .ok()
    );
}

/// A directory standing in for mockspace's durable one: a managed hook
/// for each event in `managed`, and a foreign one for each in `foreign`.
fn hooks_path_dir(managed: &[&str], foreign: &[&str]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for e in managed {
        std::fs::write(
            d.path().join(e),
            format!("#!/usr/bin/env bash\n{MOCKSPACE_MARKER} v3 fp:0000\n# mockspace durable gate ({e})\nexit 0\n"),
        )
        .unwrap();
    }
    for e in foreign {
        std::fs::write(d.path().join(e), "#!/bin/sh\necho theirs\n").unwrap();
    }
    d
}

#[test]
fn one_entrypoint_per_event_lands_in_the_repos_own_hooks_dir_executable_and_recognised() {
    let d = repo();
    assert!(!is_installed(d.path(), "pre-push").unwrap());
    let i = install(d.path(), &table(&["pre-commit"])).unwrap();
    let events: Vec<&str> = i.written.iter().map(|w| w.event.as_str()).collect();
    assert_eq!(
        events,
        vec!["pre-commit", "pre-push"],
        "the declared event and the gate's"
    );
    let hooks = d.path().canonicalize().unwrap().join(".git/hooks");
    for w in &i.written {
        assert_eq!(w.path, hooks.join(&w.event));
        assert_eq!(std::fs::read_to_string(&w.path).unwrap(), script(&w.event));
        assert_eq!(w.reach, Reach::Direct);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_ne!(
                std::fs::metadata(&w.path).unwrap().permissions().mode() & 0o111,
                0
            );
        }
    }
    assert!(i.reached());
    assert!(is_installed(d.path(), "pre-push").unwrap());
    assert!(is_installed(d.path(), "pre-commit").unwrap());
    assert!(
        !is_installed(d.path(), "commit-msg").unwrap(),
        "no entries, no entrypoint"
    );
    let again = install(d.path(), &table(&["pre-commit"])).unwrap();
    assert_eq!(again, i, "a second install is the same files");
}

#[test]
fn the_script_hands_gits_arguments_to_the_run_verb_for_its_own_event() {
    let s = script("commit-msg");
    assert!(s.starts_with("#!/bin/sh\n"));
    assert!(s.contains("exec homma hook run commit-msg \"$@\""));
    assert!(!s.contains("pre-push"));
}

#[test]
fn the_hooks_dir_is_the_common_git_dir_whatever_the_hooks_path_says() {
    // a linked worktree shares the clone's hooks, and core.hooksPath
    // pointing elsewhere does not move where homma writes
    let d = repo();
    std::fs::write(d.path().join("f"), "x").unwrap();
    for args in [vec!["-c", "user.name=t", "-c", "user.email=t@t", "add", "f"], vec![
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qm",
        "one",
    ]] {
        assert!(sh::run(d.path(), "git", &args).unwrap().ok());
    }
    let ms = hooks_path_dir(&["pre-commit", "pre-push", "commit-msg"], &[]);
    set_hooks_path(d.path(), ms.path().to_str().unwrap());
    let expect = d.path().canonicalize().unwrap().join(".git/hooks");
    assert_eq!(hooks_dir(d.path()).unwrap(), expect);
    let wt = tempfile::tempdir().unwrap();
    let out = sh::run(d.path(), "git", &[
        "worktree",
        "add",
        "-q",
        wt.path().to_str().unwrap(),
        "-b",
        "side",
    ])
    .unwrap();
    assert!(out.ok(), "{}", out.log());
    assert_eq!(
        hooks_dir(wt.path()).unwrap(),
        expect,
        "the worktree shares the clone's hooks"
    );
    let i = install(wt.path(), &table(&[])).unwrap();
    assert_eq!(i.written.len(), 1);
    assert_eq!(i.written[0].path, expect.join("pre-push"));
    assert_eq!(
        i.written[0].reach,
        Reach::Chained(ms.path().join("pre-push"))
    );
    assert!(i.reached());
}

#[test]
fn the_reach_is_per_event_and_read_off_the_hook_under_the_path() {
    let d = repo();
    // no hooks path is not the same as reached: until an entrypoint is in
    // git's own directory nothing runs, and `doctor` has to fail on it
    let missing = hooks_dir(d.path()).unwrap().join("pre-push");
    let r = reach(d.path(), "pre-push").unwrap();
    assert_eq!(r, Reach::NotInstalled(missing.clone()));
    assert!(!r.reached());
    assert!(r.to_string().contains("homma hook install"));
    std::fs::create_dir_all(missing.parent().unwrap()).unwrap();
    std::fs::write(&missing, script("pre-push")).unwrap();
    assert_eq!(reach(d.path(), "pre-push").unwrap(), Reach::Direct);
    assert_eq!(hooks_path(d.path()).unwrap(), None);
    // somebody else's file in git's own directory is what git runs, so the
    // entrypoint is not reached and `install` refusing it agrees
    let theirs = hooks_dir(d.path()).unwrap().join("pre-commit");
    std::fs::write(&theirs, "#!/bin/sh\nexit 0\n").unwrap();
    let r = reach(d.path(), "pre-commit").unwrap();
    assert_eq!(r, Reach::Other(theirs.clone()));
    assert!(!r.reached());
    assert!(r.to_string().contains("somebody else's hook"));
    std::fs::remove_file(&theirs).unwrap();
    // mockspace's three, and nothing for a fourth event
    let ms = hooks_path_dir(&["pre-commit", "pre-push", "commit-msg"], &[]);
    set_hooks_path(d.path(), ms.path().to_str().unwrap());
    assert_eq!(
        reach(d.path(), "pre-push").unwrap(),
        Reach::Chained(ms.path().join("pre-push"))
    );
    // mockspace's gate chains to git's own directory and nowhere else: with
    // no entrypoint there, or somebody else's, the table never runs
    let none = hooks_dir(d.path()).unwrap().join("pre-commit");
    let r = reach(d.path(), "pre-commit").unwrap();
    assert_eq!(r, Reach::NotInstalled(none.clone()));
    assert!(!r.reached());
    std::fs::write(&none, "#!/bin/sh\nexit 0\n").unwrap();
    assert_eq!(
        reach(d.path(), "pre-commit").unwrap(),
        Reach::Other(none.clone())
    );
    std::fs::remove_file(&none).unwrap();
    assert_eq!(
        reach(d.path(), "post-merge").unwrap(),
        Reach::Missing(ms.path().join("post-merge"))
    );
    assert!(!reach(d.path(), "post-merge").unwrap().reached());
    assert!(
        reach(d.path(), "post-merge")
            .unwrap()
            .to_string()
            .contains("nothing at")
    );
    // a path spelled like mockspace's with nothing in it reaches nothing;
    // the spelling was what the first version read, and it was wrong
    let empty = tempfile::tempdir().unwrap();
    let spelled = empty.path().join("mockspace").join("hooks-v3");
    std::fs::create_dir_all(&spelled).unwrap();
    set_hooks_path(d.path(), spelled.to_str().unwrap());
    assert!(matches!(
        reach(d.path(), "pre-push").unwrap(),
        Reach::Missing(_)
    ));
    // another tool's hook under the path is foreign, and says so
    let other = hooks_path_dir(&[], &["pre-push"]);
    set_hooks_path(d.path(), other.path().to_str().unwrap());
    let r = reach(d.path(), "pre-push").unwrap();
    assert_eq!(r, Reach::Foreign(other.path().join("pre-push")));
    assert!(r.to_string().contains("not mockspace's"));
    // a relative path is against the root
    std::fs::create_dir_all(d.path().join(".githooks")).unwrap();
    std::fs::write(
        d.path().join(".githooks/pre-push"),
        format!("#!/bin/sh\n{MOCKSPACE_MARKER}\n"),
    )
    .unwrap();
    set_hooks_path(d.path(), ".githooks");
    assert_eq!(
        hooks_path(d.path()).unwrap(),
        Some(d.path().join(".githooks"))
    );
    assert!(matches!(
        reach(d.path(), "pre-push").unwrap(),
        Reach::Chained(_)
    ));
    // an install under a foreign path still writes, and the install says
    // it is not reached
    set_hooks_path(d.path(), other.path().to_str().unwrap());
    let i = install(d.path(), &table(&["pre-commit"])).unwrap();
    assert!(!i.reached());
    assert!(i.written.iter().all(|w| w.path.exists()));
    let by_event: BTreeMap<&str, &Reach> = i
        .written
        .iter()
        .map(|w| (w.event.as_str(), &w.reach))
        .collect();
    assert!(matches!(by_event["pre-push"], Reach::Foreign(_)));
    assert!(matches!(by_event["pre-commit"], Reach::Missing(_)));
}

#[test]
fn git_shooks_hooks_path_is_its_own_kind_and_reached_only_once_registered() {
    // git-shook's dispatcher runs what is registered with it and chains to
    // nothing, so `Foreign`'s advice, that git will run the entrypoint
    // once that tool chains to it, is advice about something that is not
    // going to happen. What a reader can act on is the registration, so
    // this is a kind of its own and says so.
    let d = repo();
    let shook = super::super::shook::hooks_dir(d.path()).unwrap();
    std::fs::create_dir_all(&shook).unwrap();
    set_hooks_path(d.path(), shook.to_str().unwrap());

    let r = reach(d.path(), "pre-push").unwrap();
    assert_eq!(r, Reach::ShookUnregistered(shook.clone()));
    assert!(!r.reached());
    assert!(r.to_string().contains("homma hook install"));
    assert!(!r.to_string().contains("not mockspace's"));

    // and an empty dispatcher directory is still git-shook's: the kind is
    // decided by the path being the one that tool generates, not by what
    // it holds, since the entries live beside it rather than under it
    assert!(matches!(
        reach(d.path(), "pre-commit").unwrap(),
        Reach::ShookUnregistered(_)
    ));

    // homma's entry registered for one event reaches that event and no
    // other, which is the control for the two above
    let entry = super::super::shook::entry_path(d.path(), "pre-push").unwrap();
    std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
    std::fs::write(&entry, "\nhomma\nhook\nrun\npre-push\n").unwrap();
    let r = reach(d.path(), "pre-push").unwrap();
    assert_eq!(r, Reach::Shook(entry));
    assert!(r.reached());
    assert!(matches!(
        reach(d.path(), "pre-commit").unwrap(),
        Reach::ShookUnregistered(_)
    ));

    // a sibling directory of the git directory spelled the same way is
    // not it, which is what comparing rather than matching a spelling buys
    let elsewhere = tempfile::tempdir().unwrap();
    let lookalike = elsewhere.path().join("shook").join("hooks");
    std::fs::create_dir_all(&lookalike).unwrap();
    set_hooks_path(d.path(), lookalike.to_str().unwrap());
    assert!(matches!(
        reach(d.path(), "pre-push").unwrap(),
        Reach::Missing(_)
    ));
}

/// A link to `target` in a directory of its own, which the caller keeps.
fn linked_to(target: &Path) -> (tempfile::TempDir, PathBuf) {
    let holder = tempfile::tempdir().unwrap();
    let link = holder.path().join("clone");
    std::os::unix::fs::symlink(target, &link).unwrap();
    (holder, link)
}

#[test]
fn a_path_whose_parent_is_missing_is_read_inside_the_clone() {
    let d = repo();
    let real = d.path().canonicalize().unwrap();
    let (_holder, link) = linked_to(d.path());
    // relative, with a parent nobody has made, reached through a link to the clone
    set_hooks_path(&link, "tooling/hooks");
    assert_eq!(
        hooks_path(&link).unwrap(),
        Some(real.join("tooling/hooks")),
        "the clone's own path, with the part not made yet kept after it"
    );
    assert_eq!(
        reach(&link, "pre-push").unwrap(),
        Reach::Missing(real.join("tooling/hooks/pre-push"))
    );
    // absolute, spelled through the link, with two directories not made
    set_hooks_path(&link, link.join("a/b/hooks").to_str().unwrap());
    assert_eq!(hooks_path(&link).unwrap(), Some(real.join("a/b/hooks")));
    // a path that exists is resolved the same way, which is the control
    std::fs::create_dir_all(d.path().join("made")).unwrap();
    set_hooks_path(&link, "made");
    assert_eq!(hooks_path(&link).unwrap(), Some(real.join("made")));
    // and no value at all is no path
    let bare = repo();
    assert_eq!(hooks_path(bare.path()).unwrap(), None);
}

#[test]
fn a_path_through_a_link_to_the_clone_is_the_one_git_shook_generates() {
    let d = repo();
    let (_holder, link) = linked_to(d.path());
    // `.git/shook` is not made yet, which is where git-shook's path stands before its install
    assert!(!d.path().join(".git/shook").exists());
    // a stand-in for git-shook that records that it was called
    let bin = tempfile::tempdir().unwrap();
    let log = bin.path().join("called");
    homma_fixture::script(
        &bin.path().join("git-shook"),
        &format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n", log.display()),
        0o755,
    );
    for value in [
        ".git/shook/hooks".to_string(),
        link.join(".git/shook/hooks").to_string_lossy().into_owned(),
    ] {
        set_hooks_path(&link, &value);
        assert!(
            matches!(
                reach(&link, "pre-push").unwrap(),
                Reach::ShookUnregistered(_)
            ),
            "{value}"
        );
        // and an install takes the route through git-shook
        let _ = std::fs::remove_file(&log);
        let installed = install_on(&link, &table(&["pre-push"]), Some(bin.path()));
        let called = std::fs::read_to_string(&log).unwrap_or_default();
        assert!(
            called.contains("install --yes --only homma"),
            "git-shook was asked to register for {value}: {called:?}"
        );
        // the stand-in registers nothing, and an install that registered nothing says so
        assert!(
            matches!(installed, Err(HookError::Shook(_))),
            "{value}: {installed:?}"
        );
    }
    // a directory of that name that is not this clone's is not it, which is the control
    let elsewhere = tempfile::tempdir().unwrap();
    let (_other, other_link) = linked_to(elsewhere.path());
    set_hooks_path(&link, other_link.join(".git/shook/hooks").to_str().unwrap());
    assert!(matches!(
        reach(&link, "pre-push").unwrap(),
        Reach::Missing(_)
    ));
    let _ = std::fs::remove_file(&log);
    install_on(&link, &table(&["pre-push"]), Some(bin.path())).unwrap();
    assert!(
        !log.exists(),
        "git-shook was not asked to register for a directory that is not its"
    );
}

#[test]
fn a_link_in_the_middle_of_the_value_that_reaches_the_dispatcher_directory_is_git_shooks() {
    let d = repo();
    // a link to the git directory, and a value that names `shook/hooks` under it
    let holder = tempfile::tempdir().unwrap();
    let alias = holder.path().join("alias");
    std::os::unix::fs::symlink(d.path().join(".git"), &alias).unwrap();
    set_hooks_path(d.path(), alias.join("shook/hooks").to_str().unwrap());
    let shook = super::super::shook::hooks_dir(d.path()).unwrap();
    assert_eq!(hooks_path(d.path()).unwrap(), Some(shook));
    assert!(matches!(
        reach(d.path(), "pre-push").unwrap(),
        Reach::ShookUnregistered(_)
    ));
}

#[test]
fn a_value_outside_the_clone_with_no_link_is_not_git_shooks() {
    let d = repo();
    let outside = tempfile::tempdir().unwrap();
    let named = outside.path().canonicalize().unwrap().join("shook/hooks");
    std::fs::create_dir_all(&named).unwrap();
    set_hooks_path(d.path(), named.to_str().unwrap());
    let shook = super::super::shook::hooks_dir(d.path()).unwrap();
    assert_eq!(hooks_path(d.path()).unwrap(), Some(named));
    assert_ne!(hooks_path(d.path()).unwrap(), Some(shook));
    assert!(matches!(
        reach(d.path(), "pre-push").unwrap(),
        Reach::Missing(_)
    ));
    // an install writes git's own entrypoints and registers nothing with git-shook
    install(d.path(), &table(&["pre-push"])).unwrap();
    assert!(!d.path().join(".git/shook").exists());
}

#[test]
fn a_linked_worktree_reads_the_value_against_its_own_root_and_shares_the_dispatcher_directory() {
    let d = repo();
    std::fs::write(d.path().join("f"), "x").unwrap();
    for args in [vec!["-c", "user.name=t", "-c", "user.email=t@t", "add", "f"], vec![
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qm",
        "one",
    ]] {
        assert!(sh::run(d.path(), "git", &args).unwrap().ok());
    }
    let wt = tempfile::tempdir().unwrap();
    let out = sh::run(d.path(), "git", &[
        "worktree",
        "add",
        "-q",
        wt.path().to_str().unwrap(),
        "-b",
        "side",
    ])
    .unwrap();
    assert!(out.ok(), "{}", out.log());
    assert!(
        wt.path().join(".git").is_file(),
        "a linked worktree's .git is a file"
    );

    // the dispatcher directory is the clone's, from either root
    let shook = super::super::shook::hooks_dir(d.path()).unwrap();
    assert_eq!(super::super::shook::hooks_dir(wt.path()).unwrap(), shook);
    set_hooks_path(d.path(), shook.to_str().unwrap());
    assert_eq!(hooks_path(wt.path()).unwrap(), Some(shook.clone()));
    assert!(matches!(
        reach(wt.path(), "pre-push").unwrap(),
        Reach::ShookUnregistered(_)
    ));

    // a relative value is taken against the root it is read from, and in the
    // worktree that root has a file where the git directory would be, so the
    // value does not name the dispatcher directory there
    set_hooks_path(d.path(), ".git/shook/hooks");
    assert_eq!(hooks_path(d.path()).unwrap(), Some(shook));
    assert_eq!(
        hooks_path(wt.path()).unwrap(),
        Some(wt.path().canonicalize().unwrap().join(".git/shook/hooks"))
    );
}

#[test]
fn a_foreign_hook_is_refused_and_nothing_is_written() {
    let d = repo();
    let own = d
        .path()
        .canonicalize()
        .unwrap()
        .join(".git/hooks/pre-commit");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, "#!/bin/sh\necho mine\n").unwrap();
    match install(d.path(), &table(&["pre-commit"])) {
        Err(HookError::HookExists(p)) => {
            assert_eq!(p, own);
            assert!(HookError::HookExists(p).to_string().contains("not homma's"));
        },
        other => panic!("{other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(&own).unwrap(),
        "#!/bin/sh\necho mine\n"
    );
    assert!(
        !own.parent().unwrap().join("pre-push").exists(),
        "nothing else was written either"
    );
    // the tool's own is rewritten, which is the control
    std::fs::write(&own, script("pre-commit")).unwrap();
    assert!(install(d.path(), &table(&["pre-commit"])).is_ok());
}

#[test]
fn a_hook_that_does_not_read_as_text_or_cannot_be_read_is_still_refused() {
    let d = repo();
    let own = d.path().join(".git/hooks/pre-push");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    let binary = [0x7Fu8, b'E', b'L', b'F', 0xFF, 0xFE, 0x00, 0x01];
    std::fs::write(&own, binary).unwrap();
    assert!(matches!(
        install(d.path(), &table(&[])),
        Err(HookError::HookExists(_))
    ));
    assert_eq!(std::fs::read(&own).unwrap(), binary, "and it is untouched");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(&own, "#!/bin/sh\necho theirs\n").unwrap();
        std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o000)).unwrap();
        let result = install(d.path(), &table(&[]));
        std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(
            matches!(result, Err(HookError::HookExists(_))),
            "{result:?}"
        );
        assert_eq!(
            std::fs::read_to_string(&own).unwrap(),
            "#!/bin/sh\necho theirs\n"
        );
    }
}

#[test]
fn a_directory_that_is_not_a_repo_is_a_git_error() {
    let d = tempfile::tempdir().unwrap();
    assert!(matches!(
        install(d.path(), Hooks::defaults()),
        Err(HookError::Git(_))
    ));
}
