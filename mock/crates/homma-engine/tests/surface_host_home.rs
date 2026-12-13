//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface write` where the host's config directory is the home's own `.claude`, as it is
//! with `CLAUDE_CONFIG_DIR` unset: the user settings and the record beside them land there, and
//! nothing else under it is written; a record directory that leads anywhere else is refused.

mod support;

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use support::bin;
use support::surface::{VARIABLES, present};

/// `homma surface write` over the clone at `root`, `CLAUDE_CONFIG_DIR` unset and the home `home`.
fn write_at_home(root: &Path, home: &Path) -> std::process::Output {
    let mut cmd = bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .args(["surface", "write"])
        .env("HOME", home)
        .env_remove("CLAUDE_CONFIG_DIR");
    for name in VARIABLES {
        cmd.env_remove(name);
    }
    cmd.output().unwrap()
}

/// The names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Every path under `dir` with what it holds: a file's bytes, a link's target, a directory as such.
fn held(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    for name in names(dir) {
        let path = dir.join(name);
        let meta = std::fs::symlink_metadata(&path).unwrap();
        if meta.file_type().is_symlink() {
            let to = std::fs::read_link(&path).unwrap();
            out.push((path, format!("link {}", to.display())));
        } else if meta.is_dir() {
            out.push((path.clone(), "dir".to_string()));
            out.extend(held(&path));
        } else {
            let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
            out.push((path, text));
        }
    }
    out
}

/// A home whose `.claude` exists and holds a file of the host's own.
fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let claude = home.path().join(".claude");
    std::fs::create_dir_all(&claude).unwrap();
    std::fs::write(claude.join(".credentials.json"), "secret").unwrap();
    home
}

#[test]
fn a_write_with_the_config_directory_unset_lands_the_settings_and_the_record_there_and_nothing_else()
 {
    let home = home();
    let clone = present();
    let out = write_at_home(clone.path(), home.path());
    assert!(out.status.success(), "{}", support::seats::text(&out));
    let claude = home.path().join(".claude");
    assert!(claude.join("settings.json").is_file());
    assert!(claude.join("homma/written.toml").is_file());
    assert_eq!(names(&claude.join("homma")), ["written.toml"]);
    let beside: Vec<String> = names(&claude)
        .into_iter()
        .filter(|n| n != "settings.json" && n != "homma" && n != ".credentials.json")
        .collect();
    assert!(beside.is_empty(), "{beside:?} written beside the place");
    assert_eq!(
        std::fs::read_to_string(claude.join(".credentials.json")).unwrap(),
        "secret"
    );
}

#[test]
fn a_second_write_in_the_config_directory_renames_nothing() {
    let home = home();
    let clone = present();
    let out = write_at_home(clone.path(), home.path());
    assert!(out.status.success(), "{}", support::seats::text(&out));
    let claude = home.path().join(".claude");
    let files = [claude.join("settings.json"), claude.join("homma/written.toml")];
    let first: Vec<_> = files
        .iter()
        .map(|f| {
            (
                std::fs::metadata(f).unwrap().ino(),
                std::fs::read(f).unwrap(),
            )
        })
        .collect();
    let out = write_at_home(clone.path(), home.path());
    assert!(out.status.success(), "{}", support::seats::text(&out));
    for (file, (ino, bytes)) in files.iter().zip(first) {
        assert_eq!(
            std::fs::metadata(file).unwrap().ino(),
            ino,
            "{}",
            file.display()
        );
        assert_eq!(std::fs::read(file).unwrap(), bytes);
    }
}

#[test]
fn a_record_leading_to_another_file_of_the_config_directory_is_still_refused() {
    let home = home();
    let clone = present();
    let claude = home.path().join(".claude");
    std::fs::create_dir_all(claude.join("homma")).unwrap();
    std::os::unix::fs::symlink("../.credentials.json", claude.join("homma/written.toml")).unwrap();
    let before = held(&claude);
    let out = write_at_home(clone.path(), home.path());
    assert!(!out.status.success(), "{}", support::seats::text(&out));
    let text = support::seats::text(&out);
    assert!(
        text.contains("which is outside the workspace root"),
        "{text}"
    );
    assert_eq!(held(&claude), before);
}

#[test]
fn a_record_directory_linked_to_the_config_directory_is_refused_and_leaves_every_file() {
    let home = home();
    let clone = present();
    let claude = home.path().join(".claude");
    std::os::unix::fs::symlink(&claude, claude.join("homma")).unwrap();
    let before = held(&claude);
    let out = write_at_home(clone.path(), home.path());
    assert!(!out.status.success(), "{}", support::seats::text(&out));
    let text = support::seats::text(&out);
    assert!(text.contains("resolves to"), "{text}");
    assert_eq!(held(&claude), before);
}

#[test]
fn a_record_directory_linked_outside_the_config_directory_is_refused_and_leaves_every_file() {
    let home = home();
    let clone = present();
    let claude = home.path().join(".claude");
    let outside = home.path().join("elsewhere");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("notes"), "other").unwrap();
    std::os::unix::fs::symlink(&outside, claude.join("homma")).unwrap();
    let before = (held(&claude), held(&outside));
    let out = write_at_home(clone.path(), home.path());
    assert!(!out.status.success(), "{}", support::seats::text(&out));
    let text = support::seats::text(&out);
    assert!(text.contains("resolves to"), "{text}");
    assert_eq!((held(&claude), held(&outside)), before);
}

#[test]
fn a_record_directory_linked_to_another_directory_under_it_is_refused_and_leaves_every_file() {
    let home = home();
    let clone = present();
    let claude = home.path().join(".claude");
    std::fs::create_dir_all(claude.join("projects")).unwrap();
    std::fs::write(claude.join("projects/notes"), "secret").unwrap();
    std::os::unix::fs::symlink(claude.join("projects"), claude.join("homma")).unwrap();
    let before = held(&claude);
    let out = write_at_home(clone.path(), home.path());
    assert!(!out.status.success(), "{}", support::seats::text(&out));
    let text = support::seats::text(&out);
    assert!(text.contains("resolves to"), "{text}");
    assert_eq!(held(&claude), before);
}
