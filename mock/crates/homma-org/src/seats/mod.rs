//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Seats and classes: homma's kinds `seat`, `seat_class` and `role`, with the
//! surface's `surface_key` and `surface_value`, read
//! through the registry from the content repository's `registry/`, checked,
//! and composed by the law of what classes give.
//!
//! A seat is what a session runs on: its classes, the identity it works under
//! where it has one, its answers. A class is what is given, and a sub-agent
//! type. A role is what a session is started with, and names a seat or classes.

mod calls;
mod check;
mod clash;
mod commands;
mod compose;
mod composed;
mod content;
mod denying;
mod families;
mod fields;
mod form;
mod head;
pub(crate) mod load;
mod matching;
pub mod named;
mod offered;
mod protected;
mod recorded;
mod refused;
mod removals;
mod rows;
mod steps;

pub use calls::{FOUND_VERB, REMOVAL_VERB, tool_lines};
pub use check::{Refusal, check, unauthored};
pub use commands::{Command, Commands, Unread};
pub use compose::{
    Given,
    Items,
    KeyedComposed,
    KeyedGifts,
    KeyedRefusal,
    KeyedRefusals,
    UnionGifts,
    compose_keyed,
    compose_union,
};
pub use composed::{ComposedList, ComposedRepository, ComposedSeat, SeatOf};
pub use content::{Content, KINDS, KINDS_LABEL, REGISTRY_DIR, kinds};
pub use families::{
    AgentFacet,
    Calls,
    Dispatches,
    GuardedLists,
    MainThread,
    PromptFields,
    Pushes,
    Reads,
    Removals,
    Steps,
    SurfaceValues,
};
pub use fields::homma_kinds;
pub use form::StepForm;
pub use head::{head_check, head_status_args, overlay_check};
pub use homma_api::composition;
pub use load::load;
pub use matching::{Call, line_matches};
pub use offered::Offered;
pub use protected::{FileId, Guard, Guarded, Holds, Protection, Reached, protection};
pub use recorded::{RecordUnread, RecordedRows};
pub use refused::fault_in;
pub use removals::read_written;
pub use rows::{
    ClassList,
    ClassRow,
    DenialRow,
    Reach,
    RemovalRow,
    RepositoryRow,
    RoleRow,
    RoleTarget,
    Rows,
    SeatRow,
    StepMiss,
    StepRow,
    ToolRow,
};
pub use steps::{Access, PlannedStep};
