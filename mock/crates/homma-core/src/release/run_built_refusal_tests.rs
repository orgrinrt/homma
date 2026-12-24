//! Where the run builds nothing, builds from a tree and refuses what it built: a dry run, the
//! tree the file is built from and the tree the merge holds, and the words the file answers in.

use super::*;

/// A run of a repository whose release line holds a file the trunk does not, as one does that
/// kept a file the trunk dropped since: the merge of the trunk onto it has a tree the trunk's
/// own is not.
fn with_a_file_only_the_release_line_holds() -> Run {
    let f = declaring(MANIFEST);
    f.git(&["switch", "--quiet", "main"]);
    std::fs::write(f.root().join("held.txt"), "held").unwrap();
    f.git(&["add", "held.txt"]);
    f.git(&["commit", "--quiet", "-m", "chore: hold a file"]);
    f.git(&["tag", "-d", "v0.1.0"]);
    f.git(&["tag", "-a", "v0.1.0", "-m", "v0.1.0"]);
    f.git(&["push", "--quiet", "origin", "main", ":refs/tags/v0.1.0"]);
    f.git(&["push", "--quiet", "origin", "refs/tags/v0.1.0"]);
    f.git(&["switch", "--quiet", "dev"]);
    Run::on(f, Calls::new())
}

#[test]
fn the_build_is_made_from_the_tree_the_tag_will_hold() {
    // Mutation: building from the clone or from the trunk, whose tree lacks the file the release
    // line holds, or from any tree that is not the merge's, fails the file list below or the
    // step that refuses a merge of another tree.
    let r = with_a_file_only_the_release_line_holds();
    let trunk = r.f.git(&["ls-tree", "-r", "--name-only", "dev"]);
    assert!(
        !trunk.lines().any(|l| l == "held.txt"),
        "the trunk lacks it"
    );
    r.release().unwrap();
    let (files, manifest) = r.calls.snapshot.borrow().clone().unwrap();
    let tagged = r.f.git(&["ls-tree", "-r", "--name-only", "v0.1.1"]);
    assert_eq!(files, tagged.lines().collect::<Vec<_>>());
    assert!(
        files.contains(&"held.txt".to_string()),
        "the merge's tree is built"
    );
    assert!(
        manifest.contains("version = \"0.1.1\""),
        "the bump is in the tree built"
    );
    assert!(files.contains(&"CHANGELOG.md".to_string()));
}

#[test]
fn a_dry_run_on_a_repository_declaring_a_file_builds_nothing() {
    // Mutation: a dry run that goes on past the plan records a call of the builder, keeps a file,
    // bumps the trunk or tags, and returns no plan.
    let r = Run::new(Calls::new());
    let tip = r.f.git(&["rev-parse", "dev"]);
    let main_before = r.f.git(&["rev-parse", "main"]);
    let p = published();
    let w = client(&r.forge);
    let mut s = setup(&r.runner, &w, &p, "dev");
    s.builder = &r.calls;
    s.cache = r.cache.path();
    let plan = release(&s, r.f.root(), Level::Patch, Some(&green_run(&tip)), true)
        .unwrap()
        .unwrap_err();
    assert_eq!(plan.built.len(), 1);
    assert_eq!(plan.built[0].bin, "eng");
    assert!(r.calls.log.borrow().is_empty(), "nothing was built");
    assert!(
        !r.cache.path().join("release").exists(),
        "nothing was checked out or kept"
    );
    assert_eq!(r.f.git(&["rev-parse", "dev"]), tip, "no bump");
    assert_eq!(r.f.git(&["rev-parse", "main"]), main_before);
    assert!(!r.f.git(&["tag", "--list"]).contains("v0.1.1"), "no tag");
    assert!(r.forge.releases.borrow().is_empty(), "no forge release");
}

#[test]
fn the_tag_on_standard_error_alone_is_refused_and_a_noisy_standard_error_is_not() {
    // Mutation: reading the whole log of the file's run in place of its standard output accepts
    // the tag on standard error alone, and the run goes on to merge and tag.
    let mut calls = Calls::new();
    calls.prints = String::new();
    calls.errs = "eng v0.1.1\n".into();
    let r = Run::new(calls);
    let main_before = r.f.git(&["rev-parse", "main"]);
    let err = r.release().unwrap_err();
    assert!(
        matches!(&err, ReleaseError::Built(BuildError::Refused { bin, .. }) if bin == "eng"),
        "{err}"
    );
    assert_stopped_at_the_bump(&r, &main_before);
    // control: the tag on standard output passes beside anything on standard error
    let mut calls = Calls::new();
    calls.errs = "warning: a note\n".into();
    let r = Run::new(calls);
    assert_eq!(r.release().unwrap().built.len(), 1);
}

#[test]
fn a_merge_the_forge_holds_of_another_tree_than_the_built_one_is_refused_and_nothing_is_tagged() {
    // Mutation: dropping the comparison of the tree of a merge the forge landed with the built
    // tree tags it here.
    let r = Run::new(Calls::new());
    let f = &r.f;
    let plan = plan::plan(
        f.root(),
        "x",
        homma_api::Markers::defaults(),
        "dev",
        Level::Patch,
        "d",
    )
    .unwrap();
    let before = f.git(&["rev-parse", "main^{tree}"]);
    f.git(&["switch", "--quiet", "main"]);
    f.git(&["merge", "--quiet", "--no-ff", "-m", "release: 0.1.1", "dev"]);
    let merge = f.git(&["rev-parse", "HEAD"]);
    f.git(&["switch", "--quiet", "dev"]);
    let held = merge.clone();
    let landed = landing::Landed::Release(held);
    let p = published();
    let w = client(&r.forge);
    let s = setup(&r.runner, &w, &p, "dev");
    let built = |tree: String| {
        built_build::BuiltRun {
            tree,
            files: Vec::new(),
        }
    };
    assert_ne!(before, f.git(&["rev-parse", &format!("{merge}^{{tree}}")]));
    let err =
        step_merge_and_tag(&s, f.root(), &plan, Some(&landed), Some(&built(before))).unwrap_err();
    assert!(matches!(err, ReleaseError::NotBuilt { .. }), "{err}");
    assert!(
        !f.git(&["tag", "--list"]).contains("v0.1.1"),
        "nothing tagged"
    );
    let remote = crate::testing::git_at(f.origin(), &["tag", "--list"]).unwrap();
    assert!(!remote.stdout.contains("v0.1.1"), "nothing pushed");
    // control: the merge's own tree is built from, and the merge is tagged
    let own = f.git(&["rev-parse", &format!("{merge}^{{tree}}")]);
    let tagged = step_merge_and_tag(&s, f.root(), &plan, Some(&landed), Some(&built(own)));
    assert_eq!(tagged.unwrap(), merge);
    assert!(f.git(&["tag", "--list"]).contains("v0.1.1"));
}
