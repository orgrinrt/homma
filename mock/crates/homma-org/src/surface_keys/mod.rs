//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The surface of a seat: the rows of `surface_key` and `surface_value` read
//! into their types, the names a printed line is built from, the printer's
//! line type, a key the guard passed for its route, the set a place is given,
//! the vendor's list, and the three things `changes` alone takes.

mod committed;
mod compare;
mod denial_form;
mod denied_text;
mod given;
mod guard;
mod held_forms;
mod layout;
mod lists;
mod members;
mod names;
pub(crate) mod read;
mod record;
mod registered;
mod registrations;
pub mod route;
mod shown;
mod value;
mod vendor;

pub use committed::{Blessing, HookEvent, ListLine, UserRegistration, surface_of};
pub use compare::{Difference, How, Kinds, Step, compare};
pub(crate) use denial_form::DenialRowForm;
pub use denied_text::{AllowedForm, DenialReason};
pub use given::{ListGiven, ListKey, PermissionGiven, PlaceGiven, RecordedCalls, RecordedList};
pub(crate) use guard::PERMISSIONS;
pub use guard::{GUARDED, GuardEntry, Guarded, refused_by};
pub(crate) use held_forms::{RemovalRowForm, ToolRowForm};
use homma_api::surface_keys::{ByHand, Form, KeyPlace, Miss};
pub use layout::{Laid, Layout, Put, ReachedPlace, layout};
pub use lists::{GuardedList, ListShape};
pub use members::{
    HookCall,
    MemberRegistration,
    hook_call,
    matchers_named_in,
    member_registrations,
    settings_registrations,
};
pub use names::{KeyLevels, RowId, RowPlace};
pub use read::KeyRowForm;
pub use record::{Update, WriteRecord, WrittenBy};
use registered::registration_of;
pub use registered::{
    Registered,
    Registration,
    register,
    user_hooks_otherwise,
    user_registrations,
};
pub use registrations::{
    MANAGED_MARK,
    REGISTERED,
    SharedFile,
    SharedSweep,
    WrapperSet,
    Wrappers,
    carries_the_mark,
    registered_line,
    wrapper_command,
};
pub use route::Writable;
pub use shown::{Mark, Said, Shown, Word};
pub use value::{ListItem, SurfaceValue};
pub use vendor::{VendorList, VendorUnread};

/// A `surface_key` row as the read gives it, past the checks that span its
/// fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRow {
    id:        RowId,
    key:       KeyLevels,
    place:     RowPlace,
    form:      Form,
    value:     Option<SurfaceValue>,
    by_hand:   Vec<ByHand>,
    seen_read: Vec<KeyPlace>,
    miss:      Option<Miss>,
    own:       bool,
}

impl KeyRow {
    /// The row's id.
    pub const fn id(&self) -> &RowId {
        &self.id
    }

    /// The key's levels.
    pub const fn key(&self) -> &KeyLevels {
        &self.key
    }

    /// Where the registry read the row.
    pub const fn place(&self) -> &RowPlace {
        &self.place
    }

    /// What the key is: a setting, a variable or an account's setting.
    pub const fn form(&self) -> Form {
        self.form
    }

    /// The row's own value, none where only classes give the key.
    pub const fn value(&self) -> Option<&SurfaceValue> {
        self.value.as_ref()
    }

    /// The places of the key only a person writes.
    pub fn by_hand(&self) -> &[ByHand] {
        &self.by_hand
    }

    /// The places a probe has seen a session read the key.
    pub fn seen_read(&self) -> &[KeyPlace] {
        &self.seen_read
    }

    /// What a session lacking the key of a place a person writes does.
    pub const fn miss(&self) -> Option<Miss> {
        self.miss
    }

    /// Whether the key is a variable of the content repository's own.
    pub const fn own(&self) -> bool {
        self.own
    }

    /// The places the key lies in: its places in `by_hand` where it names
    /// any, else those the generator reaches for its form, and the account
    /// for an account setting.
    pub fn places(&self) -> Vec<KeyPlace> {
        read::places_of(self.form, &self.by_hand)
    }

    /// Whether the generator writes the key at the places it reaches: a key
    /// with no place a person writes, or the copy of a variable of
    /// `env_dialog` that is no secret. An account setting is reached nowhere.
    pub fn reached(&self) -> bool {
        if self.form.reached().is_empty() || matches!(self.value, Some(SurfaceValue::Secret)) {
            return false;
        }
        self.by_hand.is_empty()
            || (self.form == Form::Variable && self.by_hand.contains(&ByHand::EnvDialog))
    }

    /// Every place the key is written at, each with its writer: true where
    /// the generator writes it, false where a person does. Worked out from
    /// `form` and `by_hand`, never stored.
    pub fn writers(&self) -> Vec<(KeyPlace, bool)> {
        let mut out: Vec<(KeyPlace, bool)> = self
            .places()
            .into_iter()
            .map(|p| (p, matches!(p, KeyPlace::Reachable(_))))
            .collect();
        if self.reached() && !self.by_hand.is_empty() {
            out.extend(
                self.form
                    .reached()
                    .iter()
                    .map(|r| (KeyPlace::Reachable(*r), true)),
            );
        }
        out
    }
}

/// A `surface_value` row: a value a class gives at a key, or a seat's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueRow {
    id:    RowId,
    key:   RowId,
    place: RowPlace,
    value: SurfaceValue,
}

impl ValueRow {
    /// The row's id.
    pub const fn id(&self) -> &RowId {
        &self.id
    }

    /// The id of the `surface_key` row the value is given at.
    pub const fn key(&self) -> &RowId {
        &self.key
    }

    /// Where the registry read the row.
    pub const fn place(&self) -> &RowPlace {
        &self.place
    }

    /// The value.
    pub const fn value(&self) -> &SurfaceValue {
        &self.value
    }
}
