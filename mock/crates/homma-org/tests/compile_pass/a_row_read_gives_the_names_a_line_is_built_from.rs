//! The control of the cases under `tests/compile_fail/` on a key's levels, a
//! row's place, a row's id, a printed line and a writable key: the read of a
//! row gives the levels, the place and the id, a line is built from them, and
//! a writable key gives its levels back.

use homma_org::surface_keys::route::Row;
use homma_org::surface_keys::{KeyLevels, KeyRow, RowId, RowPlace, Shown, Word, Writable};

fn names(row: &KeyRow) -> (&KeyLevels, &RowPlace, &RowId) {
    (row.key(), row.place(), row.id())
}

fn line(row: &KeyRow) -> Shown {
    Shown::line()
        .levels(row.key())
        .place(row.place())
        .id(row.id())
        .count(3)
        .number(-1)
        .flag(true)
        .word(Word::Differs)
}

fn levels(key: &Writable<Row>) -> &KeyLevels {
    key.levels()
}

fn main() {
    let _ = (names, line, levels);
}
