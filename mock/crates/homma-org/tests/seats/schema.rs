//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The seat schema is homma's: the registry's shipped kinds declare none of
//! homma's kinds, rows of them read with no layer of homma's are refused as of
//! undeclared kinds, and a row of a mockspace naming a seat is refused when the
//! mockspace is read alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use mockspace_registry::{Kinds, Layer, RefDecl, RegistryEnv, load_registry_for};

use super::{CLASSES, SEATS, put};

/// A mockspace read alone: its own layers only, nothing of homma's.
struct Alone {
    root:   PathBuf,
    layers: Vec<String>,
    none:   BTreeMap<String, String>,
    names:  BTreeSet<String>,
}

impl Alone {
    fn new(root: &Path, layers: &[&str]) -> Self {
        Self {
            root:   root.to_path_buf(),
            layers: layers.iter().map(|l| (*l).to_string()).collect(),
            none:   BTreeMap::new(),
            names:  BTreeSet::new(),
        }
    }
}

impl RegistryEnv for Alone {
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
            .map(|text| {
                Layer {
                    label: "member",
                    text,
                }
            })
            .collect()
    }

    fn stores(&self) -> &[RefDecl] {
        &[]
    }

    fn roots(&self) -> &BTreeMap<String, String> {
        &self.none
    }

    fn frozen_roots(&self) -> &BTreeSet<String> {
        &self.names
    }

    fn prose_roots(&self) -> &BTreeMap<String, String> {
        &self.none
    }

    fn internal_roots(&self) -> &BTreeSet<String> {
        &self.names
    }

    fn space(&self) -> Option<&str> {
        None
    }
}

/// The refusals of a load of `env`, each as its line.
fn refusals(env: &Alone) -> Vec<String> {
    load_registry_for(env)
        .unwrap()
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn the_shipped_kinds_declare_none_of_homma_s_kinds() {
    let shipped = Kinds::from_layers(&[]).0;
    for kind in ["seat", "seat_class", "role"] {
        assert!(shipped.get(kind).is_none(), "`{kind}` is shipped");
    }
}

#[test]
fn rows_of_homma_s_kinds_read_with_no_layer_of_homma_s_are_refused_as_undeclared() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    let refused = refusals(&Alone::new(d.path(), &[]));
    for kind in ["seat", "seat_class", "role"] {
        assert!(
            refused.iter().any(|l| l.contains(kind)),
            "`{kind}` refused: {refused:?}"
        );
    }
    // The control: the same rows under homma's layer load.
    assert!(homma_org::seats::load(&homma_org::seats::Content::new(d.path(), Vec::new())).is_ok());
}

#[test]
fn a_row_of_a_mockspace_naming_a_seat_is_refused_when_read_alone() {
    let d = tempfile::tempdir().unwrap();
    let layer = "[[registry.namespace]]\nkey = \"task\"\n\n[[registry.namespace.field]]\nname \
                 = \"description\"\ntype = \"string\"\n\n[[registry.namespace.field]]\nname = \
                 \"seat\"\ntype = \"seat\"\n";
    put(
        d.path(),
        "registry/tasks.toml",
        "[[task]]\nid = \"one\"\ndescription = \"A task.\"\nseat = \"coord\"\n",
    );
    // The declaration naming a kind that does not exist is refused, and the
    // row of the kind it would have declared with it.
    let declared: Vec<String> = Kinds::from_layers(&[Layer {
        label: "member",
        text:  layer,
    }])
    .1
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(declared, [
        "`task` declares its field `seat` as `seat`, which is neither a type of the fixed set nor \
         a declared kind"
    ]);
    let refused = refusals(&Alone::new(d.path(), &[layer]));
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused[0].ends_with("/registry/tasks.toml:1: no layer declares the kind `task`"),
        "{refused:?}"
    );
    // The control: the same member with no field naming a seat loads.
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "registry/tasks.toml",
        "[[task]]\nid = \"one\"\ndescription = \"A task.\"\n",
    );
    let plain = "[[registry.namespace]]\nkey = \"task\"\n\n[[registry.namespace.field]]\nname \
                 = \"description\"\ntype = \"string\"\n";
    assert_eq!(
        refusals(&Alone::new(d.path(), &[plain])),
        Vec::<String>::new()
    );
}
