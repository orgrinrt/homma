//! The presets: the shipped table, and a declared row in its place.

use super::*;

fn search(text: &str) -> SearchConfig {
    let value: toml::Value = toml::from_str(text).unwrap();
    value.try_into().unwrap()
}

#[test]
fn the_shipped_table_reads_and_holds_fresh() {
    let shipped = SearchConfig::shipped();
    let fresh = shipped.get("fresh").expect("fresh is shipped");
    assert_eq!(
        fresh.fields().get("since"),
        Some(&toml::Value::String("2d".to_string()))
    );
    assert_eq!(
        fresh.fields().get("newest"),
        Some(&toml::Value::Boolean(true))
    );
    // THE CONTROL: it reaches no index of its own, so every index is asked.
    assert!(!fresh.fields().contains_key("in"), "{fresh:?}");
    assert_eq!(fresh.fields().len(), 2);
}

#[test]
fn a_declared_preset_is_read_and_a_shipped_name_is_replaced_whole() {
    let read = search(
        r#"
        [presets.notes]
        in = ["docs"]
        under = ["docs/"]
        [presets.fresh]
        since = "6d"
        "#,
    );
    let notes = read.preset("notes").unwrap();
    assert_eq!(
        notes.fields().get("under"),
        Some(&toml::Value::Array(vec![toml::Value::String(
            "docs/".to_string()
        )]))
    );
    let fresh = read.preset("fresh").unwrap();
    assert_eq!(
        fresh.fields().get("since"),
        Some(&toml::Value::String("6d".to_string()))
    );
    // Replaced whole: the shipped `newest` is not merged into the declared row.
    assert!(!fresh.fields().contains_key("newest"), "{fresh:?}");
    // THE CONTROL: with none declared, the shipped row is taken, and an unknown name is none.
    let bare = SearchConfig::default();
    assert!(
        bare.preset("fresh")
            .unwrap()
            .fields()
            .contains_key("newest")
    );
    assert!(bare.preset("nope").is_none());
    assert_eq!(read.preset_names(), vec!["fresh", "notes"]);
    assert_eq!(bare.preset_names(), vec!["fresh"]);
}

#[test]
fn a_listing_limit_is_a_thousand_unless_set() {
    assert_eq!(SearchConfig::default().listing_limit.get(), 1000);
    assert_eq!(search("listing_limit = 5").listing_limit.get(), 5);
    // THE CONTROL: a limit of no hits is refused.
    let value: toml::Value = toml::from_str("listing_limit = 0").unwrap();
    assert!(value.try_into::<SearchConfig>().is_err());
}

// Mutation that fails it: another default, the key passed over, or a bound of nothing taken, which no
// citation names a place under.
#[test]
fn a_citation_reads_eight_mebibytes_of_a_file_unless_set() {
    assert_eq!(
        SearchConfig::default().cite_max_bytes.get(),
        8 * 1024 * 1024
    );
    assert_eq!(search("cite_max_bytes = 5").cite_max_bytes.get(), 5);
    let value: toml::Value = toml::from_str("cite_max_bytes = 0").unwrap();
    assert!(value.try_into::<SearchConfig>().is_err());
}
