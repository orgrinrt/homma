//! A key's levels are made only by the read of a row. A `From` of a text, a
//! `Default` and a `Deserialize` would each make them out of any text and put
//! it on a printed line. Each is refused with E0277; the control is
//! `tests/compile_pass/a_row_read_gives_the_names_a_line_is_built_from.rs`.

use homma_org::surface_keys::KeyLevels;

fn main() {
    let _from: KeyLevels = "attribution".into();
    let _default: KeyLevels = Default::default();
    let _read = toml::from_str::<KeyLevels>("key = [\"attribution\"]\n");
}
