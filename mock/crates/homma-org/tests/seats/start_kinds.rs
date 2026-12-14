//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start's two kinds and a class's four fields in homma's layer, and the rows of them as read.

use homma_org::seats::{self, Content};

use super::put;

/// The type of `field` of `kind` in homma's layer, and whether it is required.
fn declared(kind: &str, field: &str) -> (String, bool) {
    let kinds = seats::kinds().unwrap();
    let k = kinds
        .get(kind)
        .unwrap_or_else(|| panic!("`{kind}` is declared"));
    let f = k
        .field(field)
        .unwrap_or_else(|| panic!("`{kind}` has `{field}`"));
    (f.ty.to_string(), f.required)
}

#[test]
fn the_layer_declares_the_start_kinds_with_the_fields_the_design_gives() {
    let fields = [
        ("start_step", "run", "string[]", false),
        ("start_step", "after", "start_step[]", false),
        ("start_step", "when", "string[]", false),
        ("start_step", "repositories", "repository[]", false),
        ("start_step", "prompt", "boolean", false),
        ("start_step", "check", "string[]", false),
        ("start_step", "within", "repository", false),
        ("start_step", "limit", "integer", false),
        ("start_step", "every_seat", "boolean", false),
        ("start_step", "miss", "string", false),
        ("start_step", "inputs", "string[]", false),
        ("start_step", "description", "string", true),
        ("repository", "remote", "string", true),
        ("repository", "directory", "string", false),
        ("repository", "description", "string", true),
        ("seat_class", "steps", "start_step[]", false),
        ("seat_class", "reads", "repository[]", false),
        ("seat_class", "pushes", "repository[]", false),
        ("seat_class", "prompt_fields", "string[]", false),
    ];
    for (kind, field, ty, required) in fields {
        assert_eq!(
            declared(kind, field),
            (ty.to_string(), required),
            "{kind}.{field}"
        );
    }
    // The control: the declaration names no field the design does not give a step.
    let kinds = seats::kinds().unwrap();
    let step = kinds.get("start_step").unwrap();
    assert_eq!(step.fields.len(), 12, "{:?}", step.fields);
    assert_eq!(kinds.get("repository").unwrap().fields.len(), 3);
}

const ROWS: &str = "\
[[repository]]
id = \"notes\"
description = \"The notes.\"
remote = \"git@example.invalid:glade/notes.git\"

[[repository]]
id = \"tools\"
description = \"The tools.\"
remote = \"https://example.invalid/glade/tools/\"
directory = \"kit\"

[[start_step]]
id = \"fetch\"
description = \"Fetches.\"
run = [\"git\", \"fetch\"]
after = [\"prepare\"]
when = [\"startup\"]
repositories = [\"notes\", \"tools\"]
prompt = true

[[start_step]]
id = \"prepare\"
description = \"Prepares.\"
run = [\"true\"]

[[seat_class]]
id = \"worker\"
description = \"Works.\"
steps = [\"fetch\", \"prepare\"]
reads = [\"notes\"]
pushes = [\"tools\"]
prompt_fields = [\"task\", \"branch\"]
";

fn loaded(rows: &str) -> Result<seats::Rows, Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/rows.toml", rows);
    seats::load(&Content::new(d.path(), Vec::new()))
        .map_err(|r| r.iter().map(|l| l.line().to_string()).collect())
}

#[test]
fn a_step_and_a_repository_are_read_with_their_fields_and_the_default_directory() {
    let rows = loaded(ROWS).unwrap();
    let fetch = &rows.steps()["fetch"];
    assert_eq!(fetch.run, ["git", "fetch"]);
    assert_eq!(fetch.after, ["prepare"]);
    assert_eq!(fetch.when, ["startup"]);
    assert_eq!(fetch.repositories, ["notes", "tools"]);
    assert!(fetch.prompt);
    let prepare = &rows.steps()["prepare"];
    assert!(!prepare.prompt && prepare.after.is_empty() && prepare.when.is_empty());
    assert!(prepare.repositories.is_empty());
    // A directory left out is the remote's last segment without `.git`; one written is kept.
    assert_eq!(rows.repositories()["notes"].directory, "notes");
    assert_eq!(rows.repositories()["tools"].directory, "kit");
    let class = &rows.classes()["worker"];
    assert_eq!(class.steps, ["fetch", "prepare"]);
    assert_eq!(class.reads, ["notes"]);
    assert_eq!(class.pushes, ["tools"]);
    assert_eq!(class.prompt_fields, ["task", "branch"]);
}

#[test]
fn the_default_directory_is_the_last_segment_of_the_remote_without_git() {
    for (remote, dir) in [
        ("git@example.invalid:glade/notes.git", "notes"),
        ("https://example.invalid/glade/notes", "notes"),
        ("https://example.invalid/glade/notes/", "notes"),
        ("ssh://git@example.invalid/glade/notes.git/", "notes"),
        ("notes.git", "notes"),
    ] {
        let text =
            format!("[[repository]]\nid = \"r\"\ndescription = \"d\"\nremote = \"{remote}\"\n");
        let rows = loaded(&text).unwrap();
        assert_eq!(rows.repositories()["r"].directory, dir, "{remote}");
    }
}

#[test]
fn a_step_with_an_empty_run_is_refused() {
    let text = "[[start_step]]\nid = \"idle\"\ndescription = \"d\"\nrun = []\n";
    let refused = loaded(text).unwrap_err();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused[0].contains("idle") && refused[0].contains("run"),
        "{refused:?}"
    );
    // The control: the same step with a program loads.
    let ok = "[[start_step]]\nid = \"idle\"\ndescription = \"d\"\nrun = [\"true\"]\n";
    assert!(loaded(ok).is_ok());
}

#[test]
fn a_step_s_check_is_read_as_a_program_and_an_empty_one_is_refused() {
    // Mutation: a step row read without its `check` holds an empty check, and an empty check
    // written is read as none, so neither assertion holds.
    let text = "[[start_step]]\nid = \"tool\"\ndescription = \"d\"\nrun = [\"install\"]\ncheck = \
                [\"tool\", \"--version\"]\n\n[[start_step]]\nid = \"plain\"\ndescription = \
                \"d\"\nrun = [\"true\"]\n";
    let rows = loaded(text).unwrap();
    assert_eq!(rows.steps()["tool"].check, ["tool", "--version"]);
    assert!(rows.steps()["plain"].check.is_empty());
    let empty = "[[start_step]]\nid = \"tool\"\ndescription = \"d\"\nrun = [\"install\"]\ncheck = \
                 []\n";
    let refused = loaded(empty).unwrap_err();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused[0].contains("tool") && refused[0].contains("check"),
        "{refused:?}"
    );
}

#[test]
fn a_check_row_loads_with_a_check_and_no_run() {
    // Mutation: a `run` the kind declares required refuses the row at the load, and a row read
    // with a run it does not hold fails the assertion on the empty list.
    let text = "[[start_step]]\nid = \"seen\"\ndescription = \"d\"\ncheck = [\"tool\", \
                \"--version\"]\n";
    let rows = loaded(text).unwrap();
    assert!(rows.steps()["seen"].run.is_empty());
    assert_eq!(rows.steps()["seen"].check, ["tool", "--version"]);
    // The control: the row's neighbour with a run and no check loads and holds a run.
    let both =
        format!("{text}\n[[start_step]]\nid = \"made\"\ndescription = \"d\"\nrun = [\"true\"]\n");
    let rows = loaded(&both).unwrap();
    assert_eq!(rows.steps()["made"].run, ["true"]);
}

#[test]
fn a_step_s_within_is_read_as_the_repository_it_runs_from() {
    // Mutation: a step row read without its `within` holds none, and a `within` naming a row no
    // repository answers is not refused by the registry.
    let text = format!(
        "{ROWS}\n[[start_step]]\nid = \"build\"\ndescription = \"d\"\nrun = [\"make\"]\nwithin = \
         \"tools\"\n"
    );
    let rows = loaded(&text).unwrap();
    assert_eq!(rows.steps()["build"].within.as_deref(), Some("tools"));
    assert_eq!(rows.steps()["fetch"].within, None);
    let nowhere = format!(
        "{ROWS}\n[[start_step]]\nid = \"build\"\ndescription = \"d\"\nrun = [\"make\"]\nwithin = \
         \"nowhere\"\n"
    );
    let refused = loaded(&nowhere).unwrap_err();
    // A refusal names the step and the field, never a value written.
    assert!(
        refused
            .iter()
            .any(|l| l.contains("`build`") && l.contains("`within`")),
        "{refused:?}"
    );
}

#[test]
fn a_step_s_limit_is_read_as_the_seconds_each_of_its_programs_may_run() {
    // Mutation: a step row read without its `limit` holds none.
    let text = "[[start_step]]\nid = \"slow\"\ndescription = \"d\"\nrun = [\"make\"]\nlimit = \
                3600\n\n[[start_step]]\nid = \"quick\"\ndescription = \"d\"\nrun = [\"true\"]\n";
    let rows = loaded(text).unwrap();
    assert_eq!(rows.steps()["slow"].limit, Some(3600));
    assert_eq!(rows.steps()["quick"].limit, None);
}

#[test]
fn step_miss_is_read_as_stop_or_report_and_any_other_word_is_refused_naming_the_step() {
    // Mutation: a `miss` read as none leaves `report` read as `stop`; a word other than the two
    // read as `stop` loads where it must be refused.
    use homma_org::seats::StepMiss;
    let row = |fields: &str| {
        format!("[[start_step]]\nid = \"s\"\ndescription = \"d\"\nrun = [\"true\"]\n{fields}\n")
    };
    assert_eq!(loaded(&row("")).unwrap().steps()["s"].miss, StepMiss::Stop);
    assert_eq!(
        loaded(&row("miss = \"stop\"")).unwrap().steps()["s"].miss,
        StepMiss::Stop
    );
    assert_eq!(
        loaded(&row("miss = \"report\"")).unwrap().steps()["s"].miss,
        StepMiss::Report
    );
    for bad in ["\"warn\"", "\"Report\""] {
        let refused = loaded(&row(&format!("miss = {bad}"))).unwrap_err();
        assert_eq!(refused.len(), 1, "{bad}: {refused:?}");
        assert!(
            refused[0].contains("`s`") && refused[0].contains("`miss`"),
            "{bad}: {refused:?}"
        );
    }
    // A word of another type is the registry's refusal of the field, which names the field.
    for bad in ["1", "[\"stop\"]"] {
        let refused = loaded(&row(&format!("miss = {bad}"))).unwrap_err();
        assert_eq!(refused.len(), 1, "{bad}: {refused:?}");
        assert!(refused[0].contains("`miss`"), "{bad}: {refused:?}");
    }
}

#[test]
fn step_inputs_is_read_as_the_paths_a_check_reads_and_an_empty_list_is_refused_naming_the_step() {
    // Mutation: a row read without its `inputs` holds none, and an empty list written is read as
    // none where it must be refused.
    let row = |fields: &str| {
        format!("[[start_step]]\nid = \"s\"\ndescription = \"d\"\ncheck = [\"c\"]\n{fields}\n")
    };
    assert!(loaded(&row("")).unwrap().steps()["s"].inputs.is_empty());
    assert_eq!(
        loaded(&row("inputs = [\"a.lock\", \"src\"]"))
            .unwrap()
            .steps()["s"]
            .inputs,
        ["a.lock", "src"]
    );
    let refused = loaded(&row("inputs = []")).unwrap_err();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused[0].contains("`s`") && refused[0].contains("`inputs`"),
        "{refused:?}"
    );
}

#[test]
fn a_step_marked_every_seat_is_read_as_one_every_seat_runs() {
    // Mutation: a step row read without its flag holds it false.
    let text = "[[start_step]]\nid = \"trust\"\ndescription = \"d\"\nrun = [\"true\"]\nevery_seat = \
                true\n\n[[start_step]]\nid = \"plain\"\ndescription = \"d\"\nrun = [\"true\"]\n";
    let rows = loaded(text).unwrap();
    assert!(rows.steps()["trust"].every_seat);
    assert!(!rows.steps()["plain"].every_seat);
}

#[test]
fn a_class_naming_a_step_with_an_empty_run_adds_no_refusal_of_its_own() {
    let text = "[[start_step]]\nid = \"idle\"\ndescription = \"d\"\nrun = []\n\n[[seat_class]]\nid = \
                \"k\"\ndescription = \"d\"\nsteps = [\"idle\"]\n\n[[seat_class]]\nid = \"l\"\ndescription = \
                \"d\"\nsteps = [\"idle\"]\n";
    let refused = loaded(text).unwrap_err();
    assert_eq!(refused.len(), 1, "one refusal, the empty run: {refused:?}");
    assert!(refused[0].contains("empty"), "{refused:?}");
}

#[test]
fn the_layer_declares_the_removal_kind_and_a_class_s_removes_and_keeps() {
    // Mutation: a field left out of the layer, a type of `string[]` for `paths` or a `limit` that is
    // not required fails the comparison; a removal row with a field beyond these three fails the count.
    let fields = [
        ("removal", "paths", "string[]", true),
        ("removal", "limit", "integer", true),
        ("removal", "description", "string", true),
        ("seat_class", "removes", "removal[]", false),
        ("seat_class", "keeps", "removal[]", false),
    ];
    for (kind, field, ty, required) in fields {
        assert_eq!(
            declared(kind, field),
            (ty.to_string(), required),
            "{kind}.{field}"
        );
    }
    assert_eq!(
        seats::kinds().unwrap().get("removal").unwrap().fields.len(),
        3
    );
    assert!(seats::homma_kinds().iter().any(|k| k == "removal"));
}
