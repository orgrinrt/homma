//! What the release does with the files it built: the tag it makes, and the
//! attach of step 7 where the workspace declares it, before anything is published.

use super::*;

const TWO: &str = "\n[[package.metadata.homma.built]]\ndir = \"mock\"\npackage = \"eng\"\nbin = \"eng2\"\n\
pin_key = \"eng2_built\"\n";

fn two() -> Run {
    Run::on(declaring(&format!("{MANIFEST}{TWO}")), Calls::new())
}

/// The whole message of the tag the clone holds.
fn contents(f: &Fixture) -> String {
    f.git(&["for-each-ref", "--format=%(contents)", "refs/tags/v0.1.1"])
}

#[test]
fn the_address_of_a_releases_downloads_ignores_a_trailing_slash() {
    // Mutation: a doubled slash in every address.
    assert_eq!(
        built_attach::release_url("https://h/o/x/", "v1"),
        "https://h/o/x/releases/download/v1"
    );
    assert_eq!(
        built_attach::release_url("https://h/o/x", "v1"),
        "https://h/o/x/releases/download/v1"
    );
}

#[test]
fn with_no_declaration_nothing_is_attached_and_the_files_are_kept_and_the_tag_is_the_tag_alone() {
    // Mutation: attaching where nothing declares it records an attach here; a tag message
    // that holds anything after the tag fails the message.
    let r = two();
    let done = r.release().unwrap();
    assert!(!done.attached);
    assert!(r.forge.attached.borrow().is_empty());
    assert_eq!(*r.forge.events.borrow(), ["release v0.1.1"]);
    for f in &done.built {
        assert!(f.kept.is_file(), "{} is kept", f.kept.display());
    }
    assert_eq!(contents(&r.f).trim_end(), "v0.1.1");
}

#[test]
fn where_the_workspace_attaches_each_file_follows_the_release() {
    // Mutation: an attach before the release, one for a single file, or bytes other than the kept
    // copy's fails here.
    let mut r = two();
    r.attach = true;
    let done = r.release().unwrap();
    assert!(done.attached);
    assert_eq!(*r.forge.events.borrow(), [
        "release v0.1.1",
        "attach eng-v0.1.1-x86_64-test",
        "attach eng2-v0.1.1-x86_64-test"
    ]);
    for (_, _, bytes) in r.forge.attached.borrow().iter() {
        assert_eq!(bytes, BYTES);
    }
    assert!(
        r.runner.0.borrow().iter().any(|l| l.contains("publish")),
        "the publish still ran"
    );
}

#[test]
fn a_failing_attach_stops_the_run_before_the_publish_with_what_the_forge_said() {
    // Mutation: an attach that is not asked before the publish, or whose failure is dropped,
    // publishes here.
    let mut r = two();
    r.attach = true;
    r.forge.attach_fails.set(true);
    let err = r.release().unwrap_err();
    assert!(
        err.to_string().contains("the forge refuses the upload"),
        "{err}"
    );
    assert!(
        !r.runner.0.borrow().iter().any(|l| l.contains("publish")),
        "nothing is published"
    );
    assert_eq!(
        *r.forge.events.borrow(),
        ["release v0.1.1"],
        "the release was made"
    );
}

#[test]
fn through_the_route_the_tag_message_is_the_tag_and_each_file_is_attached_after_the_release() {
    // Mutation: the route's last argument at the tag being more than the tag, or an attach
    // asked before the release or not at all, fails the calls.
    let r = Run::on(declaring(MANIFEST), Calls::new());
    let tip = r.f.git(&["rev-parse", "dev"]);
    let route = Routed::new(&r.f);
    let writes = ByRoute {
        route:  Path::new(ROUTE),
        runner: &route,
    };
    let p = published();
    let mut s = setup(&route, &writes, &p, "dev");
    s.builder = &r.calls;
    s.cache = r.cache.path();
    s.attach = true;
    let done = release(&s, r.f.root(), Level::Patch, Some(&green_run(&tip)), false)
        .unwrap()
        .unwrap();
    let root = r.f.root().to_string_lossy().into_owned();
    let calls: Vec<String> = route
        .calls
        .borrow()
        .iter()
        .map(|(c, _)| c.clone())
        .collect();
    let tag = calls
        .iter()
        .position(|c| c.starts_with(&format!("{ROUTE} tag {root} v0.1.1 ")))
        .unwrap();
    let rel = calls
        .iter()
        .position(|c| *c == format!("{ROUTE} release {root} v0.1.1"))
        .unwrap();
    let kept = done.built[0].kept.display();
    let attach = calls
        .iter()
        .position(|c| *c == format!("{ROUTE} attach {root} v0.1.1 {kept}"))
        .unwrap_or_else(|| panic!("{calls:?}"));
    assert!(tag < rel && rel < attach, "{calls:?}");
    assert!(
        calls[tag].ends_with(&format!("{} v0.1.1", done.tag_sha)),
        "{}",
        calls[tag]
    );
}
