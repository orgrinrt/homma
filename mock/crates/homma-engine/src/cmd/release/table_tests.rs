use super::*;

fn table(text: &str) -> toml::Value {
    toml::from_str(text).unwrap()
}

#[test]
fn a_workspace_attaches_only_where_it_declares_it() {
    // fails where an absent table, or one that says nothing, reads as declaring it
    assert!(!declared(None).unwrap().attach);
    assert!(!declared(Some(&table(""))).unwrap().attach);
    assert!(!declared(Some(&table("attach = false"))).unwrap().attach);
    assert!(declared(Some(&table("attach = true"))).unwrap().attach);
}

#[test]
fn the_bound_of_a_body_is_read_with_the_table_and_defaults_where_it_is_absent() {
    // fails where the bound is read beside the table a second way, so a table that says one
    // thing gives the attach of it and the default bound
    let default = homma_api::ReleaseConfig::default().body_max_bytes;
    assert_eq!(declared(None).unwrap().body_max_bytes, default);
    assert_eq!(declared(Some(&table(""))).unwrap().body_max_bytes, default);
    assert_eq!(
        declared(Some(&table("attach = true")))
            .unwrap()
            .body_max_bytes,
        default
    );
    let both = declared(Some(&table("attach = true\nbody_max_bytes = 300"))).unwrap();
    assert_eq!((both.attach, both.body_max_bytes.get()), (true, 300));
}

#[test]
fn a_bound_of_nothing_is_an_error_naming_the_table() {
    // fails where a zero, a negative or a text bound is read as the default
    for bad in ["body_max_bytes = 0", "body_max_bytes = -1", "body_max_bytes = \"big\""] {
        let err = declared(Some(&table(bad))).unwrap_err();
        assert!(format!("{err:#}").contains("[release]"), "{bad}: {err:#}");
    }
}

#[test]
fn a_release_table_that_does_not_read_is_an_error_naming_the_table() {
    // fails where an unknown key or a wrong type is read as no declaration
    let unknown = declared(Some(&table("attch = true"))).unwrap_err();
    assert!(format!("{unknown:#}").contains("[release]"), "{unknown:#}");
    assert!(declared(Some(&table("attach = \"yes\""))).is_err());
}
