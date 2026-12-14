//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agents render --against <dir>`: the files the classes give compared with the agent files
//! of a directory under the workspace root or the host's config directory, one line a file that
//! differs, no text of a file printed, and nothing written.

use std::fs;
use std::path::{Path, PathBuf};

mod support;

use support::seats::{CLASSES, IGNORED, MANIFEST, bind_as, put, run_git, text};

fn persona(name: &str) -> String {
    format!("---\nname: {name}\ndescription: The {name} persona.\n---\n\nBody of {{{{ name }}}}.\n")
}

/// The fixture's manifest and class rows in a git work tree, with the two personas its classes
/// name authored, the seat of the role `coordinator` bound, which is given both files, and the
/// files written under `.claude/agents` by the generation.
fn generated() -> tempfile::TempDir {
    let d = bound();
    let out = run(d.path(), &["agents", "render"], None);
    assert!(out.status.success(), "{}", text(&out));
    d
}

/// The same tree before anything is generated.
fn bound() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), ".gitignore", IGNORED);
    run_git(d.path(), &["init", "-q"]);
    for n in ["coordinating", "reviewing"] {
        put(
            d.path(),
            &format!(".shared/agents/{n}.md.tmpl"),
            &persona(n),
        );
    }
    bind_as(d.path(), "coordinator");
    d
}

/// `homma <args>` over the workspace at `root`, the host's config directory `config` where given.
fn run(root: &Path, args: &[&str], config: Option<&Path>) -> std::process::Output {
    let mut cmd = support::bin();
    cmd.arg("--config").arg(root.join("homma.toml")).args(args);
    cmd.env_remove("CLAUDE_CONFIG_DIR");
    if let Some(c) = config {
        cmd.env("CLAUDE_CONFIG_DIR", c);
    }
    cmd.output().unwrap()
}

fn against(root: &Path, dir: &Path) -> std::process::Output {
    run(
        root,
        &["agents", "render", "--against", dir.to_str().unwrap()],
        None,
    )
}

/// The same with the id of the seat or the role whose files are compared.
fn against_seat(root: &Path, dir: &Path, seat: &str) -> std::process::Output {
    run(
        root,
        &["agents", "render", "--against", dir.to_str().unwrap(), seat],
        None,
    )
}

/// Every file under `dir` with its bytes, for the case that nothing was written.
fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                let bytes = fs::read(&p).unwrap();
                files.push((p, bytes));
            }
        }
    }
    files.sort();
    files
}

#[test]
fn against_a_directory_equal_to_the_classes_files_prints_nothing_and_exits_zero() {
    let d = generated();
    let out = against(d.path(), &d.path().join(".claude/agents"));
    // Mutation: a comparison that renders another form than the generation writes prints a line
    // for every file, and one that prints a summary prints that.
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(text(&out), "");
    // The seat named is the one compared: the bound seat's role is equal to the files, whether it
    // is named by its role or by its seat.
    for id in ["coordinator", "coord"] {
        let out = against_seat(d.path(), &d.path().join(".claude/agents"), id);
        assert_eq!(out.status.code(), Some(0), "{id}: {}", text(&out));
        assert_eq!(text(&out), "", "{id}");
    }
}

// Mutation: a comparison of a seat named that reads the bound seat's files instead prints nothing
// for the role `review`, which is given the reviewer's file alone.
#[test]
fn against_a_seat_named_compares_the_files_that_seat_is_given() {
    let d = generated();
    let dir = d.path().join(".claude/agents");
    let out = against_seat(d.path(), &dir, "review");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(text(&out), "coordinating.md extra\n");
    fs::remove_file(dir.join("reviewing.md")).unwrap();
    let out = against_seat(d.path(), &dir, "review");
    assert_eq!(text(&out), "coordinating.md extra\nreviewing.md missing\n");
    let out = against_seat(d.path(), &dir, "nobody");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(!text(&out).is_empty());
    assert!(!text(&out).contains(".md"), "{}", text(&out));
}

// Mutation: a comparison with no binding that reads the classes' files, as it did, finds a
// directory of both files equal.
#[test]
fn against_with_no_binding_and_no_id_names_every_file_of_the_directory_extra() {
    let d = generated();
    fs::remove_file(d.path().join(".git/homma/seat.toml")).unwrap();
    let dir = d.path().join(".claude/agents");
    put(
        d.path(),
        ".shared/hands/pike/character.md",
        "---\nname: pike\nrole: the hand\n---\n\n# pike\n",
    );
    fs::write(dir.join("pike.md"), "an identity's definition\n").unwrap();
    let out = against(d.path(), &dir);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(text(&out), "coordinating.md extra\nreviewing.md extra\n");
}

#[test]
fn against_names_a_file_changed_missing_or_extra_alone_with_its_word_and_no_text() {
    let secret = "SENTINEL_text_of_a_file";
    for (case, word, file) in [
        ("changed", "differs", "coordinating.md"),
        ("missing", "missing", "reviewing.md"),
        ("extra", "extra", "stray.md"),
    ] {
        let d = generated();
        let dir = d.path().join(".claude/agents");
        match case {
            "changed" => fs::write(dir.join(file), format!("{secret}\n")).unwrap(),
            "missing" => fs::remove_file(dir.join(file)).unwrap(),
            _ => fs::write(dir.join(file), format!("{secret}\n")).unwrap(),
        }
        let out = against(d.path(), &dir);
        // Mutation: a word swapped for another, a second line for the same file, or the text of
        // the file beside its name.
        assert_eq!(out.status.code(), Some(1), "{case}: {}", text(&out));
        assert_eq!(text(&out), format!("{file} {word}\n"), "{case}");
        assert!(!text(&out).contains(secret), "{case}");
    }
}

#[test]
fn against_does_not_compare_a_non_md_file_a_dotfile_or_an_identity_definition() {
    let d = generated();
    put(
        d.path(),
        ".shared/hands/pike/character.md",
        "---\nname: pike\nrole: the hand\n---\n\n# pike\n",
    );
    let dir = d.path().join(".claude/agents");
    for (name, body) in [
        ("pike.md", "an identity's definition\n"),
        ("notes.txt", "not an agent file\n"),
        (".hidden.md", "begins with a dot\n"),
        ("README", "no suffix\n"),
    ] {
        fs::write(dir.join(name), body).unwrap();
    }
    let out = against(d.path(), &dir);
    // Mutation: a file of another suffix, a dotfile or an identity's definition named extra.
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(text(&out), "");
}

#[test]
fn against_a_directory_outside_both_roots_is_refused_and_nothing_is_written() {
    let d = generated();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("coordinating.md"), "theirs\n").unwrap();
    let (kept, held) = (tree(outside.path()), tree(d.path()));
    let out = against(d.path(), outside.path());
    // Mutation: a read of a directory that is under neither root compares it.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("neither the workspace root nor the host's config directory"),
        "{}",
        text(&out)
    );
    assert_eq!(tree(outside.path()), kept);
    assert_eq!(tree(d.path()), held);
}

#[test]
fn against_a_directory_under_the_host_s_config_directory_is_compared() {
    let d = generated();
    let config = tempfile::tempdir().unwrap();
    let agents = config.path().join("agents");
    fs::create_dir_all(&agents).unwrap();
    for f in ["coordinating.md", "reviewing.md"] {
        fs::copy(d.path().join(".claude/agents").join(f), agents.join(f)).unwrap();
    }
    fs::write(agents.join("home.md"), "put by hand\n").unwrap();
    let args = ["agents", "render", "--against", agents.to_str().unwrap()];
    let out = run(d.path(), &args, Some(config.path()));
    // Mutation: a read that reaches only the workspace root refuses the directory.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(text(&out), "home.md extra\n");
}

#[test]
fn against_writes_nothing_and_a_path_that_is_no_directory_is_refused() {
    let d = bound();
    let empty = d.path().join("elsewhere");
    fs::create_dir_all(&empty).unwrap();
    let before = tree(d.path());
    let out = against(d.path(), &empty);
    // Mutation: a comparison that renders into the generated directory, or into the one compared
    // against, leaves a file there.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(
        text(&out),
        "coordinating.md missing\nreviewing.md missing\n"
    );
    assert_eq!(tree(d.path()), before);
    assert!(!d.path().join(".claude/agents").exists());

    let file = d.path().join("a-file");
    fs::write(&file, "x\n").unwrap();
    let out = against(d.path(), &file);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("is not a directory"), "{}", text(&out));
}
