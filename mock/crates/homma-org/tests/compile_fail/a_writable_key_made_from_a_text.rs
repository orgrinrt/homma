//! A writable key is made only by the guard. A `From` of a text, a `Default`
//! and a `Deserialize` would each make one the guard never passed. Each is
//! refused with E0277; the control is
//! `tests/compile_pass/a_row_read_gives_the_names_a_line_is_built_from.rs`.

use homma_org::surface_keys::Writable;
use homma_org::surface_keys::route::Row;

fn main() {
    let _from: Writable<Row> = "permissions".into();
    let _default: Writable<Row> = Default::default();
    let _read = toml::from_str::<Writable<Row>>("key = [\"permissions\"]\n");
}
