//! The bytes of a file the release builds really, in a fixture repository: the
//! path of the checkout it was built in, and the cargo home's, are not in it,
//! with one dependency outside the fixture's root and one in the cargo home.

use std::path::{Path, PathBuf};

use super::*;
use crate::release::sh;

/// The toolchain of this repository, so the fixture builds under one that is installed.
const TOOLCHAIN: &str = include_str!("../../../../rust-toolchain.toml");

/// The real builder with one cargo home of the test's own, the one the build reads
/// its dependencies from and remaps.
struct Homed(PathBuf);

impl Builder for Homed {
    fn run(
        &self,
        cwd: &Path,
        program: &str,
        args: &[&str],
        cleared: &[String],
        env: &[(&str, &str)],
    ) -> Result<sh::Output, sh::Spawn> {
        let home = self.0.to_string_lossy().into_owned();
        let mut env = env.to_vec();
        env.push(("CARGO_HOME", &home));
        RealBuild.run(cwd, program, args, cleared, &env)
    }

    fn cargo_home(&self) -> Result<PathBuf, String> {
        Ok(self.0.clone())
    }
}

fn put(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().unwrap()).unwrap();
    std::fs::write(full, text).unwrap();
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = crate::testing::git_at(root, args).unwrap();
    assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    out.stdout.trim().to_string()
}

fn holds(bytes: &[u8], needle: &str) -> bool {
    bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
}

/// A repository whose `app` is a cargo workspace holding `eng`, which depends on
/// `outdep`, a sibling of `app` in the repository and so outside the workspace's
/// root, and on `homedep`, which lives in the cargo home.
fn fixture(repo: &Path, home: &Path) {
    put(repo, "rust-toolchain.toml", TOOLCHAIN);
    put(
        repo,
        "app/Cargo.toml",
        "[workspace]\nmembers = [\"eng\"]\nresolver = \"2\"\n",
    );
    put(
        repo,
        "app/.cargo/config.toml",
        &format!(
            "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"{}\"\n",
            home.join("vendor").display()
        ),
    );
    put(
        repo,
        "app/Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"eng\"\nversion = \"0.1.0\"\ndependencies = [\n \"homedep\",\n \"outdep\",\n]\n\n\
         [[package]]\nname = \"homedep\"\nversion = \"0.1.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n\
         [[package]]\nname = \"outdep\"\nversion = \"0.1.0\"\n",
    );
    put(
        repo,
        "app/eng/Cargo.toml",
        "[package]\nname = \"eng\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n\
         outdep = { path = \"../../dep\" }\nhomedep = \"0.1.0\"\n",
    );
    put(
        repo,
        "app/eng/src/main.rs",
        "fn main() {\n    if std::env::args().count() > 5 {\n        outdep::boom();\n        homedep::boom();\n    }\n    println!(\"eng\");\n}\n",
    );
    put(
        repo,
        "dep/Cargo.toml",
        "[package]\nname = \"outdep\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    put(
        repo,
        "dep/src/lib.rs",
        "pub fn boom() {\n    panic!(\"outdep went wrong\");\n}\n",
    );
    put(
        home,
        "vendor/homedep/Cargo.toml",
        "[package]\nname = \"homedep\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    put(
        home,
        "vendor/homedep/src/lib.rs",
        "pub fn boom() {\n    panic!(\"homedep went wrong\");\n}\n",
    );
    put(
        home,
        "vendor/homedep/.cargo-checksum.json",
        "{\"files\":{},\"package\":null}\n",
    );
}

#[test]
fn a_real_build_holds_neither_the_checkouts_path_nor_the_cargo_homes() {
    // Mutation: dropping the checkout's remap leaves the checkout's path in the bytes beside the
    // dependency outside the root; dropping the cargo home's leaves the home's, beside the
    // dependency vendored in it; and the paths the remap makes, `/build` and `/cargo`, are
    // the control that the absence is the remap's work and not an empty search.
    let repo = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    fixture(repo.path(), home.path());
    git(repo.path(), &["init", "--quiet", "-b", "main"]);
    git(repo.path(), &["config", "user.email", "t@t"]);
    git(repo.path(), &["config", "user.name", "t"]);
    git(repo.path(), &["config", "commit.gpgsign", "false"]);
    git(repo.path(), &["add", "."]);
    git(repo.path(), &[
        "commit",
        "--quiet",
        "-m",
        "feat: the fixture",
    ]);
    let tree = git(repo.path(), &["rev-parse", "HEAD^{tree}"]);
    let declared = [Built {
        dir:          "app".into(),
        package:      "eng".into(),
        bin:          "eng".into(),
        pin_key:      "eng_built".into(),
        revision_var: None,
        rustflags:    Vec::new(),
        answers:      None,
    }];
    let work = scratch.path().join("work");
    let kept = scratch.path().join("kept");
    let built = build_in(
        &Homed(home.path().to_path_buf()),
        repo.path(),
        "v1.0.0",
        &declared,
        &tree,
        &work,
        &kept,
    )
    .unwrap();
    let bytes = std::fs::read(&built[0].kept).unwrap();
    assert_eq!(built[0].sha256, sha256_hex(&bytes));
    assert!(
        holds(&bytes, "/build/dep/src/lib.rs"),
        "the dependency outside the root is remapped"
    );
    assert!(
        holds(&bytes, "/cargo/vendor/homedep/src/lib.rs"),
        "the dependency in the cargo home is remapped"
    );
    for path in [work.join("checkout"), home.path().to_path_buf(), repo.path().to_path_buf()] {
        let path = path.to_string_lossy().into_owned();
        assert!(!holds(&bytes, &path), "the bytes hold {path}");
    }
}
