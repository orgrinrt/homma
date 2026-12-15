//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The role a start takes from its prompt: where it is written, where it is taken, where it is
//! said and not taken, and what a prompt that names none does.

mod support;

use std::path::Path;

use support::seats::text;
use support::start::{
    PROMPT_TABLE,
    asks,
    at,
    bound,
    bound_role,
    flag,
    local_role,
    own_file,
    prompt,
    prompt_with,
    run,
    said,
    without_a_role,
};
use support::steps::{ROLE, held, marks, with_steps};

/// The fixture whose roles are `builder` and `reviewer`, with no role set by the key, started
/// at `startup`, so no seat is bound.
fn unbound() -> tempfile::TempDir {
    let d = with_steps(PROMPT_TABLE, &[marks("own", "")], &[marks("theirs", "")]);
    without_a_role(d.path());
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!bound(d.path()));
    d
}

/// Whether the text holds the line that says a prompt's role is not taken.
fn not_taken(out: &std::process::Output) -> bool {
    text(out).lines().any(|l| l.contains("not taken"))
}

#[test]
fn a_role_a_prompt_names_is_written_where_the_clone_has_its_file_and_bound() {
    let d = unbound();
    own_file(d.path());
    let out = prompt(d.path(), "role: reviewer");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(local_role(d.path()).as_deref(), Some("reviewer"));
    assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
    let file = std::fs::read_to_string(d.path().join("homma.local.toml")).unwrap();
    assert!(
        file.contains("work = \"w\""),
        "the file's other keys stay: {file}"
    );
    // The next start finds it as the key.
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
}

#[test]
fn where_the_clone_has_no_file_the_role_is_bound_as_the_option_and_written_nowhere() {
    let d = unbound();
    let out = prompt(d.path(), "role: reviewer");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
    assert!(
        !d.path().join("homma.local.toml").exists(),
        "no file is made"
    );
    let kept = text(&out)
        .lines()
        .filter(|l| l.contains("homma local set session.role reviewer"))
        .count();
    assert_eq!(kept, 1, "one line says how it is kept: {}", said(&out));
    // Nothing keeps it: the next start finds no role.
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert!(!bound(d.path()));
}

#[test]
fn a_prompt_lacking_a_field_leaves_no_key_and_binds_nothing() {
    let d = unbound();
    asks(d.path(), &["ticket"]);
    own_file(d.path());
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(text(&out).contains("ticket"), "{}", said(&out));
    assert_eq!(local_role(d.path()), None, "no key is written");
    assert!(!bound(d.path()), "no seat is bound");
    assert!(!flag(d.path(), "accepted"));
    // The fields are those of the seat the named role gives: the reviewer's asks for none.
    let out = prompt(d.path(), "role: reviewer");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(local_role(d.path()).as_deref(), Some("reviewer"));
}

#[test]
fn the_next_prompt_after_one_lacking_a_field_is_read_for_the_role_again() {
    let d = unbound();
    asks(d.path(), &["ticket"]);
    own_file(d.path());
    assert_eq!(prompt(d.path(), "role: builder").status.code(), Some(2));
    let out = prompt(d.path(), "role: builder\nticket: t-3");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(local_role(d.path()).as_deref(), Some("builder"));
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
    assert!(flag(d.path(), "accepted"));
}

#[test]
fn a_role_no_row_answers_exits_two_naming_the_roles_and_binds_nothing() {
    let d = unbound();
    own_file(d.path());
    let out = prompt(d.path(), "role: nobody");
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    let said = text(&out);
    assert!(
        said.contains("builder") && said.contains("reviewer"),
        "{said}"
    );
    assert_eq!(local_role(d.path()), None);
    assert!(!bound(d.path()));
    assert!(!flag(d.path(), "accepted"));
}

#[test]
fn a_prompt_that_names_another_role_than_the_key_s_is_said_once_and_not_taken() {
    let d = with_steps(PROMPT_TABLE, &[marks("own", "")], &[marks("theirs", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
    let out = prompt(d.path(), "role: reviewer");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let printed = text(&out);
    let said_line: Vec<&str> = printed
        .lines()
        .filter(|l| l.contains("not taken"))
        .collect();
    assert_eq!(said_line.len(), 1, "{}", said(&out));
    assert!(
        said_line[0].contains("builder") && said_line[0].contains("reviewer"),
        "both roles are named: {}",
        said_line[0]
    );
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
}

#[test]
fn a_prompt_that_names_the_role_the_session_is_bound_as_says_nothing_of_it() {
    let d = with_steps(PROMPT_TABLE, &[marks("own", "")], &[]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!not_taken(&out), "{}", said(&out));
}

#[test]
fn a_prompt_that_names_another_role_than_the_variable_s_is_said_and_not_taken() {
    let d = with_steps(PROMPT_TABLE, &[marks("own", "")], &[marks("theirs", "")]);
    without_a_role(d.path());
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[(
        ROLE, "builder",
    )]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
    let out = prompt_with(d.path(), "role: reviewer", &[(ROLE, "builder")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(not_taken(&out), "{}", said(&out));
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
}

#[test]
fn a_prompt_that_names_another_role_than_the_key_a_prompt_wrote_is_said_and_not_taken() {
    let d = unbound();
    own_file(d.path());
    assert_eq!(prompt(d.path(), "role: reviewer").status.code(), Some(0));
    // A new start finds the key the prompt wrote.
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(not_taken(&out), "{}", said(&out));
    assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
    assert_eq!(
        local_role(d.path()).as_deref(),
        Some("reviewer"),
        "the key stays"
    );
}

#[test]
fn a_prompt_is_read_for_a_role_only_where_the_key_and_the_variable_name_none() {
    // Every combination of the key, the variable and a prompt's role field, the prompt naming
    // `builder`, `reviewer` or no role.
    let key = [None, Some("builder")];
    let var = [None, Some("reviewer")];
    let named = [None, Some("builder"), Some("reviewer")];
    for k in key {
        for v in var {
            for n in named {
                let what = format!("key {k:?}, variable {v:?}, prompt {n:?}");
                let d = with_steps(PROMPT_TABLE, &[marks("own", "")], &[marks("theirs", "")]);
                if k.is_none() {
                    without_a_role(d.path());
                }
                own_file(d.path());
                let vars: Vec<(&str, &str)> = v.iter().map(|v| (ROLE, *v)).collect();
                let out = run(d.path(), &[], "{\"source\":\"startup\"}", &vars);
                assert_eq!(out.status.code(), Some(0), "{what}: {}", said(&out));
                let words = n.map_or_else(|| "a prompt".to_string(), |n| format!("role: {n}"));
                let out = prompt_with(d.path(), &words, &vars);
                assert_eq!(out.status.code(), Some(0), "{what}: {}", said(&out));
                let first = v.or(k);
                let wanted = first.or(n);
                assert_eq!(bound_role(d.path()).as_deref(), wanted, "{what}");
                let differs = first.is_some() && n.is_some() && n != first;
                assert_eq!(not_taken(&out), differs, "{what}: {}", said(&out));
                let written = if first.is_none() { n } else { None };
                let local = local_role(d.path());
                assert_eq!(local.as_deref(), written, "{what}: the key written");
            }
        }
    }
}

/// Every combination of the key, the variable, the option and a prompt's role field, the option
/// handed to `homma start` where `at_start` and to `homma start prompt` otherwise: the option over
/// the variable over the key, a prompt read for a role only where those name none, and a role a
/// prompt wrote the key for alone.
fn combinations(at_start: bool) {
    let key = [None, Some("builder")];
    let var = [None, Some("reviewer")];
    let option = [None, Some("builder"), Some("reviewer")];
    let named = [None, Some("builder"), Some("reviewer")];
    for k in key {
        for v in var {
            for o in option {
                for n in named {
                    let what = format!(
                        "key {k:?}, variable {v:?}, option {o:?} at {}, prompt {n:?}",
                        if at_start { "the start" } else { "the prompt" }
                    );
                    let d = with_steps(PROMPT_TABLE, &[marks("own", "")], &[marks("theirs", "")]);
                    if k.is_none() {
                        without_a_role(d.path());
                    }
                    own_file(d.path());
                    let vars: Vec<(&str, &str)> = v.iter().map(|v| (ROLE, *v)).collect();
                    let flag: Vec<&str> = o.iter().flat_map(|o| ["--role", *o]).collect();
                    let mut args = Vec::new();
                    if at_start {
                        args.extend(&flag);
                    }
                    let out = run(d.path(), &args, "{\"source\":\"startup\"}", &vars);
                    assert_eq!(out.status.code(), Some(0), "{what}: {}", said(&out));
                    // The line that says the variable and the key differ is printed where both
                    // name a role and the two are not the same, and it names the option, taken
                    // over both, only where the start was handed one.
                    let printed = text(&out);
                    let differ = v.is_some() && k.is_some() && v != k;
                    assert_eq!(
                        printed.contains("`[session] role_var` names the role"),
                        differ,
                        "{what}: the line of the variable and the key: {printed}"
                    );
                    let optioned = differ && at_start && o.is_some();
                    assert_eq!(
                        printed.contains("the variable's is taken"),
                        differ && !optioned,
                        "{what}: the line says the variable's is taken: {printed}"
                    );
                    assert_eq!(
                        printed.contains("over both"),
                        optioned,
                        "{what}: the line says the option is taken over both: {printed}"
                    );
                    let words = n.map_or_else(|| "a prompt".to_string(), |n| format!("role: {n}"));
                    let mut args = vec!["prompt", "--text"];
                    if !at_start {
                        args.extend(&flag);
                    }
                    let out = run(d.path(), &args, &words, &vars);
                    assert_eq!(out.status.code(), Some(0), "{what}: {}", said(&out));
                    // At the start the option binds with the variable and the key; at the
                    // prompt it binds only a session that no start bound.
                    let at_the_start = if at_start { o.or(v).or(k) } else { v.or(k) };
                    let first = at_the_start.or(if at_start { None } else { o });
                    let wanted = first.or(n);
                    assert_eq!(bound_role(d.path()).as_deref(), wanted, "{what}");
                    let differs = first.is_some() && n.is_some() && n != first;
                    assert_eq!(not_taken(&out), differs, "{what}: {}", said(&out));
                    let written = if first.is_none() { n } else { None };
                    assert_eq!(
                        local_role(d.path()).as_deref(),
                        written,
                        "{what}: the key written"
                    );
                }
            }
        }
    }
}

/// Every combination of the key, the variable, the option and a prompt's role field, with no start
/// before the prompt, so the prompt finds a session no start bound: the role it binds is the
/// option's over the variable's over the key's, the prompt's only where those name none, and the
/// lines say it where the role the prompt names or the three differ.
fn prompts_alone() {
    let key = [None, Some("builder")];
    let var = [None, Some("reviewer")];
    let option = [None, Some("builder"), Some("reviewer")];
    let named = [None, Some("builder"), Some("reviewer")];
    for k in key {
        for v in var {
            for o in option {
                for n in named {
                    let what = format!("key {k:?}, variable {v:?}, option {o:?}, prompt {n:?}");
                    let d = with_steps(PROMPT_TABLE, &[marks("own", "")], &[marks("theirs", "")]);
                    if k.is_none() {
                        without_a_role(d.path());
                    }
                    own_file(d.path());
                    let vars: Vec<(&str, &str)> = v.iter().map(|v| (ROLE, *v)).collect();
                    let words = n.map_or_else(|| "a prompt".to_string(), |n| format!("role: {n}"));
                    let mut args = vec!["prompt", "--text"];
                    args.extend(o.iter().flat_map(|o| ["--role", *o]));
                    let out = run(d.path(), &args, &words, &vars);
                    assert_eq!(out.status.code(), Some(0), "{what}: {}", said(&out));
                    let printed = text(&out);
                    let first = o.or(v).or(k);
                    assert_eq!(bound_role(d.path()).as_deref(), first.or(n), "{what}");
                    let differs = first.is_some() && n.is_some() && n != first;
                    assert_eq!(not_taken(&out), differs, "{what}: {printed}");
                    let written = if first.is_none() { n } else { None };
                    assert_eq!(
                        local_role(d.path()).as_deref(),
                        written,
                        "{what}: the key written"
                    );
                    let differ = v.is_some() && k.is_some() && v != k;
                    assert_eq!(
                        printed.contains("`[session] role_var` names the role"),
                        differ,
                        "{what}: the line of the variable and the key: {printed}"
                    );
                    assert_eq!(
                        printed.contains("over both"),
                        differ && o.is_some(),
                        "{what}: the line names the option taken over both: {printed}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_option_of_a_prompt_alone_is_over_the_variable_and_the_key_and_said_where_they_differ() {
    prompts_alone();
}

#[test]
fn the_line_of_a_start_that_finds_no_role_says_how_a_role_is_set() {
    let d = unbound();
    let out = support::start::by_hand(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let printed = text(&out);
    let line = printed
        .lines()
        .find(|l| l.contains("no role is set"))
        .unwrap_or_else(|| panic!("the bind says no role is set: {printed}"));
    for how in ["homma local set session.role <role>", "--role"] {
        assert!(line.contains(how), "`{how}` is in the line: {line}");
    }
}

#[test]
fn the_fields_a_prompt_owes_are_those_of_the_seat_the_option_names_over_the_variable() {
    let d = unbound();
    asks(d.path(), &["ticket"]);
    own_file(d.path());
    let vars = [(ROLE, "reviewer")];
    let flags = ["prompt", "--text", "--role", "builder"];
    let out = run(d.path(), &flags, "some work", &vars);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(text(&out).contains("ticket"), "{}", said(&out));
    assert!(!bound(d.path()), "no seat is bound");
    let out = run(d.path(), &flags, "ticket: t-1", &vars);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
}

#[test]
fn the_option_the_variable_and_the_key_name_the_role_of_a_start_in_that_order() {
    combinations(true);
}

#[test]
fn the_option_of_a_prompt_binds_a_session_no_start_bound_over_the_variable_and_the_key() {
    combinations(false);
}

#[test]
fn a_session_with_no_binding_whose_first_prompt_names_no_role_lets_it_through() {
    let d = unbound();
    own_file(d.path());
    let out = prompt(d.path(), "just some work");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(flag(d.path(), "let_through"), "the record says so");
    assert!(!bound(d.path()));
    assert_eq!(
        held(d.path()).status.code(),
        Some(0),
        "bound nothing, refused nothing"
    );
    // A second prompt carrying the role's field is work: it binds nothing and prints nothing.
    let out = prompt(d.path(), "role: reviewer");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(text(&out), "");
    assert!(!bound(d.path()));
    assert_eq!(local_role(d.path()), None);
}

#[test]
fn a_prompt_that_binds_a_session_is_no_prompt_that_let_one_through() {
    let d = unbound();
    assert_eq!(prompt(d.path(), "role: reviewer").status.code(), Some(0));
    assert!(!flag(d.path(), "let_through"));
    assert!(flag(d.path(), "accepted"));
}

/// The prompt run over a clone where the key was written, never over the manifest.
#[test]
fn the_manifest_is_never_changed_by_a_prompt_that_names_a_role() {
    let d = unbound();
    own_file(d.path());
    let manifest = |root: &Path| std::fs::read_to_string(root.join("homma.toml")).unwrap();
    let before = manifest(d.path());
    assert_eq!(prompt(d.path(), "role: reviewer").status.code(), Some(0));
    assert_eq!(manifest(d.path()), before);
}
