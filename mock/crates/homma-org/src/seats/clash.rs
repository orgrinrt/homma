//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Why a seat's classes do not compose, and the line the check prints for it
//! through the printer: a clash a seat leaves open or a role's classes make, an
//! answer to nothing, two answers at one key, and an answer whose value none of
//! the clashing classes gives. A line names the seat, the role, each class and
//! the key by the id of the row each answers, and prints no value as written: a
//! text is printed as `text`, a number and a flag as themselves.

use super::check::Refusal;
use super::compose::KeyedRefusal;
use super::families::MainThread;
use super::named::{self, Named};
use super::rows::Rows;
use crate::surface_keys::{Mark, Said, Shown, SurfaceValue, Word};

/// Why a seat's classes do not compose: a refusal of the agent facet or of a
/// surface value.
pub(super) enum Clash {
    Agent(KeyedRefusal<MainThread, String>),
    Value(KeyedRefusal<String, SurfaceValue>),
}

/// `line` with the agent facet of the main thread.
fn facet(line: Shown) -> Shown {
    line.said(Said::THE)
        .said(Said::AGENT_FACET)
        .said(Said::OF_THE_MAIN_THREAD)
}

/// The line the seat `seat` is refused with for `clash`.
pub(super) fn seat_line(rows: &Rows, seat: &str, clash: Clash) -> Refusal {
    let line = named::the(Shown::line(), rows, Named::Seat, seat);
    Refusal::shown(&match clash {
        Clash::Agent(KeyedRefusal::Clash {
            gifts,
            ..
        }) => {
            gifts_text(
                facet(line.said(Said::CLASHES_AT)).close(Mark::COLON),
                rows,
                &gifts,
            )
            .close(Mark::SEMICOLON)
            .said(Said::ITS_ROW_ANSWERS_IT)
            .said(Said::IN_AGENT)
        },
        Clash::Agent(KeyedRefusal::AnswerToNothing {
            ..
        }) => {
            facet(line.said(Said::ANSWERS))
                .said(Said::IN_AGENT)
                .said(Said::WHERE_ITS_CLASSES_DO_NOT_CLASH)
        },
        Clash::Agent(KeyedRefusal::TwoAnswers {
            ..
        }) => {
            facet(line.said(Said::GIVES_TWO_ANSWERS_AT))
                .close(Mark::COMMA)
                .said(Said::AND_TAKING_EITHER_DECIDES_IN_SILENCE)
        },
        Clash::Agent(KeyedRefusal::AnswerNoClassGives {
            ..
        }) => {
            facet(line.said(Said::ANSWERS))
                .said(Said::IN_AGENT)
                .said(Said::WITH_A_VALUE_NONE_OF_ITS_CLASHING_CLASSES_GIVES)
        },
        Clash::Value(KeyedRefusal::Clash {
            key,
            gifts,
        }) => {
            let at = named::the(line.said(Said::CLASHES_AT), rows, Named::Key, &key);
            gifts_values(at.close(Mark::COLON), rows, &gifts)
                .close(Mark::SEMICOLON)
                .said(Said::ITS_ROW_ANSWERS_IT)
                .said(Said::IN_ANSWERS)
        },
        Clash::Value(KeyedRefusal::AnswerToNothing {
            key,
        }) => {
            named::the(line.said(Said::ANSWERS), rows, Named::Key, &key)
                .said(Said::IN_ANSWERS)
                .said(Said::WHERE_ITS_CLASSES_DO_NOT_CLASH)
        },
        Clash::Value(KeyedRefusal::TwoAnswers {
            key,
        }) => {
            named::the(
                line.said(Said::GIVES_TWO_ANSWERS_AT),
                rows,
                Named::Key,
                &key,
            )
            .said(Said::IN_ANSWERS)
            .close(Mark::COMMA)
            .said(Said::AND_TAKING_EITHER_DECIDES_IN_SILENCE)
        },
        Clash::Value(KeyedRefusal::AnswerNoClassGives {
            key,
        }) => {
            named::the(line.said(Said::ANSWERS), rows, Named::Key, &key)
                .said(Said::IN_ANSWERS)
                .said(Said::WITH_A_VALUE_NONE_OF_ITS_CLASHING_CLASSES_GIVES)
        },
    })
}

/// `line` with where a role's classes clash; nothing for a refusal of an
/// answer, which a role, having none, never meets.
pub(super) fn role_at(line: Shown, rows: &Rows, clash: Clash) -> Result<Shown, Shown> {
    match clash {
        Clash::Agent(KeyedRefusal::Clash {
            gifts,
            ..
        }) => Ok(gifts_text(facet(line).close(Mark::COLON), rows, &gifts)),
        Clash::Value(KeyedRefusal::Clash {
            key,
            gifts,
        }) => {
            let at = named::the(line, rows, Named::Key, &key).close(Mark::COLON);
            Ok(gifts_values(at, rows, &gifts))
        },
        Clash::Agent(_) | Clash::Value(_) => Err(line),
    }
}

/// `line` with what each class of a clash gives, a text printed as `text`.
fn gifts_text(line: Shown, rows: &Rows, gifts: &[(String, String)]) -> Shown {
    let mut line = line;
    for (i, (c, _)) in gifts.iter().enumerate() {
        if i > 0 {
            line = line.close(Mark::COMMA);
        }
        line = named::id(line, rows, Named::Class, c)
            .said(Said::GIVES)
            .word(Word::Text);
    }
    line
}

/// `line` with what each class of a clash of a surface value gives: a number
/// or a flag printed, any other value by the word of its field.
fn gifts_values(line: Shown, rows: &Rows, gifts: &[(String, SurfaceValue)]) -> Shown {
    let mut line = line;
    for (i, (c, v)) in gifts.iter().enumerate() {
        if i > 0 {
            line = line.close(Mark::COMMA);
        }
        line = named::id(line, rows, Named::Class, c)
            .said(Said::GIVES)
            .said(Said::field(v));
        line = match v {
            SurfaceValue::Number(n) => line.number(*n),
            SurfaceValue::Flag(b) => line.flag(*b),
            _ => line,
        };
    }
    line
}
