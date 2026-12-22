//! The verb over a fixture remote of its own: a repository holding annotated and lightweight
//! tags, a manifest beside layers of every kind, and the lines the verb says.

use std::path::{Path, PathBuf};

use renki_config::{StackedBuilt, Walk};

use super::*;

/// The table the rows of a release sit under.
pub(super) const BUILT: &str = "homma_built";

/// A digest the kind reads.
pub(super) const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// A full commit that is no commit of the fixture's remote.
pub(super) const OLD: &str = "1111111111111111111111111111111111111111";

pub(super) fn git(dir: &Path, args: &[&str]) -> String {
    let out = crate::release::sh::run(dir, "git", args).unwrap();
    assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    out.stdout.trim().to_string()
}

/// A bare remote, a clone to make tags in, a repository's own directory, and the scratch
/// directory the verb is given.
pub(super) struct Rig {
    remote:      tempfile::TempDir,
    made:        tempfile::TempDir,
    pub repo:    tempfile::TempDir,
    pub scratch: tempfile::TempDir,
    pub head:    String,
}

/// The row of `target` in the form the tag holds it, a target with a dot one quoted segment.
pub(super) fn row(target: &str, rev: &str, url: Option<&str>) -> String {
    let segment = if target.contains('.') { format!("\"{target}\"") } else { target.to_owned() };
    let mut text = format!("[{BUILT}.{segment}]\nrev = \"{rev}\"\n");
    if let Some(url) = url {
        text.push_str(&format!("url = \"{url}\"\n"));
    }
    text.push_str(&format!("sha256 = \"{DIGEST}\"\n"));
    text
}

pub(super) fn https(file: &str) -> String {
    format!("https://forge.test/o/x/releases/download/0.4.0/eng-{file}")
}

impl Rig {
    pub(super) fn new() -> Rig {
        let remote = tempfile::tempdir().unwrap();
        let made = tempfile::tempdir().unwrap();
        git(remote.path(), &["init", "--quiet", "--bare"]);
        git(made.path(), &["init", "--quiet", "-b", "main"]);
        git(made.path(), &["config", "user.email", "t@t"]);
        git(made.path(), &["config", "user.name", "t"]);
        git(made.path(), &["config", "tag.gpgsign", "false"]);
        git(made.path(), &["config", "commit.gpgsign", "false"]);
        std::fs::write(made.path().join("f"), "x").unwrap();
        git(made.path(), &["add", "f"]);
        git(made.path(), &["commit", "--quiet", "-m", "feat: first"]);
        let head = git(made.path(), &["rev-parse", "HEAD"]);
        git(made.path(), &[
            "remote",
            "add",
            "origin",
            remote.path().to_str().unwrap(),
        ]);
        git(made.path(), &["push", "--quiet", "origin", "main"]);
        Rig {
            remote,
            made,
            repo: tempfile::tempdir().unwrap(),
            scratch: tempfile::tempdir().unwrap(),
            head,
        }
    }

    /// An annotated tag `name` on the head, its message the name and then `rows`.
    pub(super) fn annotated(&self, name: &str, rows: &str) {
        let message = format!("{name}\n\n{rows}");
        git(self.made.path(), &["tag", "-a", name, "-m", &message]);
        git(self.made.path(), &[
            "push",
            "--quiet",
            "origin",
            &format!("refs/tags/{name}"),
        ]);
    }

    /// An annotated tag `name` on the head as git signs one: its message the name and then `rows`,
    /// and a signature block after it, made with no key by writing the tag object whole.
    pub(super) fn signed(&self, name: &str, rows: &str) {
        let object = format!(
            "object {}\ntype commit\ntag {name}\ntagger t <t@t> 0 +0000\n\n{name}\n\n{rows}-----BEGIN \
             PGP SIGNATURE-----\n\niQEzBAABCAAdFiEE\n-----END PGP SIGNATURE-----\n",
            self.head
        );
        let file = self.made.path().join(".git").join("signed-tag-object");
        std::fs::write(&file, object).unwrap();
        let made = git(self.made.path(), &[
            "hash-object",
            "-t",
            "tag",
            "-w",
            file.to_str().unwrap(),
        ]);
        git(self.made.path(), &[
            "update-ref",
            &format!("refs/tags/{name}"),
            &made,
        ]);
        git(self.made.path(), &[
            "push",
            "--quiet",
            "origin",
            &format!("refs/tags/{name}"),
        ]);
    }

    pub(super) fn lightweight(&self, name: &str) {
        git(self.made.path(), &["tag", name]);
        git(self.made.path(), &[
            "push",
            "--quiet",
            "origin",
            &format!("refs/tags/{name}"),
        ]);
    }

    pub(super) fn url(&self) -> String {
        format!("file://{}", self.remote.path().display())
    }

    pub(super) fn manifest(&self) -> PathBuf {
        self.repo.path().join("homma.toml")
    }

    pub(super) fn write(&self, name: &str, text: &str) {
        std::fs::write(self.repo.path().join(name), text).unwrap();
    }

    pub(super) fn text(&self, name: &str) -> String {
        std::fs::read_to_string(self.repo.path().join(name)).unwrap()
    }

    /// The verb asked for `release` of the fixture remote.
    pub(super) fn pin(&self, release: &str) -> Result<Moved, Refusal> {
        self.ask(Some(release), Some(&self.url()))
    }

    /// The verb asked for what is given.
    pub(super) fn ask(&self, release: Option<&str>, url: Option<&str>) -> Result<Moved, Refusal> {
        let manifest = self.manifest();
        run(&Asked {
            manifest: &manifest,
            release,
            url,
            scratch: self.scratch.path(),
        })
    }

    /// Nothing is left of the scratch repository.
    pub(super) fn scratch_is_empty(&self) -> bool {
        std::fs::read_dir(self.scratch.path())
            .unwrap()
            .next()
            .is_none()
    }

    /// Every row the launcher library reads from the manifest and its layers: target and commit.
    pub(super) fn rows_read(&self) -> Vec<(String, String)> {
        let manifest = self.manifest();
        renki::with_manifest(&manifest, |stack| {
            let mut walk = StackedBuilt::new(stack, KEYS.built);
            let mut rows = Vec::new();
            while let Some(step) = walk.step().map_or(None, Some) {
                let (_, target, row) = Result::from(step).map_err(|e| e.to_string())?;
                rows.push((target.to_string(), row.rev().to_string()));
            }
            Ok(rows)
        })
        .unwrap()
    }
}

const TAG_PIN: &str = "# the engine\nhomma_tag = \"0.3.0\"\n\n[other]\nkey = 1 # kept\n";
const LINUX: &str = "x86_64-unknown-linux-gnu";

#[test]
fn a_tag_pin_is_rewritten_in_its_own_key_with_the_rows_of_the_release() {
    // Mutation: the pin written under `homma_version`, the rows not written, or a row's field left
    // out fails the text and the read back.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, Some(&https("a"))));
    rig.write("homma.toml", TAG_PIN);
    let moved = rig.pin("0.4.0").unwrap();
    assert_eq!(moved.notes, []);
    assert_eq!(
        moved.said.as_deref(),
        Some("homma engine pin: moved homma_tag to 0.4.0, with rows for x86_64-unknown-linux-gnu")
    );
    let text = rig.text("homma.toml");
    assert!(text.contains("homma_tag = \"0.4.0\""), "{text}");
    assert!(!text.contains("homma_version"), "{text}");
    assert_eq!(rig.rows_read(), [(LINUX.to_owned(), rig.head.clone())]);
    assert!(
        text.contains(&https("a")) && text.contains(DIGEST),
        "{text}"
    );
    assert!(rig.scratch_is_empty());
}

#[test]
fn a_signed_tag_gives_its_rows_as_an_unsigned_one_does() {
    // Mutation: a message read with its signature block, which is no table, fails the first call.
    let signed = Rig::new();
    signed.signed("0.4.0", &row(LINUX, &signed.head, Some(&https("a"))));
    signed.write("homma.toml", TAG_PIN);
    let moved = signed.pin("0.4.0").unwrap();
    let unsigned = Rig::new();
    unsigned.annotated("0.4.0", &row(LINUX, &unsigned.head, Some(&https("a"))));
    unsigned.write("homma.toml", TAG_PIN);
    assert_eq!(unsigned.pin("0.4.0").unwrap(), moved);
    assert_eq!(signed.rows_read(), [(
        LINUX.to_owned(),
        signed.head.clone()
    )]);
    assert!(!signed.text("homma.toml").contains("SIGNATURE"));
}

#[test]
fn a_version_pin_is_rewritten_in_its_own_key() {
    // Mutation: a version pin rewritten under `homma_tag` fails the text.
    let rig = Rig::new();
    rig.annotated(
        "0.4.0",
        &row("aarch64-apple-darwin", &rig.head, Some(&https("b"))),
    );
    rig.write("homma.toml", "homma_version = \"0.3.0\"\n");
    rig.pin("0.4.0").unwrap();
    let text = rig.text("homma.toml");
    assert!(text.starts_with("homma_version = \"0.4.0\"\n"), "{text}");
    assert!(!text.contains("homma_tag"), "{text}");
    assert_eq!(rig.rows_read().len(), 1);
}

#[test]
fn a_candidate_is_written_where_it_is_named() {
    // Mutation: a version refused for its pre-release part, or the pin left at its old value,
    // fails here.
    let rig = Rig::new();
    rig.annotated("0.5.0-rc.1", &row(LINUX, &rig.head, Some(&https("c"))));
    rig.write("homma.toml", "homma_version = \"0.4.0\"\n");
    rig.pin("0.5.0-rc.1").unwrap();
    assert!(
        rig.text("homma.toml")
            .starts_with("homma_version = \"0.5.0-rc.1\"\n")
    );
}

#[test]
fn every_byte_outside_the_keys_written_is_kept() {
    // Mutation: a manifest rewritten whole, a comment or an other table dropped or moved fails
    // here; so does a row written anywhere but after the manifest's last pair.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, Some(&https("a"))));
    rig.write("homma.toml", TAG_PIN);
    rig.pin("0.4.0").unwrap();
    let text = rig.text("homma.toml");
    let kept = TAG_PIN.replace("0.3.0", "0.4.0");
    assert!(text.starts_with(&kept), "{text}");
    let tail = text.strip_prefix(&kept).unwrap();
    assert!(
        tail.starts_with("\n[homma_built.x86_64-unknown-linux-gnu]\n"),
        "{tail:?}"
    );
    // the control: past the kept bytes, the header and the three fields of the row and nothing else
    let lines: Vec<_> = tail.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 4, "{tail}");
}

#[test]
fn a_row_of_a_target_the_release_lacks_is_left_and_named() {
    // Mutation: the row taken out, rewritten, or left unnamed fails here.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, Some(&https("a"))));
    let old = row("aarch64-apple-darwin", OLD, Some("https://old.test/f"));
    rig.write("homma.toml", &format!("homma_tag = \"0.3.0\"\n\n{old}"));
    let moved = rig.pin("0.4.0").unwrap();
    assert_eq!(moved.notes, [Note::Left {
        target:  "aarch64-apple-darwin".into(),
        rev:     OLD.into(),
        release: "0.4.0".into(),
    }]);
    assert!(rig.text("homma.toml").contains(&old));
    let mut read = rig.rows_read();
    read.sort();
    assert_eq!(read, [
        ("aarch64-apple-darwin".to_owned(), OLD.to_owned()),
        (LINUX.to_owned(), rig.head.clone())
    ]);
    // the control: a row already of the release's commit is no stale row and is not named
    let fresh = Rig::new();
    fresh.annotated("0.4.0", &row(LINUX, &fresh.head, Some(&https("a"))));
    let same = row(
        "aarch64-apple-darwin",
        &fresh.head,
        Some("https://old.test/f"),
    );
    fresh.write("homma.toml", &format!("homma_tag = \"0.3.0\"\n\n{same}"));
    assert_eq!(fresh.pin("0.4.0").unwrap().notes, []);
}

#[test]
fn the_local_file_is_unchanged() {
    // Mutation: a verb that writes the layer holding a row of the same target, or the layer
    // that holds nothing, changes its bytes.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, Some(&https("a"))));
    rig.write("homma.toml", TAG_PIN);
    let local = format!("# mine\n{}", row(LINUX, OLD, Some("file:///opt/eng")));
    rig.write("homma.local.toml", &local);
    rig.pin("0.4.0").unwrap();
    assert_eq!(rig.text("homma.local.toml"), local);
    assert!(rig.text("homma.toml").contains(&https("a")));
}

#[test]
fn a_release_with_no_whole_row_moves_the_pin_alone() {
    // Mutation: a row without `url` written, or the pin held back, fails here.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, None));
    rig.write("homma.toml", TAG_PIN);
    let moved = rig.pin("0.4.0").unwrap();
    assert_eq!(moved.notes, [Note::NoUrl {
        target:  LINUX.into(),
        release: "0.4.0".into(),
    }]);
    assert_eq!(
        moved.said.as_deref(),
        Some("homma engine pin: moved homma_tag to 0.4.0")
    );
    assert_eq!(rig.text("homma.toml"), TAG_PIN.replace("0.3.0", "0.4.0"));
}

#[test]
fn a_row_with_no_url_is_named_and_the_rows_after_it_are_written() {
    // Mutation: a walk that ends at the first row with no `url` writes none of the rows after it.
    let rig = Rig::new();
    let rows = format!(
        "{}{}",
        row(LINUX, &rig.head, None),
        row("aarch64-apple-darwin", &rig.head, Some(&https("b")))
    );
    rig.annotated("0.4.0", &rows);
    rig.write("homma.toml", TAG_PIN);
    let moved = rig.pin("0.4.0").unwrap();
    assert_eq!(moved.notes.len(), 1);
    assert_eq!(rig.rows_read(), [(
        "aarch64-apple-darwin".to_owned(),
        rig.head.clone()
    )]);
}

#[test]
fn a_lightweight_tag_holds_no_rows_and_moves_the_pin_alone() {
    // Mutation: a lightweight tag read for a message, or refused, fails here.
    let rig = Rig::new();
    rig.lightweight("0.4.0");
    rig.write("homma.toml", TAG_PIN);
    let moved = rig.pin("0.4.0").unwrap();
    assert_eq!(moved.notes, []);
    assert_eq!(rig.text("homma.toml"), TAG_PIN.replace("0.3.0", "0.4.0"));
    assert!(rig.scratch_is_empty());
}

#[test]
fn a_second_call_writes_and_says_nothing() {
    // Mutation: a pin or a row rewritten where it already is the release's changes the bytes or
    // says a line.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, Some(&https("a"))));
    rig.write("homma.toml", "homma_tag = '0.3.0'\n");
    assert!(rig.pin("0.4.0").unwrap().said.is_some());
    // the repository's own quoting of what already is the release's is not rewritten
    let once = rig.text("homma.toml").replace("\"0.4.0\"", "'0.4.0'");
    assert!(once.contains("homma_tag = '0.4.0'"), "{once}");
    rig.write("homma.toml", &once);
    let stamp = std::fs::metadata(rig.manifest())
        .unwrap()
        .modified()
        .unwrap();
    let again = rig.pin("0.4.0").unwrap();
    assert_eq!(again, Moved {
        notes: vec![],
        said:  None,
    });
    assert_eq!(rig.text("homma.toml"), once);
    assert_eq!(
        std::fs::metadata(rig.manifest())
            .unwrap()
            .modified()
            .unwrap(),
        stamp
    );
}

#[test]
fn the_lock_is_untouched_and_nothing_is_committed() {
    // Mutation: a verb that rewrites the lock or commits what it wrote fails here.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, Some(&https("a"))));
    let dir = rig.repo.path();
    git(dir, &["init", "--quiet", "-b", "main"]);
    git(dir, &["config", "user.email", "t@t"]);
    git(dir, &["config", "user.name", "t"]);
    git(dir, &["config", "commit.gpgsign", "false"]);
    rig.write("homma.toml", TAG_PIN);
    rig.write("homma.lock", "locked = true\n");
    git(dir, &["add", "homma.toml", "homma.lock"]);
    git(dir, &["commit", "--quiet", "-m", "chore: pin"]);
    let head = git(dir, &["rev-parse", "HEAD"]);
    rig.pin("0.4.0").unwrap();
    assert_eq!(git(dir, &["rev-parse", "HEAD"]), head);
    assert_eq!(rig.text("homma.lock"), "locked = true\n");
    assert_eq!(git(dir, &["status", "--porcelain"]), "M homma.toml");
}

#[test]
fn a_target_with_a_dot_is_written_as_one_quoted_segment_and_read_back_as_one_target() {
    // Mutation: a target spelt bare in the key splits at its dot into a table of tables, and the
    // walk reads a row of `thumbv8m` with a field `main-none-eabi`; a target quoted everywhere
    // fails the control.
    let rig = Rig::new();
    let dotted = "thumbv8m.main-none-eabi";
    let rows = format!(
        "{}{}",
        row(dotted, &rig.head, Some(&https("m"))),
        row(LINUX, &rig.head, Some(&https("a")))
    );
    rig.annotated("0.4.0", &rows);
    rig.write("homma.toml", TAG_PIN);
    let moved = rig.pin("0.4.0").unwrap();
    assert!(
        moved
            .said
            .unwrap()
            .ends_with("thumbv8m.main-none-eabi, x86_64-unknown-linux-gnu")
    );
    let text = rig.text("homma.toml");
    assert!(
        text.contains("[homma_built.\"thumbv8m.main-none-eabi\"]"),
        "{text}"
    );
    assert!(
        text.contains("[homma_built.x86_64-unknown-linux-gnu]"),
        "{text}"
    );
    assert_eq!(rig.rows_read(), [
        (dotted.to_owned(), rig.head.clone()),
        (LINUX.to_owned(), rig.head.clone())
    ]);
}
