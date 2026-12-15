//! A place the generator reaches, named as the enum of `homma-api` names it, is
//! not what the writer takes: only the one the layout gives is. Refused with
//! E0308; the control is
//! `tests/compile_pass/places/the_layout_and_the_regen_give_the_writer_its_places.rs`.

use homma_api::surface_keys::{PlaceWriter, Reachable};
use homma_org::surface_keys::ReachedPlace;

fn hands_the_enum<W>(writer: &W, set: W::Set)
where
    W: PlaceWriter<Place = ReachedPlace>,
{
    let _ = writer.write(Reachable::UserSettings, set);
}

fn main() {}
