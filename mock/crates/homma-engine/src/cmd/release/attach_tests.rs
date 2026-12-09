use super::*;

fn table(text: &str) -> toml::Value {
    toml::from_str(text).unwrap()
}

#[test]
fn a_workspace_attaches_only_where_it_declares_it() {
    // fails where an absent table, or one that says nothing, reads as declaring it
    assert!(!declared(None).unwrap());
    assert!(!declared(Some(&table(""))).unwrap());
    assert!(!declared(Some(&table("attach = false"))).unwrap());
    assert!(declared(Some(&table("attach = true"))).unwrap());
}

#[test]
fn a_release_table_that_does_not_read_is_an_error_naming_the_table() {
    // fails where an unknown key or a wrong type is read as no declaration
    let unknown = declared(Some(&table("attch = true"))).unwrap_err();
    assert!(format!("{unknown:#}").contains("[release]"), "{unknown:#}");
    assert!(declared(Some(&table("attach = \"yes\""))).is_err());
}

#[test]
fn the_flag_narrows_a_declaration_and_never_widens_it() {
    // fails where the flag attaches without a declaration, or does not narrow one
    assert!(attaches(true, false));
    assert!(!attaches(true, true));
    assert!(!attaches(false, false));
    assert!(!attaches(false, true));
}
