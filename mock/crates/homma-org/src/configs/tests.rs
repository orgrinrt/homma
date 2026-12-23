//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Tests for the shared-config comparison.

use super::ecosystems::tests::ROWS;
use super::*;

const DENY: &str = "[bans]\nmultiple-versions = \"deny\"\n";
const NIGHTLY: &str = "[toolchain]\nchannel = \"nightly-2026-05-28\"\n";

/// A workspace with the canonical configs in it and repo directories to
/// compare, plus the `Root` a placement writes through.
pub(super) struct Fixture {
    _dir:          tempfile::TempDir,
    _home:         tempfile::TempDir,
    root:          Root,
    pub(super) ws: PathBuf,
}

impl Fixture {
    /// `configs` is `(tag directory, file name, body)`. An empty tag directory
    /// puts the file loose at the top level, which is the untagged case.
    ///
    /// The rows are the design's own, where the test gives none.
    pub(super) fn new(configs: &[(&str, &str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        // Resolved, because a temp dir on macOS is under `/var`, which is a
        // symlink to `/private/var`, and an unresolved root compares equal to
        // nothing beneath it.
        let ws = dir.path().canonicalize().unwrap();
        for (tag_dir, name, body) in configs {
            let at = if tag_dir.is_empty() {
                ws.join(CONFIGS_DIR)
            } else {
                ws.join(CONFIGS_DIR).join(tag_dir)
            };
            std::fs::create_dir_all(&at).unwrap();
            std::fs::write(at.join(name), body).unwrap();
        }
        let rows = ws.join(CONFIGS_DIR).join(ECOSYSTEMS_FILE);
        if !rows.exists() {
            std::fs::create_dir_all(rows.parent().unwrap()).unwrap();
            std::fs::write(rows, ROWS).unwrap();
        }
        // A real deny list, built from a home that is somewhere else, so the
        // test runs the code path that ships rather than a permissive variant
        // of it. The workspace is not under this home, so nothing here is
        // denied and the placements are the ones being tested.
        let home = tempfile::tempdir().unwrap();
        let home_abs = homma_api::AbsPath::new(home.path().canonicalize().unwrap()).unwrap();
        let abs = homma_api::AbsPath::new(ws.clone()).unwrap();
        let root = Root::new(&abs, homma_api::Denied::under_home(&home_abs)).unwrap();
        Self {
            _dir: dir,
            _home: home,
            root,
            ws,
        }
    }

    /// A repo directory under the workspace, Rust if `rust`.
    fn repo(&self, name: &str, rust: bool) -> ContainedPath {
        let at = self.ws.join(name);
        std::fs::create_dir_all(&at).unwrap();
        if rust {
            std::fs::write(at.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        }
        let abs = homma_api::AbsPath::new(at).unwrap();
        self.root.contain(&abs).unwrap()
    }

    /// Write a file inside an already-made repo, creating parents.
    fn put(&self, repo: &str, rel: &str, body: &str) {
        let at = self.ws.join(repo).join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, body).unwrap();
    }

    pub(super) fn shared(&self) -> Shared {
        Shared::read(&self.ws).unwrap()
    }

    /// Every path under a repo, sorted. What a read-only claim is checked with.
    fn listing(&self, repo: &str) -> Vec<String> {
        let base = self.ws.join(repo);
        let mut out = Vec::new();
        let mut stack = vec![base.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap() {
                let p = e.unwrap().path();
                out.push(p.strip_prefix(&base).unwrap().display().to_string());
                if p.is_dir() {
                    stack.push(p);
                }
            }
        }
        out.sort();
        out
    }
}

/// A finding of `file`, taken for the ecosystem or for none where it is empty.
fn about(file: &str, ecosystem: &str, kind: FindingKind) -> ConfigFinding {
    ConfigFinding {
        file: file.into(),
        ecosystem: (!ecosystem.is_empty()).then(|| ecosystem.into()),
        kind,
    }
}

#[test]
fn a_repo_missing_a_config_gets_it_and_the_bytes_are_the_templates() {
    // The control that matters: asserting `Placed` alone would pass on a stage
    // that reported placement and wrote nothing, which is the exact shape of a
    // fail-open. The file is read back.
    let f = Fixture::new(&[("rust_required", "deny.toml", DENY)]);
    let repo = f.repo("acre", true);
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![about(
        "deny.toml",
        "rust",
        FindingKind::Placed
    )]);
    assert_eq!(
        std::fs::read_to_string(repo.as_path().join("deny.toml")).unwrap(),
        DENY
    );
}

#[test]
fn a_repo_whose_copy_matches_is_reported_and_not_rewritten() {
    let f = Fixture::new(&[("rust_required", "deny.toml", DENY)]);
    let repo = f.repo("acre", true);
    f.put("acre", "deny.toml", DENY);
    let before = std::fs::metadata(repo.as_path().join("deny.toml"))
        .unwrap()
        .modified()
        .unwrap();
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![about(
        "deny.toml",
        "rust",
        FindingKind::Matches
    )]);
    assert_eq!(
        std::fs::metadata(repo.as_path().join("deny.toml"))
            .unwrap()
            .modified()
            .unwrap(),
        before,
        "a matching config was written over"
    );
}

#[test]
fn a_repo_whose_copy_differs_keeps_its_own_and_is_only_reported() {
    // The whole asymmetry. A difference may be deliberate, so this says so and
    // changes nothing; a stage that "fixed" it would silently undo somebody's
    // exception.
    let f = Fixture::new(&[("rust_required", "deny.toml", DENY)]);
    let repo = f.repo("acre", true);
    f.put(
        "acre",
        "deny.toml",
        "[bans]\nmultiple-versions = \"warn\"\n",
    );
    let found = ensure(&f.root, &repo, &f.shared());
    assert_eq!(found, vec![about(
        "deny.toml",
        "rust",
        FindingKind::Differs
    )]);
    assert_eq!(
        std::fs::read_to_string(repo.as_path().join("deny.toml")).unwrap(),
        "[bans]\nmultiple-versions = \"warn\"\n",
        "the repo's own config was overwritten"
    );
    assert!(
        !found[0].needs_a_human(),
        "a difference is a warning, not an error"
    );
    assert!(!found[0].blocks(), "a difference stopped a commit");
}

#[test]
fn a_difference_names_what_a_repo_does_about_it() {
    // The line prints at every session start for as long as the difference
    // stands, so it has to say what ends it. A reader told only that the copy
    // was left alone has nothing to do, and learns to skip the line.
    let line = about("deny.toml", "rust", FindingKind::Differs).to_string();
    assert!(line.contains("left as it is"), "{line}");
    assert!(line.contains("put the shared copy back"), "{line}");
    assert!(
        line.contains("carries something the shared one lacks"),
        "{line}"
    );
    assert!(line.contains("variant"), "{line}");
}

#[test]
fn a_repo_that_is_not_in_the_set_does_not_get_the_template() {
    let f = Fixture::new(&[
        ("rust_required", "deny.toml", "x\n"),
        ("any_required", "editorconfig", "y\n"),
    ]);
    let repo = f.repo("vireo-grammar-ts", false);
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![about(
        "editorconfig",
        "any",
        FindingKind::Placed
    )]);
    assert!(
        !repo.as_path().join("deny.toml").exists(),
        "a TypeScript repo was given a Rust config"
    );
}

#[test]
fn a_rust_repo_under_mock_is_recognised_too() {
    // The shape most repos here have: the cargo workspace is under `mock/`, not
    // at the root. A check for a root `Cargo.toml` alone would decide that none
    // of them are Rust.
    let f = Fixture::new(&[("rust_required", "deny.toml", "x\n")]);
    let repo = f.repo("homma", false);
    f.put("homma", "mock/Cargo.toml", "[workspace]\n");
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![about(
        "deny.toml",
        "rust",
        FindingKind::Placed
    )]);
}

#[test]
fn a_config_under_mock_satisfies_the_template() {
    // A repo that keeps its toolchain pin only under `mock/` is not missing
    // anything. Placing a second copy at the root would leave two pins that can
    // disagree, resolved by whichever is nearest the working directory.
    let f = Fixture::new(&[("rust_required", "rust-toolchain.toml", NIGHTLY)]);
    let repo = f.repo("vetch", false);
    f.put("vetch", "mock/Cargo.toml", "[workspace]\n");
    f.put("vetch", "mock/rust-toolchain.toml", NIGHTLY);
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![about(
        "rust-toolchain.toml",
        "rust",
        FindingKind::Matches
    )]);
    assert!(
        !repo.as_path().join("rust-toolchain.toml").exists(),
        "a second pin was placed at the root beside the one under mock/"
    );

    // The control, so the pass above is not a check that always says satisfied.
    let bare = f.repo("thorn", true);
    assert_eq!(ensure(&f.root, &bare, &f.shared()), vec![about(
        "rust-toolchain.toml",
        "rust",
        FindingKind::Placed
    )]);
}

#[test]
fn a_differing_copy_under_mock_is_read_from_there() {
    // The other half of satisfying paths: the comparison has to read the copy
    // it found, not the one at the root that is not there.
    let f = Fixture::new(&[("rust_required", "rust-toolchain.toml", NIGHTLY)]);
    let repo = f.repo("vetch", false);
    f.put("vetch", "mock/Cargo.toml", "[workspace]\n");
    f.put(
        "vetch",
        "mock/rust-toolchain.toml",
        "[toolchain]\nchannel = \"nightly\"\n",
    );
    assert_eq!(inspect(repo.as_path(), &f.shared()), vec![about(
        "rust-toolchain.toml",
        "rust",
        FindingKind::Differs
    )]);
}

#[test]
fn a_template_nobody_has_placed_is_reported_rather_than_spread_everywhere() {
    let f = Fixture::new(&[("", "mystery.toml", "?\n")]);
    let repo = f.repo("acre", true);
    let found = ensure(&f.root, &repo, &f.shared());
    assert_eq!(found, vec![about(
        "mystery.toml",
        "",
        FindingKind::CannotInfer
    )]);
    assert!(
        found[0].needs_a_human(),
        "an unplaceable config must reach somebody"
    );
    assert!(
        !found[0].blocks(),
        "a fault in the shared directory stopped a commit in a repo that cannot fix it"
    );
    assert!(
        !repo.as_path().join("mystery.toml").exists(),
        "a template of unknown applicability was placed anyway"
    );
}

#[test]
fn an_unknown_template_the_repo_already_has_is_not_reported() {
    // The control on the case above: this asks for a decision it does not have,
    // and once the repo has the file there is no decision left.
    let f = Fixture::new(&[("", "mystery.toml", "?\n")]);
    let repo = f.repo("acre", true);
    f.put("acre", "mystery.toml", "anything\n");
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![]);
}

#[test]
fn a_tag_directory_decides_who_wants_the_template() {
    let f = Fixture::new(&[
        ("rust_required", "deny.toml", "a\n"),
        ("deno_required", "deno-lint.json", "b\n"),
        ("any_required", "editorconfig", "c\n"),
    ]);
    let by_name = |n: &str| {
        f.shared()
            .templates
            .into_iter()
            .find(|t| t.file_name == n)
            .unwrap()
    };
    assert_eq!(by_name("deny.toml").tags, vec![Tag {
        ecosystem: "rust".into(),
        severity:  Severity::Required,
    }]);
    assert_eq!(by_name("deno-lint.json").tags[0].ecosystem, "deno");
    assert_eq!(by_name("editorconfig").tags[0].ecosystem, "any");

    // And the repo only gets the one it is in the set for.
    let rust = f.repo("acre", true);
    let placed: Vec<_> = ensure(&f.root, &rust, &f.shared())
        .into_iter()
        .map(|x| x.file)
        .collect();
    assert_eq!(placed, vec![
        "deny.toml".to_string(),
        "editorconfig".to_string()
    ]);
}

#[test]
fn a_severity_suffix_is_optional_and_required_is_the_default() {
    let f = Fixture::new(&[("rust", "deny.toml", "a\n")]);
    assert_eq!(f.shared().templates[0].tags[0].severity, Severity::Required);
    let repo = f.repo("acre", true);
    assert!(inspect(repo.as_path(), &f.shared())[0].blocks());
}

#[test]
fn a_suggested_config_is_reported_and_does_not_block() {
    // What lets a new config reach every repo before it starts refusing
    // anything.
    let f = Fixture::new(&[("rust_suggested", "clippy.toml", "a\n")]);
    let repo = f.repo("acre", true);
    let found = inspect(repo.as_path(), &f.shared());
    assert_eq!(found, vec![about(
        "clippy.toml",
        "rust",
        FindingKind::Missing(Severity::Suggested)
    )]);
    assert!(!found[0].blocks(), "a suggested config stopped a commit");
    // The control on the same shape at the other severity.
    let g = Fixture::new(&[("rust_required", "clippy.toml", "a\n")]);
    let repo = g.repo("acre", true);
    assert!(inspect(repo.as_path(), &g.shared())[0].blocks());
}

#[test]
fn the_strongest_severity_among_the_sets_a_repo_is_in_wins() {
    // A repo in both sets is held to the stronger claim, because that is the
    // one somebody made.
    let f = Fixture::new(&[("rust_required+deno_suggested", "shared.json", "a\n")]);
    let both = f.repo("hybrid", true);
    f.put("hybrid", "deno.json", "{}\n");
    assert_eq!(inspect(both.as_path(), &f.shared()), vec![about(
        "shared.json",
        "rust",
        FindingKind::Missing(Severity::Required)
    )]);
    // Only deno: the weaker claim is the only one that applies.
    let deno = f.repo("scripts", false);
    f.put("scripts", "deno.json", "{}\n");
    assert_eq!(inspect(deno.as_path(), &f.shared()), vec![about(
        "shared.json",
        "deno",
        FindingKind::Missing(Severity::Suggested)
    )]);
    // Neither: nothing to say at all.
    let other = f.repo("plain", false);
    assert_eq!(inspect(other.as_path(), &f.shared()), vec![]);
}

#[test]
fn several_templates_are_each_answered_and_the_order_is_stable() {
    let f = Fixture::new(&[
        ("rust_required", "clippy.toml", "a\n"),
        ("rust_required", "deny.toml", "b\n"),
        ("any_required", "editorconfig", "c\n"),
    ]);
    let repo = f.repo("acre", true);
    f.put("acre", "deny.toml", "b\n");
    f.put("acre", "editorconfig", "different\n");
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![
        about("clippy.toml", "rust", FindingKind::Placed),
        about("deny.toml", "rust", FindingKind::Matches),
        about("editorconfig", "any", FindingKind::Differs),
    ]);
}

#[test]
fn a_rust_repo_on_stable_is_told_no_variant_fits_rather_than_given_the_wrong_one() {
    // The case the refinement relation exists for. A repo pinning nothing would
    // otherwise take a nightly-only config, print a warning per unstable option
    // and format to the defaults regardless. Silence would leave a Rust repo
    // with no formatting config and no sign of it.
    let f = Fixture::new(&[(
        "rust_nightly_required",
        "rustfmt.toml",
        "wrap_comments = true\n",
    )]);
    let repo = f.repo("thorn", true);
    let found = ensure(&f.root, &repo, &f.shared());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file, "rustfmt.toml");
    assert!(
        matches!(found[0].kind, FindingKind::NoVariantFits(_)),
        "{found:?}"
    );
    assert!(found[0].needs_a_human());
    assert!(
        !found[0].blocks(),
        "a repo was refused over a variant nobody has written and nobody there can write"
    );
    assert!(
        !repo.as_path().join("rustfmt.toml").exists(),
        "the nightly-only config was written into a stable repo anyway"
    );
}

#[test]
fn a_repo_outside_the_wider_set_is_not_told_about_the_variant() {
    // The other control: a near miss is for a repo that wants the config and
    // cannot have this copy, never for one the template was always going to
    // skip.
    let f = Fixture::new(&[(
        "rust_nightly_required",
        "rustfmt.toml",
        "wrap_comments = true\n",
    )]);
    let repo = f.repo("vireo-grammar-ts", false);
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![]);
}

#[test]
fn a_stable_repo_that_already_has_its_own_is_left_alone_and_not_reported() {
    let f = Fixture::new(&[(
        "rust_nightly_required",
        "rustfmt.toml",
        "wrap_comments = true\n",
    )]);
    let repo = f.repo("thorn", true);
    f.put("thorn", "rustfmt.toml", "max_width = 100\n");
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![]);
    assert_eq!(
        std::fs::read_to_string(repo.as_path().join("rustfmt.toml")).unwrap(),
        "max_width = 100\n",
        "a repo's own config was overwritten"
    );
}

#[test]
fn a_pin_under_mock_counts_the_same_as_one_at_the_root() {
    let f = Fixture::new(&[(
        "rust_nightly_required",
        "rustfmt.toml",
        "wrap_comments = true\n",
    )]);
    let repo = f.repo("hollowbridge", false);
    f.put("hollowbridge", "mock/Cargo.toml", "[workspace]\n");
    assert!(matches!(
        ensure(&f.root, &repo, &f.shared())[0].kind,
        FindingKind::NoVariantFits(_)
    ));
    f.put(
        "hollowbridge",
        "mock/rust-toolchain.toml",
        "[toolchain]\nchannel = \"nightly\"\n",
    );
    assert_eq!(ensure(&f.root, &repo, &f.shared()), vec![about(
        "rustfmt.toml",
        "rust_nightly",
        FindingKind::Placed
    )]);
}

#[test]
fn only_a_missing_required_config_blocks() {
    // Asserted over every variant rather than over the one a fix happens to
    // produce, so a variant added later cannot quietly start or stop blocking.
    let cases = [
        (about("x", "", FindingKind::Matches), false),
        (about("x", "", FindingKind::Differs), false),
        (
            about("x", "", FindingKind::Missing(Severity::Required)),
            true,
        ),
        (
            about("x", "", FindingKind::Missing(Severity::Suggested)),
            false,
        ),
        (about("x", "", FindingKind::Placed), false),
        (about("x", "", FindingKind::CannotInfer), false),
        (
            about("x", "", FindingKind::NoVariantFits("why".into())),
            false,
        ),
        (about("x", "", FindingKind::Failed("why".into())), false),
        (about("x", "", FindingKind::Unstaged("why".into())), false),
    ];
    for (finding, want) in cases {
        assert_eq!(finding.blocks(), want, "{finding:?}");
    }
}

#[test]
fn everything_that_blocks_also_needs_a_human() {
    // The two predicates are separate and must not disagree: something that
    // stops a commit and is reported to nobody is a stop with no explanation
    // attached.
    for finding in [
        about("x", "", FindingKind::Matches),
        about("x", "", FindingKind::Differs),
        about("x", "", FindingKind::Missing(Severity::Required)),
        about("x", "", FindingKind::Missing(Severity::Suggested)),
        about("x", "", FindingKind::Placed),
        about("x", "", FindingKind::CannotInfer),
        about("x", "", FindingKind::NoVariantFits("why".into())),
        about("x", "", FindingKind::Failed("why".into())),
    ] {
        if finding.blocks() {
            assert!(
                finding.needs_a_human(),
                "{finding:?} blocks and is reported to nobody"
            );
        }
    }
}

#[test]
fn inspect_writes_nothing() {
    // Without this, read-only is a comment. The case chosen is the one that
    // would be placed, because that is the only one with anything to write.
    let f = Fixture::new(&[("rust_required", "deny.toml", DENY), ("", "mystery.toml", "?\n")]);
    let repo = f.repo("acre", true);
    let before = f.listing("acre");
    let found = inspect(repo.as_path(), &f.shared());
    assert_eq!(f.listing("acre"), before, "inspect wrote into the repo");
    assert!(
        found
            .iter()
            .any(|x| matches!(x.kind, FindingKind::Missing(_))),
        "the case that would have been written was not exercised: {found:?}"
    );

    // The control: the same fixture through `ensure` does write, so the
    // assertion above is about `inspect` and not about a fixture nothing could
    // ever write to.
    ensure(&f.root, &repo, &f.shared());
    assert_ne!(
        f.listing("acre"),
        before,
        "ensure wrote nothing either, so the read-only claim proves nothing"
    );
}

#[test]
fn ensure_and_inspect_agree_on_what_is_missing() {
    let f = Fixture::new(&[
        ("rust_required", "deny.toml", DENY),
        ("rust_suggested", "clippy.toml", "a\n"),
        ("any_required", "editorconfig", "c\n"),
        ("", "mystery.toml", "?\n"),
        ("rust_nightly_required", "rustfmt.toml", "b\n"),
    ]);
    let repo = f.repo("acre", true);
    f.put("acre", "editorconfig", "different\n");
    let seen = inspect(repo.as_path(), &f.shared());
    let missing: Vec<_> = seen
        .iter()
        .filter(|x| matches!(x.kind, FindingKind::Missing(_)))
        .map(|x| x.file.clone())
        .collect();
    let placed: Vec<_> = ensure(&f.root, &repo, &f.shared())
        .into_iter()
        .filter(|x| x.kind == FindingKind::Placed)
        .map(|x| x.file)
        .collect();
    assert_eq!(missing, placed);
    assert_eq!(missing, vec![
        "clippy.toml".to_string(),
        "deny.toml".to_string()
    ]);
}

/// What `Cargo.lock` holds of a crate named `name`.
fn locked(name: &str) -> String {
    format!("version = 4\n\n[[package]]\nname = \"{name}\"\nversion = \"1.0.0\"\n")
}

/// The strict file and the one of the narrower set, which is it and one line more.
fn strict_and_network() -> Fixture {
    let network = format!("{DENY}# and the root certificates\n");
    Fixture::new(&[
        ("rust_required", "deny.toml", DENY),
        ("rust_network_required", "deny.toml", &network),
    ])
}

#[test]
fn a_repo_of_the_narrower_set_is_held_to_its_copy_and_every_other_to_the_wider() {
    // Mutation: the first copy of the name taken, or each of the two compared.
    let f = strict_and_network();
    let network = format!("{DENY}# and the root certificates\n");
    let near = f.repo("near", true);
    let far = f.repo("far", true);
    f.put("far", "Cargo.lock", &locked("webpki-roots"));
    let (matches, differs) = (FindingKind::Matches, FindingKind::Differs);
    for (repo, name, takes, strict, wide) in [
        (&near, "near", "rust", &matches, &differs),
        (&far, "far", "rust_network", &differs, &matches),
    ] {
        let strict = vec![about("deny.toml", takes, strict.clone())];
        let wide = vec![about("deny.toml", takes, wide.clone())];
        f.put(name, "deny.toml", DENY);
        assert_eq!(inspect(repo.as_path(), &f.shared()), strict, "{name}");
        f.put(name, "deny.toml", &network);
        assert_eq!(inspect(repo.as_path(), &f.shared()), wide, "{name}");
        // Whichever of the two copies was read first.
        let mut back = f.shared();
        back.templates.reverse();
        assert_eq!(inspect(repo.as_path(), &back), wide, "{name}, reversed");
    }
}

#[test]
fn a_repo_missing_the_file_is_given_the_one_copy_that_is_for_it() {
    // Mutation: the placement looked up by the file's name alone, which finds the other set's.
    let f = strict_and_network();
    let near = f.repo("near", true);
    let far = f.repo("far", true);
    f.put("far", "mock/Cargo.lock", &locked("webpki-root-certs"));
    for (repo, takes, ends) in
        [(&near, "rust", "\"deny\"\n"), (&far, "rust_network", "root certificates\n")]
    {
        assert_eq!(ensure(&f.root, repo, &f.shared()), vec![about(
            "deny.toml",
            takes,
            FindingKind::Placed
        )]);
        let placed = std::fs::read_to_string(repo.as_path().join("deny.toml")).unwrap();
        assert!(placed.ends_with(ends), "{placed}");
    }
    // A repository of neither set is given and told nothing.
    let other = f.repo("other", false);
    assert!(ensure(&f.root, &other, &f.shared()).is_empty());
}

#[test]
fn a_finding_names_the_ecosystem_whose_copy_the_repo_takes() {
    // Mutation: the name of the wide set whatever copy was compared, or of the
    // first tag of the directory.
    let f = strict_and_network();
    let far = f.repo("far", true);
    f.put("far", "Cargo.lock", &locked("webpki-roots"));
    let missing = FindingKind::Missing(Severity::Required);
    assert_eq!(inspect(far.as_path(), &f.shared()), vec![about(
        "deny.toml",
        "rust_network",
        missing
    )]);
    f.put("far", "deny.toml", DENY);
    let line = inspect(far.as_path(), &f.shared())[0].to_string();
    assert!(
        line.starts_with("deny.toml differs from the shared copy for `rust_network`,"),
        "{line}"
    );

    let g = Fixture::new(&[("deno+rust+rust_nightly+any_suggested", "x.toml", "a\n")]);
    let repo = g.repo("acre", true);
    let of = |g: &Fixture| inspect(repo.as_path(), &g.shared())[0].ecosystem.clone();
    // `any` is a set of it as well and the weaker claim.
    assert_eq!(of(&g).as_deref(), Some("rust"));
    // Of two as strong, the narrower.
    g.put("acre", "rust-toolchain.toml", NIGHTLY);
    assert_eq!(of(&g).as_deref(), Some("rust_nightly"));
}

#[test]
fn a_repo_takes_the_narrowest_copy_whose_set_it_is_in() {
    // Mutation: a variant read one step deep, so a part of a part conflicts
    // with the widest copy or loses to it.
    let rows = format!("{ROWS}\n[rust_vendored]\nwithin = \"rust_network\"\nhas = [\"vendor\"]\n");
    let f = Fixture::new(&[
        ("", ECOSYSTEMS_FILE, &rows),
        ("rust", "deny.toml", "wide\n"),
        ("rust_network", "deny.toml", "narrow\n"),
        ("rust_vendored", "deny.toml", "narrowest\n"),
    ]);
    let repo = f.repo("acre", true);
    for (gains, body, takes) in [
        (("README.md", ""), "wide\n", "rust"),
        (
            ("Cargo.lock", &*locked("webpki-roots")),
            "narrow\n",
            "rust_network",
        ),
        (("vendor", ""), "narrowest\n", "rust_vendored"),
    ] {
        f.put("acre", gains.0, gains.1);
        f.put("acre", "deny.toml", body);
        let matches = vec![about("deny.toml", takes, FindingKind::Matches)];
        assert_eq!(inspect(repo.as_path(), &f.shared()), matches, "{takes}");
        let mut back = f.shared();
        back.templates.reverse();
        assert_eq!(inspect(repo.as_path(), &back), matches, "{takes}, reversed");
    }
}

#[test]
fn every_kind_has_a_word_of_its_own_and_a_severity_only_where_it_is_missing() {
    let why = || String::from("why");
    let missing = [
        FindingKind::Missing(Severity::Required),
        FindingKind::Missing(Severity::Suggested),
    ];
    assert_eq!(missing[0].name(), missing[1].name());
    assert_eq!(missing[0].severity(), Some(Severity::Required));
    assert_eq!(missing[1].severity(), Some(Severity::Suggested));
    let others = [
        FindingKind::Matches,
        FindingKind::Differs,
        FindingKind::Placed,
        FindingKind::Unstaged(why()),
        FindingKind::CannotInfer,
        FindingKind::NoVariantFits(why()),
        FindingKind::Failed(why()),
        FindingKind::Unread(why()),
    ];
    let mut words: Vec<_> = others.iter().map(FindingKind::name).collect();
    words.push(missing[0].name());
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), others.len() + 1, "{words:?}");
    assert!(others.iter().all(|k| k.severity().is_none()));
}

#[test]
fn a_near_miss_is_asked_of_every_copy_of_the_file() {
    // Mutation: the first copy read asked alone, so what is said turns on the
    // order a directory lists its entries in.
    let rows = "[a]\nhas = [\"a\"]\n[b]\nwithin = \"a\"\n[c]\nwithin = \"b\"\n[z]\nhas = \
                [\"z\"]\n[x]\nwithin = \"z\"\nhas = [\"x\"]\n[y]\nwithin = \"x\"\n";
    let f = Fixture::new(&[
        ("", ECOSYSTEMS_FILE, rows),
        ("b+x", "f.toml", "1\n"),
        ("c", "f.toml", "2\n"),
    ]);
    let repo = f.repo("acre", false);
    f.put("acre", "z", "");
    let mut shared = f.shared();
    for order in ["as read", "reversed"] {
        let found = inspect(repo.as_path(), &shared);
        assert_eq!(found.len(), 1, "{order}");
        assert_eq!(found[0].kind.name(), "no_variant_fits", "{order}");
        shared.templates.reverse();
    }
}

#[test]
fn a_copy_that_could_not_be_read_is_told_from_one_that_could_not_be_placed() {
    // A line saying that a config could not be placed, of a comparison that
    // places nothing, sends a reader to the wrong half. A copy no reader may
    // open is one the user running this may well open, so the reading is held
    // by its line alone; a directory where the write goes stops a placing.
    let f = Fixture::new(&[("rust_required", "deny.toml", DENY)]);
    let repo = f.repo("acre", true);
    std::fs::create_dir(repo.as_path().join("deny.toml")).unwrap();
    let placing = &ensure(&f.root, &repo, &f.shared())[0];
    assert_eq!(placing.kind.name(), "failed");
    assert!(placing.to_string().contains("could not place"), "{placing}");
    let reading = about("deny.toml", "rust", FindingKind::Unread("why".into()));
    assert!(
        reading.to_string().contains("could not read deny.toml"),
        "{reading}"
    );
    assert!(reading.needs_a_human());
    assert!(!reading.blocks());
}
