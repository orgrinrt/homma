//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The law of composition, generated from the one list of families the source
//! declares: among them the surface values, a keyed family over every value
//! type a class can give, and the guarded lists, a set family with a denying
//! side.
//!
//! Each case runs over one, two and three classes in every order of a seat's
//! classes and asserts the composed value, the classes it came from and
//! whether an answer decided it. A set family's case also runs over every order
//! of the items one class allows and, with a denying side, of those it denies.

use std::collections::BTreeMap;

use homma_org::seats::composition::{Answer, Keyed, Union};
use homma_org::seats::{
    Given,
    Items,
    KeyedComposed,
    KeyedRefusal,
    KeyedRefusals,
    compose_keyed,
    compose_union,
};

/// Every order of `n` classes, `c1` to `cn`.
fn orders(n: usize) -> Vec<Vec<String>> {
    fn go(left: Vec<String>, done: Vec<String>, out: &mut Vec<Vec<String>>) {
        if left.is_empty() {
            out.push(done);
            return;
        }
        for i in 0 .. left.len() {
            let mut l = left.clone();
            let picked = l.remove(i);
            let mut d = done.clone();
            d.push(picked);
            go(l, d, out);
        }
    }
    let mut out = Vec::new();
    go(
        (1 ..= n).map(|i| format!("c{i}")).collect(),
        Vec::new(),
        &mut out,
    );
    out
}

fn names(n: &[&str]) -> Vec<String> {
    n.iter().map(|s| (*s).to_string()).collect()
}

/// A class of a keyed family and the values it gives by key.
type ClassValues<F> = (String, Vec<(<F as Keyed>::Key, <F as Keyed>::Value)>);

/// A class of a keyed family and the values it gives by key, borrowed.
type ClassValuesRef<'a, F> = (&'a str, &'a [(<F as Keyed>::Key, <F as Keyed>::Value)]);

/// A set family's items by class, each with what the class allows and what it denies.
type ClassItems<F> = (Vec<<F as Union>::Item>, Vec<<F as Union>::Item>);

/// A class of a set family with the items it allows and the items it denies, borrowed.
type ClassItemsRef<'a, F> = (&'a str, &'a [<F as Union>::Item], &'a [<F as Union>::Item]);

/// A keyed family's composition of `gives`, a class and its one value at
/// `key` or none, in the order `order` lists the classes.
fn keyed<F: Keyed>(
    order: &[String],
    gives: &BTreeMap<&str, Option<F::Value>>,
    key: &F::Key,
    answers: &[Answer<F>],
) -> Result<KeyedComposed<F>, KeyedRefusals<F>> {
    let gifts: Vec<ClassValues<F>> = order
        .iter()
        .map(|c| {
            let v = gives[c.as_str()].clone();
            (c.clone(), v.into_iter().map(|v| (key.clone(), v)).collect())
        })
        .collect();
    let borrowed: Vec<ClassValuesRef<'_, F>> = gifts
        .iter()
        .map(|(c, g)| (c.as_str(), g.as_slice()))
        .collect();
    compose_keyed::<F>(&borrowed, answers)
}

fn keyed_matrix<F: Keyed>(key: F::Key, a: F::Value, b: F::Value, c: F::Value) {
    assert!(a != b && a != c && b != c, "the three samples differ");
    let given = |value: &F::Value, from: &[&str], answered| {
        BTreeMap::from([(key.clone(), Given {
            value: value.clone(),
            from: names(from),
            answered,
        })])
    };
    let answer = |v: &F::Value| vec![Answer::<F>::new(key.clone(), v.clone())];

    // 1. one class gives a value: the seat gets it.
    let one = BTreeMap::from([("c1", Some(a.clone()))]);
    for order in orders(1) {
        assert_eq!(
            keyed::<F>(&order, &one, &key, &[]),
            Ok(given(&a, &["c1"], false))
        );
    }
    // 2. two give the same value: the seat gets it, nothing refused.
    let same = BTreeMap::from([("c1", Some(a.clone())), ("c2", Some(a.clone()))]);
    // 3. and 4. two give different values, with the seat's answer and without.
    let differ = BTreeMap::from([("c1", Some(a.clone())), ("c2", Some(b.clone()))]);
    let clash = |gifts: &[(&str, &F::Value)]| {
        Err(vec![KeyedRefusal::Clash {
            key:   key.clone(),
            gifts: gifts
                .iter()
                .map(|(c, v)| ((*c).to_string(), (*v).clone()))
                .collect(),
        }])
    };
    let nothing = || {
        Err(vec![KeyedRefusal::AnswerToNothing {
            key: key.clone(),
        }])
    };
    let answers = |vs: &[&F::Value]| -> Vec<Answer<F>> {
        vs.iter()
            .map(|v| Answer::<F>::new(key.clone(), (*v).clone()))
            .collect()
    };
    let twice = || {
        Err(vec![KeyedRefusal::TwoAnswers {
            key: key.clone(),
        }])
    };
    let by_none = || {
        Err(vec![KeyedRefusal::AnswerNoClassGives {
            key: key.clone(),
        }])
    };
    for order in orders(2) {
        assert_eq!(
            keyed::<F>(&order, &same, &key, &[]),
            Ok(given(&a, &["c1", "c2"], false))
        );
        assert_eq!(
            keyed::<F>(&order, &differ, &key, &answer(&b)),
            Ok(given(&b, &["c2"], true))
        );
        assert_eq!(
            keyed::<F>(&order, &differ, &key, &[]),
            clash(&[("c1", &a), ("c2", &b)])
        );
        // 6. an answer where the classes agree is an answer to nothing.
        assert_eq!(keyed::<F>(&order, &same, &key, &answer(&a)), nothing());
        // 7. two answers of the seat at one key, in either order and whatever
        // the classes give: refused, and neither is taken.
        for gives in [&differ, &same] {
            for two in [[&a, &b], [&b, &a], [&b, &c]] {
                assert_eq!(keyed::<F>(&order, gives, &key, &answers(&two)), twice());
            }
        }
        // 8. an answer whose value none of the clashing classes gives:
        // refused, so a composed value never records an empty list of givers.
        assert_eq!(keyed::<F>(&order, &differ, &key, &answer(&c)), by_none());
    }
    // 5. three, two agreeing and one not: as 3 and 4.
    let three =
        BTreeMap::from([("c1", Some(a.clone())), ("c2", Some(a.clone())), ("c3", Some(b.clone()))]);
    // 6. and an answer where no class gives the key.
    let none = BTreeMap::from([("c1", None), ("c2", None), ("c3", None)]);
    for order in orders(3) {
        assert_eq!(
            keyed::<F>(&order, &three, &key, &answer(&a)),
            Ok(given(&a, &["c1", "c2"], true))
        );
        assert_eq!(
            keyed::<F>(&order, &three, &key, &[]),
            clash(&[("c1", &a), ("c2", &a), ("c3", &b)])
        );
        assert_eq!(keyed::<F>(&order, &none, &key, &answer(&a)), nothing());
        assert_eq!(keyed::<F>(&order, &none, &key, &[]), Ok(BTreeMap::new()));
        // 7. and 8. over three classes, and two answers where none gives the
        // key.
        assert_eq!(keyed::<F>(&order, &three, &key, &answer(&c)), by_none());
        assert_eq!(
            keyed::<F>(&order, &three, &key, &answers(&[&a, &b])),
            twice()
        );
        assert_eq!(
            keyed::<F>(&order, &none, &key, &answers(&[&a, &b])),
            twice()
        );
    }
}

/// A set family's composition of `gives`, a class with what it allows and what
/// it denies, in the order `order` lists the classes.
fn set<F: Union>(order: &[String], gives: &BTreeMap<&str, ClassItems<F>>) -> Items<F::Item> {
    let borrowed: Vec<ClassItemsRef<'_, F>> = order
        .iter()
        .map(|c| {
            let (allow, deny) = &gives[c.as_str()];
            (c.as_str(), allow.as_slice(), deny.as_slice())
        })
        .collect();
    compose_union::<F>(&borrowed)
}

fn set_matrix<F: Union>(x: F::Item, y: F::Item, z: F::Item) {
    let items = |pairs: &[(&F::Item, &[&str])]| -> BTreeMap<F::Item, Vec<String>> {
        pairs
            .iter()
            .map(|(i, from)| ((*i).clone(), names(from)))
            .collect()
    };
    // 8. disjoint items: the seat gets both.
    let disjoint =
        BTreeMap::from([("c1", (vec![x.clone()], vec![])), ("c2", (vec![y.clone()], vec![]))]);
    // 9. one item from two classes: once.
    let shared =
        BTreeMap::from([("c1", (vec![x.clone()], vec![])), ("c2", (vec![x.clone()], vec![]))]);
    for order in orders(2) {
        assert_eq!(set::<F>(&order, &disjoint), Items {
            allowed: items(&[(&x, &["c1"]), (&y, &["c2"])]),
            denied:  BTreeMap::new(),
        });
        assert_eq!(set::<F>(&order, &shared), Items {
            allowed: items(&[(&x, &["c1", "c2"])]),
            denied:  BTreeMap::new(),
        });
    }
    let three = BTreeMap::from([
        ("c1", (vec![x.clone(), y.clone()], vec![])),
        ("c2", (vec![y.clone()], vec![])),
        ("c3", (vec![z.clone()], vec![])),
    ]);
    for order in orders(3) {
        assert_eq!(set::<F>(&order, &three), Items {
            allowed: items(&[(&x, &["c1"]), (&y, &["c1", "c2"]), (&z, &["c3"])]),
            denied:  BTreeMap::new(),
        });
    }
    // 12. the items one class gives, in every order: the same seat.
    let all = [x.clone(), y.clone(), z.clone()];
    let permuted = |order: &[String]| -> Vec<F::Item> {
        order
            .iter()
            .map(|c| all[c[1 ..].parse::<usize>().unwrap() - 1].clone())
            .collect()
    };
    let one = names(&["c1"]);
    for order in orders(3) {
        let gives = BTreeMap::from([("c1", (permuted(&order), vec![]))]);
        assert_eq!(set::<F>(&one, &gives), Items {
            allowed: items(&[(&x, &["c1"]), (&y, &["c1"]), (&z, &["c1"])]),
            denied:  BTreeMap::new(),
        });
    }
    if !F::DENIES {
        return;
    }
    // 12, denied: what one class allows and another denies, each in every
    // order, under every order of the two classes.
    for allow in orders(3) {
        for deny in orders(3) {
            let d = permuted(&deny);
            let gives = BTreeMap::from([
                ("c1", (permuted(&allow), vec![])),
                ("c2", (vec![], d[.. 2].to_vec())),
            ]);
            for order in orders(2) {
                assert_eq!(set::<F>(&order, &gives), Items {
                    allowed: items(&[(&d[2], &["c1"])]),
                    denied:  items(&[(&d[0], &["c2"]), (&d[1], &["c2"])]),
                });
            }
        }
    }
    // 10. one allows an item, another denies it: not given, written as denied.
    let contested =
        BTreeMap::from([("c1", (vec![x.clone()], vec![])), ("c2", (vec![], vec![x.clone()]))]);
    // 11. denied and allowed by none: not given, written as denied.
    let denied =
        BTreeMap::from([("c1", (vec![y.clone()], vec![])), ("c2", (vec![], vec![z.clone()]))]);
    for order in orders(2) {
        assert_eq!(set::<F>(&order, &contested), Items {
            allowed: BTreeMap::new(),
            denied:  items(&[(&x, &["c2"])]),
        });
        assert_eq!(set::<F>(&order, &denied), Items {
            allowed: items(&[(&y, &["c1"])]),
            denied:  items(&[(&z, &["c2"])]),
        });
    }
    let mixed = BTreeMap::from([
        ("c1", (vec![x.clone(), y.clone()], vec![])),
        ("c2", (vec![y.clone()], vec![z.clone()])),
        ("c3", (vec![], vec![x.clone()])),
    ]);
    for order in orders(3) {
        assert_eq!(set::<F>(&order, &mixed), Items {
            allowed: items(&[(&y, &["c1", "c2"])]),
            denied:  items(&[(&x, &["c3"]), (&z, &["c2"])]),
        });
    }
}

/// Runs the matrix of each family a list declares, by its shape.
macro_rules! matrix {
    ($( $shape:ident $name:ident { $($body:tt)* } )*) => {
        $( matrix_one!($shape $name { $($body)* }); )*
    };
}

macro_rules! matrix_one {
    (keyed $name:ident {
        name: $n:expr,
        key: $k:ty,
        value: $v:ty,
        samples: [$( ($key:expr, $a:expr, $b:expr, $c:expr $(,)?) ),* $(,)?] $(,)?
    }) => {
        $( keyed_matrix::<$name>($key, $a, $b, $c); )*
    };
    (set $name:ident {
        name: $n:expr,
        item: $i:ty,
        denies: $d:expr,
        samples: ($x:expr, $y:expr, $z:expr $(,)?) $(,)?
    }) => {
        set_matrix::<$name>($x, $y, $z);
    };
}

#[test]
fn the_law_holds_for_every_family_the_source_declares() {
    use homma_org::seats::{
        AgentFacet,
        Calls,
        Dispatches,
        GuardedLists,
        PromptFields,
        Pushes,
        Reads,
        Removals,
        Steps,
        SurfaceValues,
    };
    homma_org::seat_families!(matrix);
}

/// The word of the value type a sample of a keyed family is.
trait TypeWord {
    fn type_word(&self) -> &'static str;
}

impl TypeWord for String {
    fn type_word(&self) -> &'static str {
        "text"
    }
}

impl TypeWord for homma_org::surface_keys::SurfaceValue {
    fn type_word(&self) -> &'static str {
        self.field()
    }
}

/// Each family the source declares, with the value types its samples cover
/// for a keyed one and whether it has a denying side for a set.
macro_rules! declared {
    ($( $shape:ident $name:ident { $($body:tt)* } )*) => {{
        let mut out: Vec<(&'static str, Vec<&'static str>, bool)> = Vec::new();
        $( out.push(declared_one!($shape $name { $($body)* })); )*
        out
    }};
}

macro_rules! declared_one {
    (keyed $name:ident {
        name: $n:expr,
        key: $k:ty,
        value: $v:ty,
        samples: [$( ($key:expr, $a:expr, $b:expr, $c:expr $(,)?) ),* $(,)?] $(,)?
    }) => {{
        let mut words: Vec<&'static str> = vec![$(
            TypeWord::type_word(&$a),
            TypeWord::type_word(&$b),
            TypeWord::type_word(&$c),
        )*];
        words.sort();
        words.dedup();
        ($n, words, false)
    }};
    (set $name:ident {
        name: $n:expr,
        item: $i:ty,
        denies: $d:expr,
        samples: ($x:expr, $y:expr, $z:expr $(,)?) $(,)?
    }) => {
        ($n, Vec::new(), $d)
    };
}

#[test]
fn the_source_declares_the_surface_values_over_every_value_type_and_the_guarded_lists_with_denies()
{
    let declared = homma_org::seat_families!(declared);
    let values = declared
        .iter()
        .find(|(n, ..)| *n == "surface values")
        .unwrap_or_else(|| panic!("no family of the surface values: {declared:?}"));
    assert_eq!(values.1, ["absent", "flag", "items", "number", "text"]);
    let lists = declared
        .iter()
        .find(|(n, ..)| *n == "guarded lists")
        .unwrap_or_else(|| panic!("no family of the guarded lists: {declared:?}"));
    assert!(lists.2, "the guarded lists have a denying side");
}

#[test]
fn the_source_declares_the_four_families_of_a_start_as_sets_with_no_denying_side() {
    let declared = homma_org::seat_families!(declared);
    for name in ["steps", "reads", "pushes", "prompt fields"] {
        let family = declared
            .iter()
            .find(|(n, ..)| *n == name)
            .unwrap_or_else(|| panic!("no family `{name}`: {declared:?}"));
        assert!(!family.2, "`{name}` has no denying side");
        assert!(
            family.1.is_empty(),
            "`{name}` is a set and not a keyed family"
        );
    }
    // The control: the family with a denying side is still one, so the check above can fail.
    assert!(declared.iter().any(|(_, _, denies)| *denies));
}

#[test]
fn the_source_declares_the_removals_as_a_set_with_a_denying_side() {
    // Mutation: leaving the family out of the one list, or declaring it with no denying side, so a
    // keep could not win over a removal another class gives.
    let declared = homma_org::seat_families!(declared);
    let family = declared
        .iter()
        .find(|(n, ..)| *n == "removals")
        .unwrap_or_else(|| panic!("no family `removals`: {declared:?}"));
    assert!(family.2, "`removals` has a denying side, the keeps");
    assert!(
        family.1.is_empty(),
        "`removals` is a set and not a keyed family"
    );
}
