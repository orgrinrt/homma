//! The place writer is never handed a place only a person writes. The places
//! are two types, the ones the generator reaches and the ones a person writes,
//! and the writer takes only a place of its own type, which names the first:
//! handing it `ByHand::EnvDialog` is
//! refused with E0308. The control is
//! `tests/compile_pass/a_reachable_place_handed_to_the_writer.rs`.

use homma_api::{ByHand, PlaceWriter};

fn hands_a_persons_place<W: PlaceWriter>(writer: &W, set: W::Set) {
    let _ = writer.write(ByHand::EnvDialog, set);
}

fn main() {}
