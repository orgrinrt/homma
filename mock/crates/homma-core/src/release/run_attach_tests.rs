//! What the release does with the files it built: the rows it writes into the tag, and the
//! attach of step 7 where the workspace declares it, before anything is published.

use super::*;

const TWO: &str = "\n[[package.metadata.homma.built]]\ndir = \"mock\"\npackage = \"eng\"\nbin = \"eng2\"\n\
pin_key = \"eng2_built\"\n";

fn two() -> Run {
    Run::on(declaring(&format!("{MANIFEST}{TWO}")), Calls::new())
}

const BASE: &str = "https://forge.test/o/x/releases/download/v0.1.1";

/// The whole message of the tag the clone holds.
fn contents(f: &Fixture) -> String {
    f.git(&["for-each-ref", "--format=%(contents)", "refs/tags/v0.1.1"])
}

#[test]
fn the_address_of_a_releases_downloads_ignores_a_trailing_slash_and_no_rows_leave_the_tag_alone() {
    // Mutation: a doubled slash in every address, or a blank line and nothing after the tag.
    assert_eq!(
        built_attach::release_url("https://h/o/x/", "v1"),
        "https://h/o/x/releases/download/v1"
    );
    assert_eq!(
        built_attach::release_url("https://h/o/x", "v1"),
        "https://h/o/x/releases/download/v1"
    );
    assert_eq!(built_attach::tag_message("v1", ""), "v1");
    assert_eq!(built_attach::tag_message("v1", "[a.b]\n"), "v1\n\n[a.b]\n");
}

#[test]
fn with_no_declaration_nothing_is_attached_and_the_files_are_kept_and_named_in_the_tag() {
    // Mutation: attaching where nothing declares it records an attach here; a tag message
    // that leaves the rows out, or gives a url for a file not attached, fails the message.
    let r = two();
    let done = r.release().unwrap();
    assert!(!done.attached);
    assert!(r.forge.attached.borrow().is_empty());
    assert_eq!(*r.forge.events.borrow(), ["release v0.1.1"]);
    for f in &done.built {
        assert!(f.kept.is_file(), "{} is kept", f.kept.display());
    }
    let message = contents(&r.f);
    assert!(
        message.starts_with("v0.1.1\n\n[eng_built.x86_64-test]\n"),
        "{message}"
    );
    assert!(
        message.contains("\n\n[eng2_built.x86_64-test]\nrev = \""),
        "{message}"
    );
    assert!(
        !message.contains("url ="),
        "no url where the file is not attached: {message}"
    );
    assert!(
        message.contains(&format!("rev = \"{}\"", done.tag_sha)),
        "{message}"
    );
    assert!(
        message.contains(&format!("sha256 = \"{}\"", done.built[0].sha256)),
        "{message}"
    );
    assert!(done.rows.contains("[eng_built.x86_64-test]") && !done.rows.contains("url ="));
    assert_eq!(
        message.trim_end(),
        format!("v0.1.1\n\n{}", done.rows.trim_end())
    );
}

#[test]
fn where_the_workspace_attaches_each_file_follows_the_release_and_the_rows_hold_their_address() {
    // Mutation: an attach before the release, one for a single file, bytes other than the kept
    // copy's, or rows with no address fails here.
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
    let message = contents(&r.f);
    assert!(
        message.contains(&format!("url = \"{BASE}/eng-v0.1.1-x86_64-test\"")),
        "{message}"
    );
    assert!(
        message.contains(&format!("url = \"{BASE}/eng2-v0.1.1-x86_64-test\"")),
        "{message}"
    );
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
fn through_the_route_the_tag_message_holds_the_rows_and_each_file_is_attached_after_the_release() {
    // Mutation: the route's last argument at the tag being the tag alone where there are rows,
    // or an attach asked before the release or not at all, fails the calls.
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
    let message = format!("v0.1.1\n\n{}", done.rows);
    assert!(
        calls[tag].ends_with(&format!("{} {message}", done.tag_sha)),
        "{}",
        calls[tag]
    );
    assert!(
        done.rows
            .contains(&format!("url = \"{BASE}/eng-v0.1.1-x86_64-test\""))
    );
}
