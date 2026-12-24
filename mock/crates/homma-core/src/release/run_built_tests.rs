//! The build of a declared file inside the whole release: what is run and in
//! what environment, what is made and kept, and where a run stops. The build
//! goes through a recorder; the bytes of a real build are `built_bytes_tests`.

use std::path::PathBuf;

use super::*;
use crate::release::built_build::{BuildError, Builder};

const BYTES: &[u8] = b"a built file";

const MANIFEST: &str = "[package]\nname = \"x\"\nversion = \"0.1.0\"\n\n\
[[package.metadata.homma.built]]\ndir = \"mock\"\npackage = \"eng\"\nbin = \"eng\"\n\
pin_key = \"eng_built\"\nrevision_var = \"ENG_REVISION\"\nrustflags = [\"-C\", \"opt-level=3\"]\n\
answers = [\"--version\"]\n";

#[derive(Debug, Clone)]
struct Call {
    cwd:     PathBuf,
    program: String,
    args:    Vec<String>,
    cleared: Vec<String>,
    env:     Vec<(String, String)>,
}

/// A builder that records every call and answers as a toolchain would: a host
/// for `rustc -vV`, a file where `cargo build` is told to put it, and what the
/// built file is set to print.
struct Calls {
    log:      RefCell<Vec<Call>>,
    fails:    bool,
    exit:     i32,
    prints:   String,
    /// What the built file is set to print on its standard error.
    errs:     String,
    /// The host the toolchain says it builds for.
    host:     String,
    /// The files of the checkout and its root manifest, as the build saw them.
    snapshot: RefCell<Option<(Vec<String>, String)>>,
    /// The bytes the build leaves as its file.
    bytes:    RefCell<Vec<u8>>,
}

impl Calls {
    fn new() -> Self {
        Calls {
            bytes:    RefCell::new(BYTES.to_vec()),
            log:      RefCell::new(Vec::new()),
            fails:    false,
            exit:     0,
            prints:   "eng v0.1.1\n".into(),
            errs:     String::new(),
            host:     "x86_64-test".into(),
            snapshot: RefCell::new(None),
        }
    }

    fn made(&self, program: &str) -> Vec<Call> {
        self.log
            .borrow()
            .iter()
            .filter(|c| c.program == program)
            .cloned()
            .collect()
    }
}

fn out(call: &Call, status: i32, stdout: &str, stderr: &str) -> sh::Output {
    sh::Output {
        program: call.program.clone(),
        args:    call.args.clone(),
        status:  Some(status),
        stdout:  stdout.into(),
        stderr:  stderr.into(),
    }
}

fn files_under(dir: &Path, prefix: &str, into: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let name = format!("{prefix}{}", e.file_name().to_string_lossy());
        if name == "target" || name == ".git" {
            continue;
        }
        if e.path().is_dir() {
            files_under(&e.path(), &format!("{name}/"), into);
        } else {
            into.push(name);
        }
    }
}

impl Builder for Calls {
    fn run(
        &self,
        cwd: &Path,
        program: &str,
        args: &[&str],
        cleared: &[String],
        env: &[(&str, &str)],
    ) -> Result<sh::Output, sh::Spawn> {
        let call = Call {
            cwd:     cwd.to_path_buf(),
            program: program.to_string(),
            args:    args.iter().map(|a| a.to_string()).collect(),
            cleared: cleared.to_vec(),
            env:     env
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        };
        self.log.borrow_mut().push(call.clone());
        Ok(match program {
            "rustc" => out(&call, 0, &format!("rustc 1.0.0\nhost: {}\n", self.host), ""),
            "cargo" if self.fails => out(&call, 101, "", "error: the build is broken\n"),
            "cargo" => {
                let target = call
                    .env
                    .iter()
                    .find(|(k, _)| k == "CARGO_TARGET_DIR")
                    .unwrap();
                let release = PathBuf::from(&target.1).join("release");
                std::fs::create_dir_all(&release).unwrap();
                let at = call.args.iter().position(|a| a == "--bin").unwrap();
                std::fs::write(release.join(&call.args[at + 1]), &*self.bytes.borrow()).unwrap();
                let checkout = PathBuf::from(&target.1).parent().unwrap().to_path_buf();
                let mut files = Vec::new();
                files_under(&checkout, "", &mut files);
                files.sort();
                let manifest = std::fs::read_to_string(checkout.join("Cargo.toml")).unwrap();
                *self.snapshot.borrow_mut() = Some((files, manifest));
                out(&call, 0, "", "")
            },
            _ => out(&call, self.exit, &self.prints, &self.errs),
        })
    }

    fn cargo_home(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from("/home/test/.cargo"))
    }
}

/// A repository declaring one built file, with the cargo workspace it names
/// committed on `dev` and pushed.
fn declaring(manifest: &str) -> Fixture {
    let f = Fixture::with_manifest("Cargo.toml", manifest);
    let put = |path: &str, text: &str| {
        let full = f.root().join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    };
    put("mock/Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    put(
        "mock/crates/eng/Cargo.toml",
        "[package]\nname = \"eng\"\nversion = \"0.1.0\"\npublish = false\n\n\
         [[bin]]\nname = \"eng\"\npath = \"src/main.rs\"\n\n[[bin]]\nname = \"eng2\"\npath = \"src/two.rs\"\n",
    );
    put("mock/crates/eng/src/main.rs", "fn main() {}\n");
    put("mock/crates/eng/src/two.rs", "fn main() {}\n");
    f.git(&["add", "mock"]);
    f.git(&["commit", "--quiet", "-m", "feat: the engine"]);
    f.git(&["push", "--quiet", "origin", "dev"]);
    f
}

struct Run {
    f:        Fixture,
    calls:    Calls,
    runner:   Fake,
    forge:    Recorder,
    cache:    tempfile::TempDir,
    /// Whether the run attaches, as the workspace declaring it and no flag against it make it.
    attach:   bool,
    /// The `base_url` of the forge profile the repository is on.
    base_url: &'static str,
}

impl Run {
    fn new(calls: Calls) -> Self {
        Self::on(declaring(MANIFEST), calls)
    }

    fn on(f: Fixture, calls: Calls) -> Self {
        Run {
            f,
            calls,
            runner: Fake(RefCell::new(Vec::new())),
            forge: Recorder::default(),
            cache: tempfile::tempdir().unwrap(),
            attach: false,
            base_url: "https://forge.test",
        }
    }

    fn release(&self) -> Result<Released, ReleaseError> {
        let tip = self.f.git(&["rev-parse", "dev"]);
        let p = published();
        let w = client(&self.forge);
        let mut s = setup(&self.runner, &w, &p, "dev");
        s.builder = &self.calls;
        s.cache = self.cache.path();
        s.attach = self.attach;
        s.profile = profile(self.base_url);
        release(
            &s,
            self.f.root(),
            Level::Patch,
            Some(&green_run(&tip)),
            false,
        )
        .map(|r| r.unwrap())
    }

    fn kept(&self) -> PathBuf {
        self.cache.path().join("release").join("x").join("v0.1.1")
    }

    /// Where the run left the remote's release line.
    fn remote_main(&self) -> String {
        let out = crate::testing::git_at(self.f.origin(), &["rev-parse", "main"]).unwrap();
        out.stdout.trim().to_string()
    }
}

fn env_of(call: &Call, key: &str) -> Option<String> {
    call.env
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
}

/// A run stopped at the build: the bump made and pushed, nothing merged,
/// tagged, released, published or kept, and no checkout left.
fn assert_stopped_at_the_bump(r: &Run, main_before: &str) {
    assert_eq!(
        r.f.git(&["log", "-1", "--format=%s", "dev"]),
        "chore: release 0.1.1"
    );
    assert_eq!(
        r.f.git(&["rev-parse", "main"]),
        main_before,
        "main is where it was"
    );
    assert_eq!(
        r.remote_main(),
        main_before,
        "the remote's main is where it was"
    );
    assert!(!r.f.git(&["tag", "--list"]).contains("v0.1.1"), "no tag");
    assert!(r.forge.releases.borrow().is_empty(), "no forge release");
    assert!(
        !r.runner.0.borrow().iter().any(|l| l.contains("publish")),
        "no publish"
    );
    assert!(
        !r.kept().join("eng-v0.1.1-x86_64-test").exists(),
        "nothing kept"
    );
    assert!(
        !r.cache.path().join("release/x/v0.1.1.build").exists(),
        "no checkout left"
    );
    assert_eq!(
        r.f.git(&["rev-parse", "dev"]),
        r.f.git(&["rev-parse", "origin/dev"])
    );
}

#[test]
fn the_command_the_environment_and_the_remaps_reach_the_builder() {
    // Mutation: dropping `--locked`, the `-p` or `--bin` pair, a cleared variable, the
    // revision variable's value, a remap or the declared rustflags fails an assert below.
    let r = Run::new(Calls::new());
    r.release().unwrap();
    let build = r.calls.made("cargo");
    assert_eq!(build.len(), 1);
    let b = &build[0];
    assert_eq!(b.args, [
        "build",
        "--release",
        "--locked",
        "-p",
        "eng",
        "--bin",
        "eng"
    ]);
    assert!(b.cwd.ends_with("checkout/mock"), "{}", b.cwd.display());
    for k in [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_RUSTFLAGS",
        "CARGO_BUILD_TARGET",
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "RUSTUP_TOOLCHAIN",
        "ENG_REVISION",
    ] {
        assert!(b.cleared.iter().any(|c| c == k), "{k} is cleared");
    }
    assert_eq!(env_of(b, "ENG_REVISION").as_deref(), Some("v0.1.1"));
    let checkout = b.cwd.parent().unwrap();
    assert_eq!(
        env_of(b, "CARGO_TARGET_DIR").unwrap(),
        checkout.join("target").to_string_lossy()
    );
    let flags = env_of(b, "CARGO_ENCODED_RUSTFLAGS").unwrap();
    assert_eq!(flags.split('\x1f').collect::<Vec<_>>(), [
        format!("--remap-path-prefix={}=/build", checkout.display()),
        "--remap-path-prefix=/home/test/.cargo=/cargo".to_string(),
        "-C".to_string(),
        "opt-level=3".to_string(),
    ]);
    // the toolchain is asked in the same directory, under the same cleared set
    let host = r.calls.made("rustc");
    assert_eq!(host[0].args, ["-vV"]);
    assert_eq!(host[0].cwd, b.cwd);
    assert_eq!(host[0].cleared, b.cleared);
}

#[test]
fn the_file_is_named_digested_kept_and_returned() {
    // Mutation: another name, a digest of anything but the bytes, or no copy fails here.
    let r = Run::new(Calls::new());
    let done = r.release().unwrap();
    assert_eq!(done.built.len(), 1);
    let b = &done.built[0];
    assert_eq!(b.name, "eng-v0.1.1-x86_64-test");
    assert_eq!((b.bin.as_str(), b.pin_key.as_str()), ("eng", "eng_built"));
    assert_eq!(b.target, "x86_64-test");
    assert_eq!(b.sha256, built_build::sha256_hex(BYTES));
    assert_eq!(b.kept, r.kept().join("eng-v0.1.1-x86_64-test"));
    assert_eq!(std::fs::read(&b.kept).unwrap(), BYTES);
    assert!(
        !r.cache.path().join("release/x/v0.1.1.build").exists(),
        "the checkout is gone"
    );
}

#[test]
fn the_file_is_run_with_its_answers_and_taken_where_it_holds_the_tag() {
    // Mutation: not running the file, running it with other arguments, or not
    // reading its output fails the first asserts; the cases below fail the checks.
    let r = Run::new(Calls::new());
    r.release().unwrap();
    let ran: Vec<Call> = r
        .calls
        .log
        .borrow()
        .iter()
        .filter(|c| c.program.ends_with("target/release/eng"))
        .cloned()
        .collect();
    assert_eq!(ran.len(), 1);
    assert!(ran[0].cleared.is_empty() && ran[0].env.is_empty());
    assert_eq!(ran[0].args, ["--version"]);
}

#[test]
fn a_file_that_exits_nonzero_or_lacks_the_tag_is_refused_and_the_run_stops_at_the_bump() {
    // Mutation: ignoring the exit status, or accepting an output without the tag as a word
    // of its own (the tag as a prefix of another), lets the release go on.
    for (exit, prints) in
        [(1, "eng v0.1.1\n"), (0, "eng v0.1.0\n"), (0, "eng v0.1.1-rc.1\n"), (0, "")]
    {
        let mut calls = Calls::new();
        calls.exit = exit;
        calls.prints = prints.into();
        let r = Run::new(calls);
        let main_before = r.f.git(&["rev-parse", "main"]);
        let err = r.release().unwrap_err();
        assert!(
            matches!(&err, ReleaseError::Built(BuildError::Refused { bin, .. }) if bin == "eng"),
            "{exit} {prints:?}: {err}"
        );
        assert_stopped_at_the_bump(&r, &main_before);
    }
}

#[test]
fn a_build_that_fails_stops_the_run_leaving_the_bump_and_says_why() {
    // Mutation: a failed build that goes on to merge and tag fails the asserts of the stop.
    let mut calls = Calls::new();
    calls.fails = true;
    let r = Run::new(calls);
    let main_before = r.f.git(&["rev-parse", "main"]);
    let err = r.release().unwrap_err();
    assert!(
        matches!(&err, ReleaseError::Built(BuildError::Failed { log, .. }) if log.contains("the build is broken")),
        "{err}"
    );
    assert_stopped_at_the_bump(&r, &main_before);
}

#[test]
fn a_declaration_with_no_revision_variable_sets_and_clears_none() {
    // Mutation: setting a variable named after nothing, or clearing the empty name, fails here.
    let plain = MANIFEST
        .replace("revision_var = \"ENG_REVISION\"\n", "")
        .replace("answers = [\"--version\"]\n", "");
    let r = Run::on(declaring(&plain), Calls::new());
    r.release().unwrap();
    let b = &r.calls.made("cargo")[0];
    assert_eq!(b.env.len(), 2, "{:?}", b.env);
    assert!(!b.cleared.iter().any(|c| c.is_empty() || c.contains("ENG")));
    // and a file declaring no answers is not run
    assert_eq!(r.calls.log.borrow().len(), 2);
}

#[test]
fn a_merge_that_does_not_merge_cleanly_is_refused_before_any_build() {
    // Mutation: building from the trunk when the merge has no tree runs the builder here.
    // The check refuses a release line with commits past its tag before this step is
    // reached, so the step is called alone, on a release line that conflicts with the trunk.
    let f = declaring(MANIFEST);
    f.git(&["switch", "--quiet", "main"]);
    std::fs::write(f.root().join("lib.rs"), "// another").unwrap();
    f.git(&["add", "lib.rs"]);
    f.git(&["commit", "--quiet", "-m", "feat: the other side"]);
    f.git(&["switch", "--quiet", "dev"]);
    let r = Run::on(f, Calls::new());
    let plan = plan::plan(
        r.f.root(),
        "x",
        homma_api::Markers::defaults(),
        "dev",
        Level::Patch,
        "d",
    )
    .unwrap();
    let p = published();
    let w = client(&r.forge);
    let mut s = setup(&r.runner, &w, &p, "dev");
    s.builder = &r.calls;
    s.cache = r.cache.path();
    let err = built_build::step_build(&s, r.f.root(), &plan, None).unwrap_err();
    assert!(matches!(err, ReleaseError::Git(_)), "{err}");
    assert!(r.calls.log.borrow().is_empty(), "nothing was built");
    assert!(
        !r.cache.path().join("release").exists(),
        "nothing was checked out"
    );
}

#[test]
fn step_five_refuses_a_merge_of_another_tree_and_tags_nothing() {
    // Mutation: dropping the comparison of the merge's tree with the built one merges,
    // pushes and tags.
    let f = declaring(MANIFEST);
    let r = Run::on(f, Calls::new());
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
    let main_before = f.git(&["rev-parse", "main"]);
    let p = published();
    let w = client(&r.forge);
    let s = setup(&r.runner, &w, &p, "dev");
    // the merge makes the trunk's tree, since the release line holds nothing the trunk lacks
    let wrong = f.git(&["rev-parse", "main^{tree}"]);
    let built = built_build::BuiltRun {
        tree:  wrong,
        files: Vec::new(),
    };
    let err = step_merge_and_tag(&s, f.root(), &plan, None, Some(&built)).unwrap_err();
    assert!(matches!(err, ReleaseError::NotBuilt { .. }), "{err}");
    assert_eq!(
        f.git(&["rev-parse", "main"]),
        main_before,
        "main is back where it was"
    );
    assert_eq!(r.remote_main(), main_before, "nothing was pushed");
    assert!(!f.git(&["tag", "--list"]).contains("v0.1.1"));
    assert_eq!(
        git::current_branch(f.root()).unwrap().as_deref(),
        Some("dev")
    );
    assert!(git::is_clean(f.root()).unwrap());
}

#[test]
fn a_repository_declaring_nothing_calls_no_builder() {
    // Mutation: a build attempted for no declaration records a call here.
    let r = Run::on(Fixture::new(), Calls::new());
    let done = r.release().unwrap();
    assert!(done.built.is_empty());
    assert!(r.calls.log.borrow().is_empty());
    assert!(!r.cache.path().join("release").exists());
}

#[path = "run_attach_tests.rs"]
mod attach;

#[path = "run_built_refusal_tests.rs"]
mod refusal;

#[cfg(unix)]
#[path = "run_built_rows_tests.rs"]
mod rows;

#[cfg(unix)]
#[path = "run_engine_pin_tests.rs"]
mod engine_pin;

#[cfg(unix)]
#[path = "run_finish_tests.rs"]
mod finish;
