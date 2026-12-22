//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The agent files a start writes: which classes of the rows are given one, and the lines of each
//! as its template has them.

mod support;

use support::seats::{put, run_git};
use support::start::{at, said};
use support::steps::{step, wait, with_own};

/// The personas, each with the lines of its frontmatter after the description. No class of the
/// fixture offers a tool, so every tools line names tools the seat is not offered.
const PERSONAS: [(&str, &str); 4] = [
    ("scouting", "tools: Read, Grep\neffort: low\n"),
    (
        "mending",
        "tools: Read, Edit, Bash\nmodel: opus\neffort: high\n",
    ),
    ("leading", "effort: max\ntools: Agent\n"),
    ("apart", "tools: Read\neffort: medium\n"),
];

/// The frontmatter and the first line of the persona `name` with `lines`.
fn head(name: &str, lines: &str) -> String {
    format!("---\nname: {name}\ndescription: The {name} persona.\n{lines}---\n\nBody of ")
}

// Mutation: a generation that gives every class with a facet its file writes `apart.md`; one that
// leaves the main thread's class out writes no `leading.md`; one that writes the name and the
// description alone, or drops a tools line no class offers, fails the lines.
#[test]
fn a_start_gives_the_dispatched_classes_and_the_main_thread_their_templates_lines_and_no_other_class_a_file()
 {
    let d = with_own(&[step("a", &["true"], "")]);
    support::surface::edit(
        d.path(),
        "registry/classes.toml",
        "\"building\", \"reading\"",
        "\"building\", \"reading\", \"lead\"",
    );
    let classes = d.path().join("registry/classes.toml");
    let mut rows = std::fs::read_to_string(&classes).unwrap();
    for (name, lines) in PERSONAS {
        put(
            d.path(),
            &format!(".shared/agents/{name}.md.tmpl"),
            &format!("{}{{{{ name }}}}.\n", head(name, lines)),
        );
        let (id, dispatches) = match name {
            "leading" => ("lead", "dispatches = [\"scouting\", \"mending\"]\n"),
            other => (other, ""),
        };
        rows.push_str(&format!(
            "\n[[seat_class]]\nid = \"{id}\"\ndescription = \"d\"\nagent = \"{name}\"\n{dispatches}"
        ));
    }
    std::fs::write(&classes, rows).unwrap();
    run_git(d.path(), &["add", ".shared", "registry"]);
    run_git(d.path(), &[
        "commit",
        "-qm",
        "four classes with an agent facet",
    ]);
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));

    let dir = d.path().join(".claude/agents");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["leading.md", "mending.md", "scouting.md"]);
    for (name, lines) in PERSONAS.into_iter().filter(|(name, _)| *name != "apart") {
        assert_eq!(
            std::fs::read_to_string(dir.join(format!("{name}.md"))).unwrap(),
            format!("{}{name}.\n", head(name, lines))
        );
    }
}
