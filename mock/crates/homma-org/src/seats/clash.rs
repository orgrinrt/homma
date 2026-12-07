//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Why a seat's classes do not compose, and the line the check prints for it:
//! a clash a seat leaves open or a role's classes make, an answer to nothing,
//! two answers at one key, and an answer whose value none of the clashing
//! classes gives. A line names the seat and the key and prints no value as
//! written: a text is printed as `text`, a number and a flag as themselves.

use homma_api::composition::Family;

use super::check::Refusal;
use super::compose::KeyedRefusal;
use super::families::{AgentFacet, MainThread};
use crate::surface_keys::SurfaceValue;

/// Why a seat's classes do not compose: a refusal of the agent facet or of a
/// surface value.
pub(super) enum Clash {
    Agent(KeyedRefusal<MainThread, String>),
    Value(KeyedRefusal<String, SurfaceValue>),
}

/// The line the seat `seat` is refused with for `clash`.
pub(super) fn seat_line(seat: &str, clash: Clash) -> Refusal {
    let facet = AgentFacet::NAME;
    Refusal::new(match clash {
        Clash::Agent(KeyedRefusal::Clash {
            gifts,
            ..
        }) => {
            format!(
                "the seat `{seat}` clashes at the {facet} of the main thread: {}; its row answers \
                 it in `agent`",
                shown(&gifts)
            )
        },
        Clash::Agent(KeyedRefusal::AnswerToNothing {
            ..
        }) => {
            format!(
                "the seat `{seat}` answers the {facet} of the main thread in `agent` where its \
                 classes do not clash, an answer to nothing"
            )
        },
        Clash::Agent(KeyedRefusal::TwoAnswers {
            ..
        }) => {
            format!(
                "the seat `{seat}` gives two answers at the {facet} of the main thread, and taking \
                 either would decide which in silence"
            )
        },
        Clash::Agent(KeyedRefusal::AnswerNoClassGives {
            ..
        }) => {
            format!(
                "the seat `{seat}` answers the {facet} of the main thread in `agent` with a value \
                 none of its clashing classes gives, and an answer only chooses among them"
            )
        },
        Clash::Value(KeyedRefusal::Clash {
            key,
            gifts,
        }) => {
            format!(
                "the seat `{seat}` clashes at the surface key `{key}`: {}; its row answers it in \
                 `answers`",
                shown_values(&gifts)
            )
        },
        Clash::Value(KeyedRefusal::AnswerToNothing {
            key,
        }) => {
            format!(
                "the seat `{seat}` answers the surface key `{key}` in `answers` where its classes \
                 do not clash, an answer to nothing"
            )
        },
        Clash::Value(KeyedRefusal::TwoAnswers {
            key,
        }) => {
            format!(
                "the seat `{seat}` gives two answers at the surface key `{key}` in `answers`, and \
                 taking either would decide which in silence"
            )
        },
        Clash::Value(KeyedRefusal::AnswerNoClassGives {
            key,
        }) => {
            format!(
                "the seat `{seat}` answers the surface key `{key}` in `answers` with a value none \
                 of its clashing classes gives, and an answer only chooses among them"
            )
        },
    })
}

/// Where a role's classes clash, for its line; nothing for a refusal of an
/// answer, which a role, having none, never meets.
pub(super) fn role_at(clash: Clash) -> Option<String> {
    match clash {
        Clash::Agent(KeyedRefusal::Clash {
            gifts,
            ..
        }) => {
            Some(format!(
                "the {} of the main thread: {}",
                AgentFacet::NAME,
                shown(&gifts)
            ))
        },
        Clash::Value(KeyedRefusal::Clash {
            key,
            gifts,
        }) => Some(format!("the surface key `{key}`: {}", shown_values(&gifts))),
        Clash::Agent(_) | Clash::Value(_) => None,
    }
}

/// What each class of a clash gives, a text printed as `text`.
fn shown(gifts: &[(String, String)]) -> String {
    gifts
        .iter()
        .map(|(c, _)| format!("`{c}` gives text"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// What each class of a clash of a surface value gives: a number or a flag
/// printed, any other value by the word of its field.
fn shown_values(gifts: &[(String, SurfaceValue)]) -> String {
    gifts
        .iter()
        .map(|(c, v)| {
            match v {
                SurfaceValue::Number(n) => format!("`{c}` gives number {n}"),
                SurfaceValue::Flag(b) => format!("`{c}` gives flag {b}"),
                other => format!("`{c}` gives {}", other.field()),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}
