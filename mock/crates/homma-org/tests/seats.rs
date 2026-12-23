//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! homma's kinds `seat`, `seat_class` and `role`, read through the registry from
//! the content repository's `registry/`, and the checks the registry does not
//! make.

use std::fs;
use std::path::Path;

use homma_api::{AbsPath, Denied, Root};
use homma_org::seats::{self, ComposedSeat, Content, RecordedRows, RoleTarget, Rows};

#[path = "seats/calls.rs"]
mod calls;
#[path = "seats/check.rs"]
mod check;
#[path = "seats/commands.rs"]
mod commands;
#[path = "seats/denying.rs"]
mod denying;
#[path = "seats/head.rs"]
mod head;
#[path = "seats/layer_kinds.rs"]
mod layer_kinds;
#[path = "seats/matching.rs"]
mod matching;
#[path = "seats/offered.rs"]
mod offered;
#[path = "seats/overlay.rs"]
mod overlay;
#[path = "seats/protected.rs"]
mod protected;
#[path = "seats/recorded_denials.rs"]
mod recorded_denials;
#[path = "seats/schema.rs"]
mod schema;
#[path = "seats/tools.rs"]
mod tools;

/// Write `text` at `rel` under `root`, making its directories.
fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// The rows `rows` give the seat `seat` as a bind writes them into a binding record, read back
/// from the record by the read a later verb makes. The record holds no key rows.
fn recorded(rows: &Rows, seat: &ComposedSeat) -> RecordedRows {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let file = dir.join("seat.toml");
    let mut record = toml::Table::new();
    record.insert("keys".into(), toml::Value::Array(Vec::new()));
    RecordedRows::write(&file, &record, rows, seat).unwrap();
    // A real deny list, of a home somewhere else, so the read is the one that ships.
    let home = tempfile::tempdir().unwrap();
    let home = AbsPath::new(home.path().canonicalize().unwrap()).unwrap();
    let root = Root::new(&AbsPath::new(dir).unwrap(), Denied::under_home(&home)).unwrap();
    let file = root.contain(&AbsPath::new(file).unwrap()).unwrap();
    RecordedRows::recorded_in(&file).expect("the record reads")
}

const CLASSES: &str = "\
[[seat_class]]
id = \"coordinator\"
description = \"Runs the helpers.\"
agent = \"coordinating\"
dispatches = [\"reviewer\"]

[[seat_class]]
id = \"reviewer\"
description = \"Reads a diff.\"
agent = \"reviewing\"
";

const SEATS: &str = "\
[[seat]]
id = \"coord\"
description = \"The primary coordinator's seat.\"
classes = [\"coordinator\"]
identity = \"agent_one\"

[[role]]
id = \"coordinator\"
description = \"Starts a coordinator.\"
seat = \"coord\"

[[role]]
id = \"review\"
description = \"Starts a reviewer.\"
classes = [\"reviewer\"]
";

#[test]
fn homma_s_layer_declares_the_seat_the_class_and_the_role_with_the_fields_its_code_reads() {
    let kinds = seats::kinds().unwrap();
    let fields = |kind: &str| -> Vec<String> {
        let k = kinds
            .get(kind)
            .unwrap_or_else(|| panic!("`{kind}` is declared"));
        let mut f: Vec<String> = k.fields.iter().map(|f| f.name.clone()).collect();
        f.sort();
        f
    };
    assert_eq!(fields("seat"), [
        "agent",
        "answers",
        "classes",
        "description",
        "identity"
    ]);
    assert_eq!(fields("seat_class"), [
        "agent",
        "denies",
        "description",
        "dispatches",
        "keeps",
        "lists",
        "prompt_fields",
        "pushes",
        "reads",
        "removes",
        "steps",
        "tools",
        "values"
    ]);
    assert_eq!(fields("role"), ["classes", "description", "seat"]);
}

#[test]
fn a_row_of_each_kind_loads_from_the_registry_of_the_content_repository() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();

    let coord = &rows.seats()["coord"];
    assert_eq!(coord.classes.as_slice(), ["coordinator"]);
    assert_eq!(coord.identity.as_deref(), Some("agent_one"));
    assert_eq!(coord.agent, None);
    assert_eq!(coord.file, "registry/seats.toml");

    let c = &rows.classes()["coordinator"];
    assert_eq!(c.agent.as_deref(), Some("coordinating"));
    assert_eq!(c.dispatches, ["reviewer"]);
    assert!(rows.classes()["reviewer"].dispatches.is_empty());

    let role = &rows.roles()["coordinator"];
    assert_eq!(role.target, RoleTarget::Seat("coord".into()));
    match &rows.roles()["review"].target {
        RoleTarget::Classes(c) => assert_eq!(c.as_slice(), ["reviewer"]),
        other => panic!("a role naming classes, got {other:?}"),
    }
}

#[test]
fn rows_load_from_a_subdirectory_of_the_registry() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/seats/classes.toml", CLASSES);
    put(d.path(), "registry/seats/coord.toml", SEATS);
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();
    assert_eq!(rows.seats()["coord"].file, "registry/seats/coord.toml");
    assert_eq!(rows.classes().len(), 2);
}

#[test]
fn a_content_layer_adding_a_field_of_its_own_still_loads_homma_s_rows() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    let manifest = "[workspace]\nname = \"w\"\n\n[[registry.namespace]]\nkey = \"seat\"\n\n\
                    [[registry.namespace.field]]\nname = \"note\"\ntype = \"string\"\n";
    let rows = seats::load(&Content::new(d.path(), vec![(
        "homma.toml".into(),
        manifest.into(),
    )]))
    .unwrap();
    assert_eq!(rows.seats().len(), 1);
}

/// homma's kinds, and each of their fields with its spelled type and whether it
/// is required, as homma's layer alone gives them.
fn homma_fields() -> Vec<(String, String, String, bool)> {
    let kinds = seats::kinds().unwrap();
    let mut out = Vec::new();
    for kind in ["seat", "seat_class", "role"] {
        for f in &kinds.get(kind).unwrap().fields {
            out.push((
                kind.to_string(),
                f.name.clone(),
                f.ty.to_string(),
                f.required,
            ));
        }
    }
    assert!(out.len() >= 10, "every field of the three kinds: {out:?}");
    out
}

/// The refusals of a load of an empty `registry/` under one more layer.
fn refusals_under(layer: &str) -> Vec<String> {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("registry")).unwrap();
    let content = Content::new(d.path(), vec![("homma.toml".into(), layer.into())]);
    match seats::load(&content) {
        Ok(_) => Vec::new(),
        Err(refused) => refused.iter().map(|r| r.line().to_string()).collect(),
    }
}

fn redeclare(kind: &str, field: &str, ty: &str, required: bool) -> String {
    format!(
        "[[registry.namespace]]\nkey = \"{kind}\"\n\n[[registry.namespace.field]]\nname = \
         \"{field}\"\ntype = \"{ty}\"\nrequired = {required}\n"
    )
}

#[test]
fn a_higher_layer_retyping_any_field_of_homma_s_kinds_is_refused_naming_it() {
    for (kind, field, ty, required) in homma_fields() {
        let other = if ty == "string" { "integer" } else { "string" };
        let refused = refusals_under(&redeclare(&kind, &field, other, required));
        assert!(
            refused.iter().any(|l| {
                l.contains(&format!("`{kind}`"))
                    && l.contains(&format!("`{field}`"))
                    && l.contains("`homma.toml`")
            }),
            "{kind}.{field} retyped to {other}: {refused:?}"
        );
    }
}

#[test]
fn a_higher_layer_un_requiring_a_required_field_of_homma_s_is_refused_naming_it() {
    let required: Vec<_> = homma_fields().into_iter().filter(|f| f.3).collect();
    assert!(!required.is_empty());
    for (kind, field, ty, _) in required {
        let refused = refusals_under(&redeclare(&kind, &field, &ty, false));
        assert!(
            refused
                .iter()
                .any(|l| l.contains(&format!("`{kind}`")) && l.contains(&format!("`{field}`"))),
            "{kind}.{field} made optional: {refused:?}"
        );
    }
}

#[test]
fn a_higher_layer_leaving_homma_s_fields_as_they_are_is_refused_nothing() {
    // The control: every field declared again exactly as homma's layer has it,
    // and a field of the content repository's own added, prints nothing.
    for (kind, field, ty, required) in homma_fields() {
        assert_eq!(
            refusals_under(&redeclare(&kind, &field, &ty, required)),
            Vec::<String>::new(),
            "{kind}.{field} as homma has it"
        );
    }
    assert!(refusals_under(&redeclare("seat", "note", "string", false)).is_empty());
    assert!(refusals_under("[workspace]\nname = \"w\"\n").is_empty());
}

#[test]
fn homma_s_own_layer_folds_with_no_refusal() {
    let lines: Vec<String> = match seats::kinds() {
        Ok(_) => Vec::new(),
        Err(refused) => refused.iter().map(ToString::to_string).collect(),
    };
    assert_eq!(lines, Vec::<String>::new());
}

#[test]
fn a_content_layer_whose_declarations_do_not_fold_is_refused_naming_it() {
    let refused = refusals_under(
        "[[registry.namespace]]\nkey = \"note\"\n\n[[registry.namespace.field]]\nname = \
         \"body\"\ntype = \"no such type\"\n",
    );
    assert!(
        refused
            .iter()
            .any(|l| l.contains("`homma.toml`") && l.contains("no such type")),
        "{refused:?}"
    );
}

/// The refusals of a load of `CLASSES` and `SEATS` with `extra` beside them.
fn refusals_with(extra: &str) -> Vec<String> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(
        d.path(),
        "registry/values.toml",
        "[[surface_key]]\nid = \"effort\"\nkey = [\"effortLevel\"]\nform = \"setting\"\n\n\
         [[surface_value]]\nid = \"effort_high\"\nkey = \"effort\"\nnumber = 3\n",
    );
    put(d.path(), "registry/probe.toml", extra);
    match seats::load(&Content::new(d.path(), Vec::new())) {
        Ok(_) => Vec::new(),
        Err(refused) => refused.iter().map(|r| r.line().to_string()).collect(),
    }
}

/// A row `probe` of `kind` with its required fields and `field` naming `id`.
fn probe(kind: &str, field: &str, list: bool, id: &str) -> String {
    let value = if list { format!("[\"{id}\"]") } else { format!("\"{id}\"") };
    let mut row = format!("[[{kind}]]\nid = \"probe\"\ndescription = \"A probe.\"\n");
    if kind == "seat" && field != "classes" {
        row.push_str("classes = [\"coordinator\"]\n");
    }
    row.push_str(&format!("{field} = {value}\n"));
    row
}

#[test]
fn every_reference_field_naming_no_row_is_refused_naming_the_row_and_the_field_and_never_the_name()
{
    let refs: Vec<_> = homma_fields()
        .into_iter()
        .filter(|(_, _, ty, _)| ty.trim_end_matches("[]") != "string")
        .collect();
    assert_eq!(
        refs.len(),
        14,
        "every reference field of homma's kinds: {refs:?}"
    );
    for (kind, field, ty, _) in refs {
        let list = ty.ends_with("[]");
        let target_kind = ty.trim_end_matches("[]");
        // The name no row answers is not printed: the row, its file and the
        // field say where it lies.
        let line = format!(
            "the {kind} `probe` in registry/probe.toml names in `{field}` a {target_kind} no row \
             answers"
        );
        let refused = refusals_with(&probe(&kind, &field, list, "nowhere"));
        assert!(refused.contains(&line), "{kind}.{field}: {refused:?}");
        assert!(
            !refused.iter().any(|l| l.contains("nowhere")),
            "{kind}.{field}: {refused:?}"
        );
        // The control: the same field naming a row that is there is refused
        // nothing for its reference.
        let target = match target_kind {
            "seat" => "coord",
            "surface_value" => "effort_high",
            "start_step" => "warm",
            "repository" => "stash",
            "tool" => "search",
            "denial" => "no_restore",
            "removal" => "scratch",
            _ => "reviewer",
        };
        let rows_there = "[[start_step]]\nid = \"warm\"\ndescription = \"d\"\nrun = [\"true\"]\n\n\
                          [[repository]]\nid = \"stash\"\ndescription = \"d\"\nremote = \"x/y\"\n\n\
                          [[tool]]\nid = \"search\"\ndescription = \"d\"\nverb = [\"search\"]\nreach \
                          = \"host\"\n\n[[denial]]\nid = \"no_restore\"\nreason = \"r\"\ninstead = \
                          \"i\"\ntool = \"Bash\"\n\n[[removal]]\nid = \"scratch\"\ndescription = \
                          \"d\"\npaths = [\"/x/y\"]\nlimit = 5\n\n";
        let kept = refusals_with(&format!(
            "{rows_there}{}",
            probe(&kind, &field, list, target)
        ));
        assert!(
            !kept.contains(&line),
            "{kind}.{field} naming `{target}`: {kept:?}"
        );
        assert!(
            !kept
                .iter()
                .any(|l| l.contains("`probe`") && l.contains(&format!("`{field}`"))),
            "{kind}.{field} naming `{target}`: {kept:?}"
        );
    }
}
