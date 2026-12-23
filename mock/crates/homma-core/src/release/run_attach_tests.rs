//! What the release does with the files it built: the tag it makes, and the
//! attach of step 7 where the workspace declares it, before anything is published.

use super::*;

const TWO: &str = "\n[[package.metadata.homma.built]]\ndir = \"mock\"\npackage = \"eng\"\nbin = \"eng2\"\n\
pin_key = \"eng2_built\"\n";

pub(super) fn two() -> Run {
    Run::on(declaring(&format!("{MANIFEST}{TWO}")), Calls::new())
}

/// The whole message of the tag the clone holds.
pub(super) fn contents(f: &Fixture) -> String {
    f.git(&["for-each-ref", "--format=%(contents)", "refs/tags/v0.1.1"])
}

#[cfg(unix)]
#[test]
fn with_no_declaration_nothing_is_attached_and_the_files_are_kept_and_the_tag_holds_rows_with_no_url()
 {
    // Mutation: attaching where nothing declares it records an attach here; a tag message
    // that holds the tag alone, or a `url` for a file nothing attaches, fails the message.
    let r = two();
    let done = r.release().unwrap();
    assert!(!done.attached);
    assert!(r.forge.attached.borrow().is_empty());
    assert_eq!(*r.forge.events.borrow(), ["release v0.1.1"]);
    for f in &done.built {
        assert!(f.kept.is_file(), "{} is kept", f.kept.display());
    }
    let digest = built_build::sha256_hex(BYTES);
    let rows = |key: &str| {
        format!(
            "[{key}.x86_64-test]\nrev = \"{}\"\nsha256 = \"{digest}\"\n",
            done.tag_sha
        )
    };
    assert_eq!(
        contents(&r.f),
        format!("v0.1.1\n\n{}{}", rows("eng_built"), rows("eng2_built")).trim_end()
    );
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

#[cfg(unix)]
#[test]
fn through_the_route_the_tag_message_holds_the_rows_and_each_file_is_attached_after_the_release() {
    // Mutation: the route's last argument being the tag alone or rows other than the file's, or an
    // attach asked before the release or not at all, fails the calls.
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
    // the route's last argument is the tag's name, then the file's row with the address the
    // file will have on the forge release
    assert_eq!(
        calls[tag],
        format!(
            "{ROUTE} tag {root} v0.1.1 {sha} v0.1.1\n\n[eng_built.x86_64-test]\nrev = \"{sha}\"\nurl = \
             \"https://forge.test/o/x/releases/download/v0.1.1/eng-v0.1.1-x86_64-test\"\nsha256 = \
             \"{digest}\"\n",
            sha = done.tag_sha,
            digest = built_build::sha256_hex(BYTES)
        )
    );
}

/// Every file the run keeps under the cache, by name.
fn kept_names(r: &Run) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(r.kept())
        .map(|d| {
            d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// A forge that does what the recording client does, except that it refuses to attach the file
/// whose name ends in `refused`.
struct RefusesOne<'a> {
    inner:   ByClient<'a>,
    refuses: ByClient<'a>,
    refused: &'static str,
}

impl ReleaseForge for RefusesOne<'_> {
    fn tag(&self, root: &Path, tag: &str, sha: &str, message: &str) -> Result<(), ReleaseError> {
        self.inner.tag(root, tag, sha, message)
    }

    fn release(
        &self,
        root: &Path,
        tag: &str,
        version: &Version,
        body: &str,
    ) -> Result<(), ReleaseError> {
        self.inner.release(root, tag, version, body)
    }

    fn land(
        &self,
        root: &Path,
        head: &str,
        base: &str,
        title: &str,
        sha: &str,
    ) -> Result<(), ReleaseError> {
        self.inner.land(root, head, base, title, sha)
    }

    fn drop_branch(&self, root: &Path, branch: &str, head: &str) -> Result<(), ReleaseError> {
        self.inner.drop_branch(root, branch, head)
    }

    fn attach(&self, root: &Path, tag: &str, file: &Path) -> Result<(), ReleaseError> {
        if file.to_string_lossy().ends_with(self.refused) {
            return self.refuses.attach(root, tag, file);
        }
        self.inner.attach(root, tag, file)
    }
}

#[test]
fn a_file_attached_is_no_longer_kept_and_a_file_not_attached_stays() {
    // Mutation: a kept copy left after its file is attached, or taken away where the run
    // attaches nothing, fails here.
    let mut r = two();
    r.attach = true;
    let done = r.release().unwrap();
    assert!(done.attached);
    assert_eq!(r.forge.attached.borrow().len(), 2);
    assert_eq!(
        kept_names(&r),
        Vec::<String>::new(),
        "attached, so not kept"
    );
    let none = two();
    none.release().unwrap();
    assert_eq!(kept_names(&none), [
        "eng-v0.1.1-x86_64-test",
        "eng2-v0.1.1-x86_64-test"
    ]);
}

#[test]
fn where_the_attach_fails_the_kept_copy_is_left_for_a_later_attach() {
    // Mutation: the copy taken away before the attach is made, or when it fails, leaves nothing
    // kept here.
    let mut r = two();
    r.attach = true;
    r.forge.attach_fails.set(true);
    r.release().unwrap_err();
    assert_eq!(kept_names(&r), [
        "eng-v0.1.1-x86_64-test",
        "eng2-v0.1.1-x86_64-test"
    ]);
}

#[test]
fn of_two_files_the_one_attached_is_taken_away_and_the_one_refused_stays() {
    // Mutation: every copy taken away or kept once any attach fails, or only the last file's
    // taken away, fails here.
    let mut r = two();
    r.attach = true;
    let refusing = Recorder::default();
    refusing.attach_fails.set(true);
    let w = RefusesOne {
        inner:   client(&r.forge),
        refuses: client(&refusing),
        refused: "eng2-v0.1.1-x86_64-test",
    };
    let tip = r.f.git(&["rev-parse", "dev"]);
    let p = published();
    let mut s = setup(&r.runner, &w, &p, "dev");
    s.builder = &r.calls;
    s.cache = r.cache.path();
    s.attach = true;
    release(&s, r.f.root(), Level::Patch, Some(&green_run(&tip)), false).unwrap_err();
    assert_eq!(kept_names(&r), ["eng2-v0.1.1-x86_64-test"]);
    assert_eq!(*r.forge.events.borrow(), [
        "release v0.1.1",
        "attach eng-v0.1.1-x86_64-test"
    ]);
}

/// A runner whose every call exits 1 saying why.
struct Refusing;

impl Runner for Refusing {
    fn run(
        &self,
        _: &Path,
        program: &str,
        args: &[&str],
        _: &[(&str, &str)],
    ) -> Result<sh::Output, sh::Spawn> {
        Ok(sh::Output {
            program: program.into(),
            args:    args.iter().map(|a| a.to_string()).collect(),
            status:  Some(1),
            stdout:  String::new(),
            stderr:  "the route could not attach\n".into(),
        })
    }
}

#[test]
fn the_route_is_asked_to_attach_with_the_root_the_tag_and_the_file() {
    // Mutation: another verb, another order of the arguments or a file name where the path
    // belongs fails the line; a refusal swallowed fails the second half.
    let runner = Fake(RefCell::new(Vec::new()));
    let route = ByRoute {
        route:  Path::new("/r/forge_route"),
        runner: &runner,
    };
    route
        .attach(Path::new("/w/x"), "v1.2.3", Path::new("/k/eng-v1.2.3-t"))
        .unwrap();
    assert_eq!(*runner.0.borrow(), [
        "/r/forge_route attach /w/x v1.2.3 /k/eng-v1.2.3-t"
    ]);
    let refused = ByRoute {
        route:  Path::new("/r/forge_route"),
        runner: &Refusing,
    }
    .attach(Path::new("/w/x"), "v1.2.3", Path::new("/k/eng"))
    .unwrap_err();
    assert!(
        matches!(&refused, ReleaseError::Route(said) if said == "the route could not attach"),
        "{refused}"
    );
}

#[path = "run_body_tests.rs"]
mod body;

#[test]
fn the_client_attaches_the_files_bytes_under_the_files_own_name() {
    // Mutation: another name, other bytes, or an attach that sends nothing fails here; a file
    // that cannot be read is an error and not an empty upload.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("eng-v1.2.3-t");
    std::fs::write(&file, BYTES).unwrap();
    let forge = Recorder::default();
    let by = client(&forge);
    by.attach(Path::new("/w/x"), "v1.2.3", &file).unwrap();
    assert_eq!(*forge.attached.borrow(), [(
        "v1.2.3".to_string(),
        "eng-v1.2.3-t".to_string(),
        BYTES.to_vec()
    )]);
    let missing = by
        .attach(Path::new("/w/x"), "v1.2.3", &dir.path().join("none"))
        .unwrap_err();
    assert!(matches!(missing, ReleaseError::Io(_)), "{missing}");
    assert_eq!(forge.attached.borrow().len(), 1);
}
