//! Does a kind homma declares, in a layer homma hands the registry, load one row through upstream
//! mockspace's registry crate as its trunk stands, and what does a higher layer do to its fields?
//!
//! Seven runs:
//! 1. homma's layer alone over `fixture/`: the kinds fold and the rows load.
//! 2. homma's layer, then a content repository's layer that retypes `seat.classes` to `string`.
//! 3. no homma layer: the rows name a kind nobody declared.
//! 4. homma's layer over `fixture-unknown-class/`: a seat names a class no row declares.
//! 5. the retype of run 2, found by folding homma's layer alone and comparing.
//! 6. a manifest's whole text as the content repository's layer, adding a field.
//! 7. homma's layer over `fixture-subdir/`: rows in a subdirectory of `registry/`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use mockspace_registry::{Kinds, Layer, RefDecl, RegistryEnv, load_registry_for};

/// homma's layer, in the one form a declaration layer takes on the trunk.
const HOMMA_LAYER: &str = r#"
[[registry.namespace]]
key = "seat_class"
description = "What is given."

[[registry.namespace.field]]
name = "description"
type = "string"
required = true

[[registry.namespace.field]]
name = "dispatches"
type = "seat_class[]"

[[registry.namespace]]
key = "seat"
description = "The standing row a session runs on."

[[registry.namespace.field]]
name = "description"
type = "string"
required = true

[[registry.namespace.field]]
name = "classes"
type = "seat_class[]"
required = true
"#;

/// A higher layer of the content repository, retyping one of homma's fields.
const RETYPING_LAYER: &str = r#"
[[registry.namespace]]
key = "seat"

[[registry.namespace.field]]
name = "classes"
type = "string"
required = false
"#;

struct SketchEnv {
    root:   PathBuf,
    layers: Vec<(&'static str, &'static str)>,
    roots:  BTreeMap<String, String>,
    names:  BTreeSet<String>,
    prose:  BTreeMap<String, String>,
}

impl RegistryEnv for SketchEnv {
    fn repo_root(&self) -> &Path {
        &self.root
    }

    fn mock_dir(&self) -> &Path {
        &self.root
    }

    fn docs_dir(&self) -> &Path {
        &self.root
    }

    fn declarations(&self) -> Vec<Layer<'_>> {
        self.layers
            .iter()
            .map(|(label, text)| {
                Layer {
                    label,
                    text,
                }
            })
            .collect()
    }

    fn stores(&self) -> &[RefDecl] {
        &[]
    }

    fn roots(&self) -> &BTreeMap<String, String> {
        &self.roots
    }

    fn frozen_roots(&self) -> &BTreeSet<String> {
        &self.names
    }

    fn prose_roots(&self) -> &BTreeMap<String, String> {
        &self.prose
    }

    fn internal_roots(&self) -> &BTreeSet<String> {
        &self.names
    }

    fn space(&self) -> Option<&str> {
        Some("workspace")
    }
}

fn run(title: &str, layers: Vec<(&'static str, &'static str)>) {
    run_in("fixture", title, layers);
}

fn run_in(fixture: &str, title: &str, layers: Vec<(&'static str, &'static str)>) {
    println!("== {title}");
    let env = SketchEnv {
        root: Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture),
        layers,
        roots: BTreeMap::new(),
        names: BTreeSet::new(),
        prose: BTreeMap::new(),
    };
    let (kinds, refusals) = Kinds::from_layers(&env.declarations());
    for r in &refusals {
        println!("kinds refusal: {r:?}");
    }
    match kinds.get("seat").and_then(|k| k.field("classes")) {
        Some(f) => println!("seat.classes: type {:?}, required {}", f.ty, f.required),
        None => println!("seat.classes: not declared"),
    }
    if let Some(k) = kinds.get("seat") {
        let names: Vec<&str> = k.fields.iter().map(|f| f.name.as_str()).collect();
        println!("seat fields: {names:?}");
    }
    match load_registry_for(&env) {
        Err(e) => println!("load error: {e:?}"),
        Ok(reg) => {
            for row in reg.rows() {
                println!(
                    "row {:?} classes = {:?}",
                    row.kind().map(|k| k.name.as_str()),
                    row.field("classes")
                );
            }
            for r in reg.refusals() {
                println!("registry refusal: {r:?}");
            }
        },
    }
}

fn main() {
    run("homma's layer alone", vec![("homma", HOMMA_LAYER)]);
    run("homma's layer, then a layer retyping seat.classes", vec![
        ("homma", HOMMA_LAYER),
        ("content", RETYPING_LAYER),
    ]);
    run("no homma layer", vec![]);
    run_in(
        "fixture-unknown-class",
        "homma's layer, a seat naming a class no row declares",
        vec![("homma", HOMMA_LAYER)],
    );
    detect_retype();
    run(
        "homma's layer, then a manifest's whole text as the content repository's layer",
        vec![("homma", HOMMA_LAYER), ("manifest", MANIFEST_LAYER)],
    );
    run_in(
        "fixture-subdir",
        "homma's layer, rows in a subdirectory of registry/",
        vec![("homma", HOMMA_LAYER)],
    );
}

/// A manifest's whole text: tables of other readers beside one `[[registry.namespace]]` that
/// adds a field to homma's `seat`.
const MANIFEST_LAYER: &str = r#"
[workspace]
name = "fixture"

[[agent.hooks.PreToolUse]]
matcher = "Bash"
run = "scripts/guard"

[[registry.namespace]]
key = "seat"

[[registry.namespace.field]]
name = "note"
type = "string"
"#;

/// Whether homma can tell a retype by folding its own layer alone and comparing each of its
/// fields with the fold of every layer.
fn detect_retype() {
    println!("== a retype found by comparing folds");
    let own = [Layer {
        label: "homma",
        text:  HOMMA_LAYER,
    }];
    let all = [
        Layer {
            label: "homma",
            text:  HOMMA_LAYER,
        },
        Layer {
            label: "content",
            text:  RETYPING_LAYER,
        },
    ];
    let (alone, _) = Kinds::from_layers(&own);
    let (folded, _) = Kinds::from_layers(&all);
    for kind in ["seat", "seat_class"] {
        let (Some(a), Some(f)) = (alone.get(kind), folded.get(kind)) else {
            println!("{kind}: missing from a fold");
            continue;
        };
        for field in &a.fields {
            match f.field(&field.name) {
                Some(g) if g.ty == field.ty && g.required == field.required => {},
                Some(g) => {
                    println!(
                        "{kind}.{}: homma declares {:?} required {}, the fold gives {:?} required {}",
                        field.name, field.ty, field.required, g.ty, g.required
                    )
                },
                None => println!("{kind}.{}: gone from the fold", field.name),
            }
        }
    }
}
