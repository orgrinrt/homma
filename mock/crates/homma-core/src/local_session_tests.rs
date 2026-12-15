//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma local set` over the keys of `[session]`.

use super::*;

#[test]
fn set_writes_the_session_role_under_the_session_table() {
    let text = "# top comment\n[instance]\nwork = \"k\" # trailing\n";
    let out = set(text, "session.role", "helper").unwrap();
    assert!(out.contains("[session]"), "{out}");
    assert_eq!(
        Local::parse(&out)
            .unwrap()
            .session
            .as_ref()
            .and_then(|s| s.get("role"))
            .and_then(toml::Value::as_str),
        Some("helper"),
        "{out}"
    );
    for kept in ["# top comment", "# trailing"] {
        assert!(out.contains(kept), "{kept} lost:\n{out}");
    }
    // The control: the key is the one the layers' read takes as the role.
    let again = set(&out, "session.role", "coordinator").unwrap();
    assert!(
        again.contains("coordinator") && !again.contains("helper"),
        "{again}"
    );
}

#[test]
fn set_refuses_every_other_key_of_the_session_table_naming_it() {
    for key in ["session.cloud_var", "session.role_var", "session.rol"] {
        let e = set(&skeleton("k"), key, "v").unwrap_err();
        assert!(matches!(e, LocalError::Key(_)), "{key}: {e:?}");
        assert!(e.to_string().contains(key), "{key}: {e}");
    }
}

#[test]
fn set_refuses_a_session_role_that_is_no_role_name_and_gives_no_text() {
    for value in ["", "2nd", "a/b"] {
        let e = set(&skeleton("k"), "session.role", value).unwrap_err();
        assert!(matches!(e, LocalError::Role(_)), "{value}: {e:?}");
    }
}
