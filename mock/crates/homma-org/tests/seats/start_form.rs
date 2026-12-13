//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The form of a composed step, the text a kept pass of its check rests on, compared byte for byte
//! with a literal.

use homma_api::Workspace;
use homma_org::seats::{self, Content, PlannedStep, StepForm};

use super::put;

/// The plan of the one seat the rows of two files give, the file `first` and the file `second`
/// each a layer of the rows.
fn planned(first: &str, second: &str) -> Vec<PlannedStep> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/rows.toml", first);
    put(d.path(), "registry/layer.toml", second);
    let content = Content::new(d.path(), Vec::new()).sources(Some(vec!["startup".to_string()]));
    let rows = seats::load(&content).unwrap();
    let ws =
        Workspace::parse("content_repo = \"git@example.invalid:someone/content.git\"\n").unwrap();
    let seats = seats::check(&rows, &ws, &[]).unwrap();
    seats[0].plan().to_vec()
}

const BASE: &str = "\
[[start_step]]
id = \"prepare\"
description = \"Prepares.\"
run = [\"true\"]

[[seat_class]]
id = \"c\"
description = \"d\"
steps = [\"prepare\", \"build\"]

[[seat]]
id = \"s\"
description = \"d\"
classes = [\"c\"]
";

const LAYER: &str = "\
[[start_step]]
id = \"build\"
description = \"Builds.\"
check = [\"tool\", \"--version\"]
run = [\"make\", \"all\"]
inputs = [\"Tool.lock\", \"src\"]
miss = \"report\"
limit = 600
when = [\"startup\"]
after = [\"prepare\"]
";

/// The form of the step `id` of `plan` as text.
fn form(plan: &[PlannedStep], id: &str) -> String {
    let step = plan.iter().find(|p| p.id == id).unwrap();
    StepForm::from(step).text().unwrap()
}

#[test]
fn the_form_of_a_composed_step_is_the_literal_text_of_its_fields_in_the_layers_order() {
    // Mutation: the fields written in the order of the struct that holds them, the id after the
    // fields, a field the row does not hold written empty, or `miss` left out where it reports
    // each change the literal below.
    let plan = planned(BASE, LAYER);
    assert_eq!(
        form(&plan, "build"),
        "id = \"build\"\nrun = [\"make\", \"all\"]\nafter = [\"prepare\"]\nwhen = [\"startup\"]\nlimit \
         = 600\nmiss = \"report\"\ninputs = [\"Tool.lock\", \"src\"]\ncheck = [\"tool\", \
         \"--version\"]\n"
    );
    // A field the row does not hold is left out: nothing of it is written, and `stop` is no word.
    assert_eq!(
        form(&plan, "prepare"),
        "id = \"prepare\"\nrun = [\"true\"]\n"
    );
}

#[test]
fn the_form_is_the_same_text_for_one_row_whichever_layer_gives_a_field_and_changes_with_any() {
    // Mutation: a form that leaves `inputs` or `limit` out gives one text for the two rows below.
    let plan = planned(BASE, LAYER);
    let again = planned(BASE, LAYER);
    assert_eq!(form(&plan, "build"), form(&again, "build"));
    for (from, to) in [
        ("limit = 600", "limit = 601"),
        (
            "inputs = [\"Tool.lock\", \"src\"]",
            "inputs = [\"Tool.lock\"]",
        ),
        ("miss = \"report\"", "miss = \"stop\""),
        (
            "check = [\"tool\", \"--version\"]",
            "check = [\"tool\", \"-V\"]",
        ),
    ] {
        let changed = planned(BASE, &LAYER.replace(from, to));
        assert_ne!(form(&plan, "build"), form(&changed, "build"), "{from}");
    }
}

#[test]
fn the_fields_of_the_form_are_written_in_the_order_the_layer_declares_a_start_step() {
    // Mutation: any reordering of the struct's fields, `inputs` before `miss` among them.
    let kinds = seats::kinds().unwrap();
    let declared: Vec<String> = kinds
        .get("start_step")
        .unwrap()
        .fields
        .iter()
        .map(|f| f.name.to_string())
        .collect();
    let every = "run = [\"true\"]\ncheck = [\"c\"]\ninputs = [\"i\"]\nlimit = 1\nmiss = \
                 \"report\"\nafter = [\"build\"]\nwhen = [\"startup\"]\nprompt = true";
    let plan = planned(
        &BASE.replace("run = [\"true\"]", every),
        "[[start_step]]\nid = \"build\"\ndescription = \"d\"\nrun = [\"true\"]\n",
    );
    let text = form(&plan, "prepare");
    let written: Vec<&str> = text
        .lines()
        .filter_map(|l| l.split_once(" = ").map(|(k, _)| k))
        .filter(|k| *k != "id")
        .collect();
    assert_eq!(
        written.len(),
        8,
        "every field the row holds is written: {text}"
    );
    let at = |k: &str| declared.iter().position(|d| d == k).unwrap();
    let positions: Vec<usize> = written.iter().map(|k| at(k)).collect();
    assert!(
        positions.windows(2).all(|w| w[0] < w[1]),
        "{written:?} is in the order of {declared:?}"
    );
}
