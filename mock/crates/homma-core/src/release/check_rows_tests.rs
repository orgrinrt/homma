//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The registry rows beyond `reg.unpublished` that read a package against
//! the repository's tags: each reads a crate only at the tags whose tree
//! holds a publishable manifest of its name.

use super::members_tests::{Repo, on_crates_io, package};
use super::*;

/// The root package `m` at `version`, naming `members` as its workspace.
fn root_at(version: &str, members: &[&str]) -> String {
    let listed: Vec<String> = members.iter().map(|m| format!("\"{m}\"")).collect();
    format!(
        "{}\n[workspace]\nmembers = [{}]\n",
        package("m", version),
        listed.join(", ")
    )
}

/// Release `m` at `version` with `members` in its workspace, each member's
/// manifest at the same version, tagged `v<version>` on `main`.
fn release(r: &Repo, version: &str, members: &[&str]) {
    r.write("Cargo.toml", &root_at(version, members));
    for m in members {
        r.write(&format!("{m}/Cargo.toml"), &package(m, version));
    }
    r.commit_all(&format!("chore: release {version}"));
    r.release(&format!("v{version}"));
}

/// Every message of the findings with `id`, sorted.
fn messages(findings: &[Finding], id: &str) -> Vec<String> {
    let mut out: Vec<String> = findings
        .iter()
        .filter(|f| f.id == id)
        .map(|f| f.message.clone())
        .collect();
    out.sort();
    out
}

// Mutation: reading every crate against every tag, whatever its tree held,
// warns that `m-core` 0.1.0 and 0.1.1 were skipped, at tags that never held
// it; reading no crate at all drops the warnings for `m-macros`, which those
// tags did hold and which crates-io skipped, the control.
#[test]
fn a_crate_first_released_at_a_later_tag_is_not_sandwiched_at_the_older_ones() {
    let r = Repo::new("m");
    release(&r, "0.1.0", &["m-macros"]);
    release(&r, "0.1.1", &["m-macros"]);
    release(&r, "0.1.2", &["m-macros", "m-core"]);
    r.dev();
    r.push_dev();
    let p = on_crates_io(&[
        ("m", &["0.1.0", "0.1.1", "0.1.2"]),
        ("m-macros", &["0.1.2"]),
        ("m-core", &["0.1.2"]),
    ]);
    let findings = r.check(&p);
    assert_eq!(
        messages(&findings, "reg.sandwiched"),
        [
            "m-macros 0.1.0 is tagged, not on crates-io, and below what is",
            "m-macros 0.1.1 is tagged, not on crates-io, and below what is",
        ],
        "{findings:?}"
    );
}

// Mutation: counting any version tag as a published version's tag takes
// `v0.1.1`, whose tree never held `m-core`, for the tag of `m-core` 0.1.1,
// and the orphan goes unreported; `m-core` 0.1.2, which `v0.1.2` released,
// is no orphan, the control.
#[test]
fn a_version_only_a_tag_without_the_crate_names_is_an_orphan() {
    let r = Repo::new("m");
    release(&r, "0.1.0", &[]);
    release(&r, "0.1.1", &[]);
    release(&r, "0.1.2", &["m-core"]);
    r.dev();
    r.push_dev();
    let p = on_crates_io(&[("m", &["0.1.0", "0.1.1", "0.1.2"]), ("m-core", &["0.1.1", "0.1.2"])]);
    let findings = r.check(&p);
    assert_eq!(
        messages(&findings, "reg.orphan"),
        ["m-core 0.1.1 is on crates-io with no tag"],
        "{findings:?}"
    );
}

// Mutation: taking any version tag as able to close a gap lets `v0.1.1`,
// whose tree did not hold `m-core`, close the gap from 0.1.0 to 0.1.2 in it,
// and nothing says the gap is closable by nothing; the same gap in
// `m-macros`, which `v0.1.1` did hold, is closable and is not reported, the
// control.
#[test]
fn a_tag_without_the_crate_closes_no_gap_in_it() {
    let r = Repo::new("m");
    release(&r, "0.1.0", &["m-macros", "m-core"]);
    release(&r, "0.1.1", &["m-macros"]);
    release(&r, "0.1.2", &["m-macros", "m-core"]);
    r.dev();
    r.push_dev();
    let p = on_crates_io(&[
        ("m", &["0.1.0", "0.1.1", "0.1.2"]),
        ("m-macros", &["0.1.0", "0.1.2"]),
        ("m-core", &["0.1.0", "0.1.2"]),
    ]);
    let findings = r.check(&p);
    assert_eq!(
        messages(&findings, "semver.gaps.closable"),
        ["m-core on crates-io: 0.1.0 to 0.1.2 has no tags to close it"],
        "{findings:?}"
    );
}

// Mutation: reading a jsr or npm package only where a tag's tree holds a
// crate of its name, in a repository that lists crates, reads `@s/m` and
// `m-js` at no tag: every published version of them is an orphan, and the
// 0.1.0 each registry skipped is warned of by nothing; the warnings for
// `m-macros`, a crate each tag holds, are the control.
#[test]
fn a_jsr_or_npm_package_beside_a_crate_is_read_at_every_tag() {
    let r = Repo::new("m");
    for v in ["0.1.0", "0.1.1", "0.1.2"] {
        r.write(
            "deno.json",
            &format!("{{ \"name\": \"@s/m\", \"version\": \"{v}\" }}\n"),
        );
        r.write(
            "package.json",
            &format!("{{ \"name\": \"m-js\", \"version\": \"{v}\" }}\n"),
        );
        release(&r, v, &["m-macros"]);
    }
    r.dev();
    r.push_dev();
    let mut p = on_crates_io(&[("m", &["0.1.0", "0.1.1", "0.1.2"]), ("m-macros", &["0.1.2"])]);
    for (reg, name) in [(Registry::Jsr, "@s/m"), (Registry::Npm, "m-js")] {
        p.versions.insert((reg, name.to_string()), vec![
            "0.1.1".parse().unwrap(),
            "0.1.2".parse().unwrap(),
        ]);
    }
    let findings = r.check(&p);
    assert_eq!(
        messages(&findings, "reg.orphan"),
        Vec::<String>::new(),
        "{findings:?}"
    );
    assert_eq!(
        messages(&findings, "reg.sandwiched"),
        [
            format!(
                "@s/m 0.1.0 is tagged, not on {}, and below what is",
                Registry::Jsr
            ),
            format!(
                "m-js 0.1.0 is tagged, not on {}, and below what is",
                Registry::Npm
            ),
            "m-macros 0.1.0 is tagged, not on crates-io, and below what is".to_string(),
            "m-macros 0.1.1 is tagged, not on crates-io, and below what is".to_string(),
        ],
        "{findings:?}"
    );
}
