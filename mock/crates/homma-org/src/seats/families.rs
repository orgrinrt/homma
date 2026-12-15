//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The families a seat's classes give, declared by one list.
//!
//! [`seat_families!`](crate::seat_families) hands the list to the macro it is
//! given: [`declare_families!`](crate::declare_families) makes each family's
//! type and its impls of the contracts from it, and the test of the law makes
//! its matrix from the same list, so no family exists that the test does not
//! run over. Each entry carries the samples its matrix runs on: for a keyed
//! family a key with three values, every two of them different, so that two
//! classes may clash and an answer may give what neither gives; a flag has two
//! values, so its third is of another type.

use serde::Serialize;

/// The one key of the agent facet: the seat's main thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct MainThread;

/// Hands the list of the families a seat's classes give to the macro named,
/// as `keyed <Type> { name, key, value, samples }` and `set <Type> { name,
/// item, denies, samples }` entries.
#[macro_export]
macro_rules! seat_families {
    ($($then:tt)+) => {
        $($then)+ ! {
            keyed AgentFacet {
                name: "agent facet",
                key: $crate::seats::MainThread,
                value: ::std::string::String,
                samples: [(
                    $crate::seats::MainThread,
                    ::std::string::String::from("leading"),
                    ::std::string::String::from("reviewing"),
                    ::std::string::String::from("building"),
                )],
            }
            set Dispatches {
                name: "dispatches",
                item: ::std::string::String,
                denies: false,
                samples: (
                    ::std::string::String::from("reviewer"),
                    ::std::string::String::from("builder"),
                    ::std::string::String::from("planner"),
                ),
            }
            keyed SurfaceValues {
                name: "surface values",
                key: ::std::string::String,
                value: $crate::surface_keys::SurfaceValue,
                samples: [
                    (
                        ::std::string::String::from("model"),
                        $crate::surface_keys::SurfaceValue::Text("a".into()),
                        $crate::surface_keys::SurfaceValue::Text("b".into()),
                        $crate::surface_keys::SurfaceValue::Text("c".into()),
                    ),
                    (
                        ::std::string::String::from("turns"),
                        $crate::surface_keys::SurfaceValue::Number(1),
                        $crate::surface_keys::SurfaceValue::Number(2),
                        $crate::surface_keys::SurfaceValue::Number(3),
                    ),
                    (
                        ::std::string::String::from("quiet"),
                        $crate::surface_keys::SurfaceValue::Flag(true),
                        $crate::surface_keys::SurfaceValue::Flag(false),
                        $crate::surface_keys::SurfaceValue::Absent,
                    ),
                    (
                        ::std::string::String::from("servers"),
                        $crate::surface_keys::SurfaceValue::Items {
                            items: ::std::vec!["x".into()],
                            item_field: ::std::option::Option::Some("name".into()),
                        },
                        $crate::surface_keys::SurfaceValue::Items {
                            items: ::std::vec!["y".into()],
                            item_field: ::std::option::Option::Some("name".into()),
                        },
                        $crate::surface_keys::SurfaceValue::Items {
                            items: ::std::vec!["z".into()],
                            item_field: ::std::option::Option::Some("name".into()),
                        },
                    ),
                    (
                        ::std::string::String::from("gone"),
                        $crate::surface_keys::SurfaceValue::Absent,
                        $crate::surface_keys::SurfaceValue::Number(1),
                        $crate::surface_keys::SurfaceValue::Number(2),
                    ),
                ],
            }
            set Steps {
                name: "steps",
                item: ::std::string::String,
                denies: false,
                samples: (
                    ::std::string::String::from("fetch"),
                    ::std::string::String::from("build"),
                    ::std::string::String::from("verify"),
                ),
            }
            set Reads {
                name: "reads",
                item: ::std::string::String,
                denies: false,
                samples: (
                    ::std::string::String::from("notes"),
                    ::std::string::String::from("tools"),
                    ::std::string::String::from("site"),
                ),
            }
            set Pushes {
                name: "pushes",
                item: ::std::string::String,
                denies: false,
                samples: (
                    ::std::string::String::from("notes"),
                    ::std::string::String::from("tools"),
                    ::std::string::String::from("site"),
                ),
            }
            set PromptFields {
                name: "prompt fields",
                item: ::std::string::String,
                denies: false,
                samples: (
                    ::std::string::String::from("task"),
                    ::std::string::String::from("branch"),
                    ::std::string::String::from("goal"),
                ),
            }
            set Calls {
                name: "calls",
                item: ::std::string::String,
                denies: true,
                samples: (
                    ::std::string::String::from("Bash(homma search)"),
                    ::std::string::String::from("Bash(git restore *)"),
                    ::std::string::String::from("WebFetch"),
                ),
            }
            set Removals {
                name: "removals",
                item: ::std::string::String,
                denies: true,
                samples: (
                    ::std::string::String::from("caches"),
                    ::std::string::String::from("scratch"),
                    ::std::string::String::from("logs"),
                ),
            }
            set GuardedLists {
                name: "guarded lists",
                item: $crate::surface_keys::ListItem,
                denies: true,
                samples: (
                    $crate::surface_keys::ListItem {
                        key: ::std::vec!["permissions".into()],
                        item: "Bash(ls)".into(),
                    },
                    $crate::surface_keys::ListItem {
                        key: ::std::vec!["permissions".into()],
                        item: "Read".into(),
                    },
                    $crate::surface_keys::ListItem {
                        key: ::std::vec!["enabledPlugins".into()],
                        item: "a@b".into(),
                    },
                ),
            }
        }
    };
}

/// Declares each family of a list: its type, and its impls of `Family` and of
/// `Keyed` or `Union`.
#[macro_export]
macro_rules! declare_families {
    ($( $shape:ident $name:ident { $($body:tt)* } )*) => {
        $( $crate::declare_families!(@one $shape $name { $($body)* }); )*
    };
    (@one keyed $name:ident {
        name: $n:expr,
        key: $k:ty,
        value: $v:ty,
        $($rest:tt)*
    }) => {
        #[doc = concat!("The keyed family `", $n, "`.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;

        impl $crate::seats::composition::Family for $name {
            const NAME: &'static str = $n;
        }

        impl $crate::seats::composition::Keyed for $name {
            type Key = $k;
            type Value = $v;
        }
    };
    (@one set $name:ident {
        name: $n:expr,
        item: $i:ty,
        denies: $d:expr,
        $($rest:tt)*
    }) => {
        #[doc = concat!("The set family `", $n, "`.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;

        impl $crate::seats::composition::Family for $name {
            const NAME: &'static str = $n;
        }

        impl $crate::seats::composition::Union for $name {
            type Item = $i;

            const DENIES: bool = $d;
        }
    };
}

crate::seat_families!(crate::declare_families);
