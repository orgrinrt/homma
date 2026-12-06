//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a session is: the role row its start bound, by name, and where it runs.

use homma_api::session::{Place, RoleName, Session};

#[test]
fn a_role_name_of_the_reference_standard_is_taken() {
    for name in ["coordinator", "helper", "a", "seat_two", "r2d2"] {
        let r = RoleName::new(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(r.as_str(), name);
        assert_eq!(r.to_string(), name);
        assert_eq!(name.parse::<RoleName>().unwrap(), r);
    }
}

#[test]
fn an_empty_role_name_is_refused() {
    let err = RoleName::new("").unwrap_err();
    assert!(err.to_string().contains("empty"), "{err}");
}

#[test]
fn a_role_name_with_a_path_separator_is_refused_naming_it() {
    for name in ["a/b", "a\\b", "/helper", "helper/"] {
        let err = RoleName::new(name).unwrap_err();
        assert!(
            err.to_string().contains(&format!("`{name}`")),
            "{name}: {err}"
        );
    }
}

#[test]
fn a_role_name_opening_on_a_digit_is_refused_naming_it() {
    for name in ["2nd", "0", "9helper"] {
        let err = RoleName::new(name).unwrap_err();
        assert!(
            err.to_string().contains(&format!("`{name}`")),
            "{name}: {err}"
        );
    }
}

#[test]
fn a_role_name_reads_from_a_text_in_a_manifest() {
    #[derive(serde::Deserialize)]
    struct T {
        role: RoleName,
    }
    let t: T = toml::from_str("role = \"helper\"\n").unwrap();
    assert_eq!(t.role.as_str(), "helper");
    // The control: the same read refuses a name the standard refuses.
    assert!(toml::from_str::<T>("role = \"2nd\"\n").is_err());
}

#[test]
fn a_session_holds_its_role_or_none_and_its_place() {
    let bound = Session {
        role:  Some(RoleName::new("helper").unwrap()),
        place: Place::Cloud,
    };
    assert_eq!(bound.role.as_ref().map(RoleName::as_str), Some("helper"));
    let none = Session::every(Place::Local);
    assert_eq!(none.role, None);
    assert_eq!(none.place, Place::Local);
}

#[test]
fn the_cloud_variable_is_cloud_only_when_exactly_one() {
    assert_eq!(Place::from_cloud_var(Some("1")), Place::Cloud);
    // The control: `0` is written on purpose to say it is not a cloud container.
    assert_eq!(Place::from_cloud_var(Some("0")), Place::Local);
    assert_eq!(Place::from_cloud_var(Some("")), Place::Local);
    assert_eq!(Place::from_cloud_var(Some("true")), Place::Local);
    assert_eq!(Place::from_cloud_var(None), Place::Local);
}

#[test]
fn a_place_word_round_trips() {
    for p in Place::ALL {
        assert_eq!(p.word().parse::<Place>(), Ok(p));
    }
}

fn table(text: &str) -> Result<homma_api::SessionConfig, toml::de::Error> {
    toml::from_str(text)
}

#[test]
fn a_session_table_reads_its_cloud_variable_role_and_role_variable() {
    let t = table("cloud_var = \"GLADE_CLOUD\"\nrole = \"helper\"\nrole_var = \"GLADE_ROLE\"\n")
        .unwrap();
    assert_eq!(t.cloud_var, "GLADE_CLOUD");
    assert_eq!(t.role.as_ref().map(|r| r.as_str()), Some("helper"));
    assert_eq!(t.role_var.as_deref(), Some("GLADE_ROLE"));
}

#[test]
fn a_session_table_with_neither_role_key_has_no_role_and_no_variable() {
    let t = table("").unwrap();
    assert_eq!(t.role, None);
    // `role_var` has no default: unset, no variable is read at all.
    assert_eq!(t.role_var, None);
    assert_eq!(t, homma_api::SessionConfig::default());
}

#[test]
fn a_session_table_refuses_a_key_it_does_not_know_naming_it() {
    // `rows` among them: no key says where registry rows lie.
    for key in ["rows", "cloud", "roles"] {
        let err = table(&format!("{key} = \"x\"\n")).unwrap_err();
        assert!(err.to_string().contains(key), "{key}: {err}");
    }
}

#[test]
fn a_session_role_that_is_no_role_name_is_refused() {
    let err = table("role = \"2nd\"\n").unwrap_err();
    assert!(err.to_string().contains("2nd"), "{err}");
}
