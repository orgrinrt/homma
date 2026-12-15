//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The law of composition, written once over the contracts of `homma-api`.
//!
//! A keyed family: at each key, none giving a value gives nothing; every class
//! giving the same value gives it; different values take the seat's answer, and
//! with none the seat clashes; an answer where the classes do not clash is an
//! answer to nothing; two answers at one key, and an answer whose value none
//! of the clashing classes gives, are refused, so the classes a composed value
//! records as its givers are never empty. A set family: the allowed items of every class together,
//! less the denied items of every class together, a denied item written as
//! denied. The result is the same for every order of the classes and of the
//! items a class gives, and every value and item carries the classes that gave
//! it and whether an answer decided it.

use std::collections::{BTreeMap, BTreeSet};

use homma_api::composition::{Answer, Keyed, Union};
use serde::Serialize;

/// A composed value, with the classes that gave it and whether an answer
/// decided it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Given<V> {
    /// The value the seat gets.
    pub value:    V,
    /// The classes that gave this value, sorted.
    pub from:     Vec<String>,
    /// Whether the seat's answer decided it.
    pub answered: bool,
}

/// Why a keyed family does not compose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyedRefusal<K, V> {
    /// Classes give different values at the key and no answer decides it; each
    /// class with what it gives, sorted by class.
    Clash {
        key:   K,
        gifts: Vec<(String, V)>,
    },
    /// An answer at a key where the classes do not clash.
    AnswerToNothing {
        key: K,
    },
    /// Two answers of the seat at one key, of which taking either would
    /// decide which in silence.
    TwoAnswers {
        key: K,
    },
    /// An answer at a clash whose value none of the clashing classes gives:
    /// an answer chooses among what the classes give and adds nothing.
    AnswerNoClassGives {
        key: K,
    },
}

/// A set family composed: what is given and what is written as denied, each
/// item with the classes that gave it, sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Items<I: Ord> {
    /// The items given.
    pub allowed: BTreeMap<I, Vec<String>>,
    /// The items written as denied, with the classes that denied them.
    pub denied:  BTreeMap<I, Vec<String>>,
}

/// What each class of a keyed family `F` gives: the class and its values by key.
pub type KeyedGifts<'a, F> = [(&'a str, &'a [(<F as Keyed>::Key, <F as Keyed>::Value)])];

/// A keyed family `F` composed: each key with its value and the classes that gave it.
pub type KeyedComposed<F> = BTreeMap<<F as Keyed>::Key, Given<<F as Keyed>::Value>>;

/// Why a keyed family `F` does not compose, each refusal with its key.
pub type KeyedRefusals<F> = Vec<KeyedRefusal<<F as Keyed>::Key, <F as Keyed>::Value>>;

/// What each class of a set family `F` gives: the class, the items it allows and the items it
/// denies.
pub type UnionGifts<'a, F> = [(&'a str, &'a [<F as Union>::Item], &'a [<F as Union>::Item])];

/// Compose a keyed family `F` from what each class gives, a class and its
/// values by key, under the seat's answers.
pub fn compose_keyed<F: Keyed>(
    gifts: &KeyedGifts<'_, F>,
    answers: &[Answer<F>],
) -> Result<KeyedComposed<F>, KeyedRefusals<F>> {
    let mut by_key: BTreeMap<F::Key, BTreeMap<String, F::Value>> = BTreeMap::new();
    for (class, given) in gifts {
        for (k, v) in *given {
            by_key
                .entry(k.clone())
                .or_default()
                .insert((*class).to_string(), v.clone());
        }
    }
    let mut composed = BTreeMap::new();
    let mut refused = Vec::new();
    let keys: BTreeSet<F::Key> = by_key
        .keys()
        .cloned()
        .chain(answers.iter().map(|a| a.key().clone()))
        .collect();
    for key in keys {
        let gives = by_key.remove(&key).unwrap_or_default();
        let mut at = answers.iter().filter(|a| *a.key() == key);
        let answer = at.next();
        if at.next().is_some() {
            refused.push(KeyedRefusal::TwoAnswers {
                key,
            });
            continue;
        }
        let first = gives.values().next();
        let agree = first.is_some_and(|f| gives.values().all(|v| v == f));
        match (answer, first) {
            (Some(_), None) => {
                refused.push(KeyedRefusal::AnswerToNothing {
                    key,
                })
            },
            (Some(_), Some(_)) if agree => {
                refused.push(KeyedRefusal::AnswerToNothing {
                    key,
                })
            },
            (None, Some(v)) if agree => {
                let value = v.clone();
                composed.insert(key, Given {
                    value,
                    from: gives.into_keys().collect(),
                    answered: false,
                });
            },
            (Some(a), Some(_)) if !gives.values().any(|v| v == a.value()) => {
                refused.push(KeyedRefusal::AnswerNoClassGives {
                    key,
                })
            },
            (Some(a), Some(_)) => {
                let from = gives
                    .iter()
                    .filter(|(_, v)| *v == a.value())
                    .map(|(c, _)| c.clone())
                    .collect();
                composed.insert(key, Given {
                    value: a.value().clone(),
                    from,
                    answered: true,
                });
            },
            (None, Some(_)) => {
                refused.push(KeyedRefusal::Clash {
                    key,
                    gifts: gives.into_iter().collect(),
                })
            },
            (None, None) => {},
        }
    }
    if refused.is_empty() { Ok(composed) } else { Err(refused) }
}

/// Compose a set family `F` from what each class allows and denies.
///
/// A family with no denying side has no row that denies, so a denied item
/// handed for one is not read.
pub fn compose_union<F: Union>(gifts: &UnionGifts<'_, F>) -> Items<F::Item> {
    let mut allowed: BTreeMap<F::Item, BTreeSet<String>> = BTreeMap::new();
    let mut denied: BTreeMap<F::Item, BTreeSet<String>> = BTreeMap::new();
    for (class, allow, deny) in gifts {
        for i in *allow {
            allowed
                .entry(i.clone())
                .or_default()
                .insert((*class).to_string());
        }
        if F::DENIES {
            for i in *deny {
                denied
                    .entry(i.clone())
                    .or_default()
                    .insert((*class).to_string());
            }
        }
    }
    allowed.retain(|i, _| !denied.contains_key(i));
    let sorted = |m: BTreeMap<F::Item, BTreeSet<String>>| {
        m.into_iter()
            .map(|(i, from)| (i, from.into_iter().collect()))
            .collect()
    };
    Items {
        allowed: sorted(allowed),
        denied:  sorted(denied),
    }
}
