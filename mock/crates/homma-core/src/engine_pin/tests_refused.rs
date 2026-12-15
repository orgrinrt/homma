//! What the verb refuses, one test each: the line it says, the manifest's bytes as they were, and
//! no scratch repository left behind.

use super::tests::{BUILT, DIGEST, OLD, Rig, git, https, row};
use super::*;

const LINUX: &str = "x86_64-unknown-linux-gnu";
const TAG_PIN: &str = "# the engine\nhomma_tag = \"0.3.0\"\n";

/// The refusal of `ask`, with the manifest as it was and the scratch directory empty.
fn refused(rig: &Rig, release: Option<&str>, url: Option<&str>) -> Refusal {
    let before = std::fs::read(rig.manifest()).ok();
    let err = rig.ask(release, url).unwrap_err();
    assert_eq!(std::fs::read(rig.manifest()).ok(), before, "{err}");
    assert!(rig.scratch_is_empty(), "{err}");
    err
}

/// The same asked of the fixture's own url for the release `0.4.0`.
fn refused_of_remote(rig: &Rig) -> Refusal {
    refused(rig, Some("0.4.0"), Some(&rig.url()))
}

fn rig_with(manifest: &str) -> Rig {
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, Some(&https("a"))));
    rig.write("homma.toml", manifest);
    rig
}

#[test]
fn no_release_is_refused() {
    // Mutation: a verb that goes on with no release, or reads an empty one, fails here.
    let rig = rig_with(TAG_PIN);
    assert_eq!(refused(&rig, None, Some(&rig.url())), Refusal::NoRelease);
    assert_eq!(
        refused(&rig, Some(""), Some(&rig.url())),
        Refusal::NoRelease
    );
    assert_eq!(
        Refusal::NoRelease.to_string(),
        "homma engine pin: name the release to move the pin to"
    );
}

#[test]
fn a_manifest_that_pins_no_engine_is_refused() {
    // Mutation: a manifest with no pin that gets a pin written, or a missing manifest that is
    // made, fails here.
    let rig = rig_with("[other]\nkey = 1\n");
    assert_eq!(refused_of_remote(&rig), Refusal::NoPin);
    std::fs::remove_file(rig.manifest()).unwrap();
    assert_eq!(refused_of_remote(&rig), Refusal::NoPin);
    assert!(!rig.manifest().exists());
    assert_eq!(
        Refusal::NoPin.to_string(),
        "homma engine pin: the manifest pins no engine; set `homma_tag` or `homma_version` to a \
         release"
    );
}

#[test]
fn a_manifest_that_cannot_be_read_is_refused_as_unread_and_not_as_pinning_none() {
    // Mutation: a manifest the launcher library cannot read taken for one with no pin fails here;
    // the control: the manifest's own text, mended, is moved.
    let rig = rig_with("homma_tag = [\n");
    match refused_of_remote(&rig) {
        Refusal::Unread {
            why,
        } => assert!(!why.is_empty() && !why.contains('\n'), "{why}"),
        other => panic!("{other}"),
    }
    assert_eq!(rig.text("homma.toml"), "homma_tag = [\n");
    let said = Refusal::Unread {
        why: "no way".into(),
    }
    .to_string();
    assert_eq!(
        said,
        "homma engine pin: the manifest could not be read: no way"
    );
    rig.write("homma.toml", TAG_PIN);
    assert!(rig.pin("0.4.0").is_ok());
}

#[test]
fn a_range_a_branch_and_a_revision_pin_are_refused_in_every_form() {
    // Mutation: a form moved that is not a tag or a version pin, or a short revision taken for
    // none, fails the matching line.
    let cases = [
        ("homma_version = \"^0.4\"\n", "a range", "^0.4"),
        (
            "homma_version = \">=0.4, <0.6\"\n",
            "a range",
            ">=0.4, <0.6",
        ),
        ("homma_branch = \"main\"\n", "a branch", "main"),
        (
            "homma_rev = \"0123456789abcdef0123456789abcdef01234567\"\n",
            "a revision",
            "0123456789abcdef0123456789abcdef01234567",
        ),
        ("homma_rev = \"0123abc\"\n", "a revision", "0123abc"),
    ];
    for (text, form, value) in cases {
        let rig = rig_with(text);
        match refused_of_remote(&rig) {
            Refusal::Form {
                form: got,
                value: v,
            } => {
                assert_eq!(got, form, "{text}");
                assert_eq!(v, value, "{text}");
            },
            other => panic!("{text}: {other}"),
        }
    }
}

#[test]
fn a_pin_of_the_local_file_is_refused_naming_it() {
    // Mutation: the manifest's own pin moved while the local file's runs fails here.
    let rig = rig_with(TAG_PIN);
    rig.write("homma.local.toml", "homma_tag = \"0.9.0\"\n");
    match refused_of_remote(&rig) {
        Refusal::PinUntracked {
            file,
        } => assert!(file.ends_with("homma.local.toml"), "{file}"),
        other => panic!("{other}"),
    }
    assert_eq!(rig.text("homma.local.toml"), "homma_tag = \"0.9.0\"\n");
}

/// The line the verb says of a pin held by the layer `file` above the manifest, whole.
fn pin_above_line(file: &str) -> String {
    format!(
        "homma engine pin: the pin is held by {file}, a layer above the manifest that the \
         untracked words do not name, which the launcher reads over the manifest's; move the pin \
         into the manifest or out of that layer"
    )
}

/// The line the verb says of the row of `target` held by the layer `file` above the manifest,
/// whole.
fn row_above_line(target: &str, file: &str) -> String {
    format!(
        "homma engine pin: the row for {target} is held by {file}, a layer above the manifest \
         that the untracked words do not name, which the launcher reads over the manifest's; \
         move the row into the manifest or out of that layer"
    )
}

/// The layer above the manifest the pin is refused for, with the line the verb prints.
fn pin_above(rig: &Rig) -> (String, String) {
    let refusal = refused_of_remote(rig);
    match &refusal {
        Refusal::PinAbove {
            file,
        } => {
            assert!(file.ends_with("homma.team.toml"), "{file}");
            (file.clone(), refusal.to_string())
        },
        other => panic!("{other}"),
    }
}

/// The layer above the manifest the row of the linux target is refused for, with the line the
/// verb prints.
fn row_above(rig: &Rig) -> (String, String) {
    let refusal = refused_of_remote(rig);
    match &refusal {
        Refusal::RowAbove {
            target,
            file,
        } => {
            assert_eq!(target, LINUX);
            assert!(file.ends_with("homma.team.toml"), "{file}");
            (file.clone(), refusal.to_string())
        },
        other => panic!("{other}"),
    }
}

/// `homma.team.toml` made a file of a git repository that git ignores.
fn ignored_by_git(rig: &Rig) {
    git(rig.repo.path(), &["init", "--quiet"]);
    rig.write(".gitignore", "homma.team.toml\n");
    git(rig.repo.path(), &[
        "check-ignore",
        "--quiet",
        "homma.team.toml",
    ]);
}

#[test]
fn a_pin_of_a_tracked_overlay_is_refused_naming_its_file() {
    // Mutation: the base's pin moved while a layer above it runs, the refusal naming the base, or
    // the old words, or a line naming git, fails the line here; the control: the same layer
    // holding no pin refuses nothing.
    let rig = rig_with(TAG_PIN);
    rig.write("homma.team.toml", "homma_tag = \"0.9.0\"\n");
    git(rig.repo.path(), &["init", "--quiet"]);
    git(rig.repo.path(), &["add", "homma.team.toml"]);
    let (file, said) = pin_above(&rig);
    assert_eq!(said, pin_above_line(&file));
    assert!(!said.replace(&file, "").contains("git"), "{said}");
    rig.write("homma.team.toml", "[other]\nkey = 2\n");
    assert!(rig.pin("0.4.0").is_ok());
}

#[test]
fn a_pin_of_a_layer_git_ignores_and_the_words_do_not_name_is_refused_with_the_same_line() {
    // Mutation: a judgement that asks git, and lets a layer git ignores through, fails here; the
    // control: the layer is ignored by git, and the line is the one a layer git tracks gets.
    let rig = rig_with(TAG_PIN);
    rig.write("homma.team.toml", "homma_tag = \"0.9.0\"\n");
    ignored_by_git(&rig);
    let (file, said) = pin_above(&rig);
    assert_eq!(said, pin_above_line(&file));
    assert_eq!(rig.text("homma.toml"), TAG_PIN);
}

#[test]
fn a_row_of_a_tracked_overlay_is_refused_naming_its_file() {
    // Mutation: the base's row written while a layer above it holds the target's row, the old
    // words, or a line naming git, fails the line here; the control: a row of a target the release
    // names no row for sits in the same layer and refuses nothing.
    let rig = rig_with(TAG_PIN);
    let layer = row(LINUX, OLD, Some("https://team.test/f"));
    rig.write("homma.team.toml", &layer);
    git(rig.repo.path(), &["init", "--quiet"]);
    git(rig.repo.path(), &["add", "homma.team.toml"]);
    let (file, said) = row_above(&rig);
    assert_eq!(said, row_above_line(LINUX, &file));
    assert!(!said.replace(&file, "").contains("git"), "{said}");
    rig.write(
        "homma.team.toml",
        &row("aarch64-apple-darwin", OLD, Some("https://team.test/f")),
    );
    assert!(rig.pin("0.4.0").is_ok());
}

#[test]
fn a_row_of_a_layer_git_ignores_and_the_words_do_not_name_is_refused_with_the_same_line() {
    // Mutation: a judgement that asks git, and lets a layer git ignores through, fails here; the
    // control: the layer is ignored by git, and the line is the one a layer git tracks gets.
    let rig = rig_with(TAG_PIN);
    rig.write(
        "homma.team.toml",
        &row(LINUX, OLD, Some("https://team.test/f")),
    );
    ignored_by_git(&rig);
    let (file, said) = row_above(&rig);
    assert_eq!(said, row_above_line(LINUX, &file));
    assert_eq!(rig.text("homma.toml"), TAG_PIN);
}

#[test]
fn a_version_pin_given_what_is_no_version_is_refused() {
    // Mutation: a release written to a version pin whatever it is fails here.
    let rig = rig_with("homma_version = \"0.3.0\"\n");
    for given in ["v0.4.0", "latest", "0.4"] {
        match refused(&rig, Some(given), Some(&rig.url())) {
            Refusal::NoVersion {
                release,
                ..
            } => assert_eq!(release, given),
            other => panic!("{given}: {other}"),
        }
    }
    // the control: a tag pin takes a release that is no version
    let tagged = rig_with(TAG_PIN);
    tagged.annotated("nightly", "");
    assert!(tagged.ask(Some("nightly"), Some(&tagged.url())).is_ok());
}

#[test]
fn an_engine_told_no_url_is_refused() {
    // Mutation: a url guessed from the manifest or the environment, or an empty one asked, fails.
    let rig = rig_with(TAG_PIN);
    assert_eq!(refused(&rig, Some("0.4.0"), None), Refusal::NoUrl);
    assert_eq!(refused(&rig, Some("0.4.0"), Some("")), Refusal::NoUrl);
}

#[test]
fn a_url_that_cannot_be_asked_or_lacks_the_tag_is_refused() {
    // Mutation: a fetch that is not asked of the tag alone, or a failure dropped, fails here.
    let rig = rig_with(TAG_PIN);
    match refused(&rig, Some("0.4.0"), Some("file:///nonexistent-remote")) {
        Refusal::Unasked {
            url,
            release,
            why,
        } => {
            assert_eq!(url, "file:///nonexistent-remote");
            assert_eq!(release, "0.4.0");
            assert!(!why.is_empty() && !why.contains('\n'), "{why}");
        },
        other => panic!("{other}"),
    }
    match refused(&rig, Some("9.9.9"), Some(&rig.url())) {
        Refusal::Unasked {
            release,
            ..
        } => assert_eq!(release, "9.9.9"),
        other => panic!("{other}"),
    }
}

#[test]
fn a_malformed_row_is_refused_by_the_line_of_the_kind() {
    // Mutation: a malformed row skipped as a row with no `url` is, written, or refused by words
    // of this crate's own, fails the lines.
    let cases = [
        (
            format!(
                "[{BUILT}.{LINUX}]\nrev = \"{OLD}\"\nurl = \"{}\"\n",
                https("a")
            ),
            format!("0.4.0: {BUILT}.{LINUX} has no sha256"),
        ),
        (
            format!(
                "[{BUILT}.{LINUX}]\nrev = \"{OLD}\"\nurl = \"{}\"\nsha256 = \"{DIGEST}\"\nsize = \
                 \"1\"\n",
                https("a")
            ),
            format!("0.4.0: {BUILT}.{LINUX} has size, which is none of rev, url and sha256"),
        ),
        (
            row("linux", OLD, Some(&https("a"))),
            format!("0.4.0: {BUILT}.linux: "),
        ),
        (
            format!(
                "[{BUILT}.{LINUX}]\nrev = \"abc\"\nurl = \"{}\"\nsha256 = \"{DIGEST}\"\n",
                https("a")
            ),
            format!("0.4.0: {BUILT}.{LINUX}.rev: "),
        ),
        (
            "homma_built = 1\n".to_owned(),
            format!("0.4.0: {BUILT} holds"),
        ),
    ];
    for (rows, line) in cases {
        let rig = Rig::new();
        rig.annotated("0.4.0", &rows);
        rig.write("homma.toml", TAG_PIN);
        let said = refused_of_remote(&rig).to_string();
        assert!(said.starts_with("homma engine pin: "), "{said}");
        assert!(said[18 ..].starts_with(&line), "{said}\n!= {line}");
    }
}

#[test]
fn a_row_of_another_commit_than_the_tags_is_refused() {
    // Mutation: a `rev` that is not compared with the commit the tag names fails here; the
    // control: the same row of the tag's own commit is written.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, OLD, Some(&https("a"))));
    rig.write("homma.toml", TAG_PIN);
    assert_eq!(refused_of_remote(&rig), Refusal::Rev {
        target:  LINUX.into(),
        release: "0.4.0".into(),
        rev:     OLD.into(),
        commit:  rig.head.clone(),
    });
    let own = Rig::new();
    own.annotated("0.4.0", &row(LINUX, &own.head, Some(&https("a"))));
    own.write("homma.toml", TAG_PIN);
    assert!(own.pin("0.4.0").is_ok());
}

#[test]
fn a_file_row_is_refused() {
    // Mutation: a `file:` address copied into the committed manifest fails here.
    let rig = Rig::new();
    rig.annotated("0.4.0", &row(LINUX, &rig.head, Some("file:///opt/eng/a")));
    rig.write("homma.toml", TAG_PIN);
    assert_eq!(refused_of_remote(&rig), Refusal::File {
        target:  LINUX.into(),
        release: "0.4.0".into(),
    });
}

#[test]
fn a_manifest_row_the_launcher_library_refuses_is_refused_naming_the_manifest() {
    // Mutation: a manifest whose rows cannot be read written over anyway fails here.
    let rig = rig_with(&format!("{TAG_PIN}\n[{BUILT}.{LINUX}]\nrev = \"abc\"\n"));
    match refused_of_remote(&rig) {
        Refusal::Malformed {
            whose,
            line,
        } => {
            assert!(whose.ends_with("homma.toml"), "{whose}");
            assert!(line.starts_with(&format!("{BUILT}.{LINUX}")), "{line}");
        },
        other => panic!("{other}"),
    }
}

#[test]
fn a_row_a_layer_holds_that_the_launcher_library_refuses_is_refused_naming_that_layer() {
    // Mutation: the manifest's own path named for a row a layer beside it holds fails the layers;
    // the control: a row of the manifest itself still names the manifest.
    let bad = format!("[{BUILT}.{LINUX}]\nrev = \"abc\"\n");
    for layer in ["homma.local.toml", "homma.team.toml"] {
        let rig = rig_with(&format!(
            "{TAG_PIN}\n{}",
            row(LINUX, OLD, Some(&https("a")))
        ));
        rig.write(layer, &bad);
        match refused_of_remote(&rig) {
            Refusal::Malformed {
                whose,
                line,
            } => {
                assert!(whose.ends_with(layer), "{layer}: {whose}");
                assert!(line.starts_with(&format!("{BUILT}.{LINUX}")), "{line}");
            },
            other => panic!("{other}"),
        }
    }
    let rig = rig_with(&format!("{TAG_PIN}\n{bad}"));
    rig.write("homma.team.toml", &row(LINUX, OLD, Some(&https("a"))));
    match refused_of_remote(&rig) {
        Refusal::Malformed {
            whose,
            ..
        } => assert!(whose.ends_with("homma.toml"), "{whose}"),
        other => panic!("{other}"),
    }
}
