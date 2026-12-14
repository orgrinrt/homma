//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The fixed sentences of the lines of `homma seat`. A seat, a role, a class
//! or a surface key reaches such a line only as the id of the row its name
//! answers, between these.

use homma_api::composition::Family;

use super::Said;
use crate::seats::AgentFacet;

impl Said {
    /// The name of the agent facet's family.
    pub const AGENT_FACET: Self = Self(<AgentFacet as Family>::NAME);
    /// Ahead of the count of a guarded key's allowed items.
    pub const ALLOWED: Self = Self("allowed");
    /// After the ids of classes that name one template.
    pub const ALL_NAME_ONE_TEMPLATE: Self =
        Self("all name one template, and each would own its one file");
    /// Between two parts of a line.
    pub const AND: Self = Self("and");
    /// After the role `--role` names, where it is taken over both.
    pub const AND_IT_IS_TAKEN_OVER_BOTH: Self = Self("and it is taken over both");
    /// After a second answer at one key.
    pub const AND_TAKING_EITHER_DECIDES_IN_SILENCE: Self =
        Self("and taking either would decide which in silence");
    /// Ahead of the roles there are, after the seats there are.
    pub const AND_THE_ROLES: Self = Self("and the roles");
    /// After the role `[session] role_var`'s variable names.
    pub const AND_THE_ROLE_KEY_NAMES: Self = Self("and `[session] role` names");
    /// Ahead of what a seat answers.
    pub const ANSWERS: Self = Self("answers");
    /// A class no row answers, in its place.
    pub const A_CLASS_NO_ROW_ANSWERS: Self = Self("a class no row answers");
    /// After the id of a dispatched class that carries no agent facet.
    pub const A_CLASS_WITH_NO_AGENT_FACET_IS_NOT_DISPATCHED: Self =
        Self("a class with no agent facet, and only a class with one can be dispatched");
    /// A removal no row answers, in its place.
    pub const A_REMOVAL_NO_ROW_ANSWERS: Self = Self("a removal no row answers");
    /// After a role's clash: a role answers nothing.
    pub const A_ROLE_HAS_NO_ANSWERS: Self =
        Self("a role has no answers, so a mix that needs one is a seat");
    /// A role no row answers, in its place.
    pub const A_ROLE_NO_ROW_ANSWERS: Self = Self("a role no row answers");
    /// A seat no row answers, in its place.
    pub const A_SEAT_NO_ROW_ANSWERS: Self = Self("a seat no row answers");
    /// A start step no row answers, in its place.
    pub const A_START_STEP_NO_ROW_ANSWERS: Self = Self("a start step no row answers");
    /// A surface key no row answers, in its place.
    pub const A_SURFACE_KEY_NO_ROW_ANSWERS: Self = Self("a surface key no row answers");
    /// Ahead of the role a bind took.
    pub const BOUND: Self = Self("bound");
    /// Ahead of where a seat's classes clash.
    pub const CLASHES_AT: Self = Self("clashes at");
    /// After a role whose classes compose no seat.
    pub const COMPOSES_NO_SEAT: Self = Self("composes no seat");
    /// Ahead of the count of a guarded key's denied items.
    pub const DENIED: Self = Self("denied");
    /// Between a class's id and the id of a class it dispatches.
    pub const DISPATCHES: Self = Self("dispatches");
    /// Ahead of the classes a seat is formed of.
    pub const FORMED_OF: Self = Self("formed of");
    /// Ahead of where a role's classes clash.
    pub const FORMS_A_SEAT_THAT_CLASHES_AT: Self = Self("forms a seat that clashes at");
    /// Ahead of the classes that gave a key's value.
    pub const GIVEN_BY: Self = Self("given by");
    /// Between a class and what it gives.
    pub const GIVES: Self = Self("gives");
    /// Ahead of the key a seat answers twice.
    pub const GIVES_TWO_ANSWERS_AT: Self = Self("gives two answers at");
    /// The field a seat answers the agent facet in.
    pub const IN_AGENT: Self = Self("in `agent`");
    /// After the class a seat's `agent` names that it does not hold.
    pub const IN_AGENT_A_CLASS_IT_DOES_NOT_HOLD: Self =
        Self("in `agent`, a class it does not hold");
    /// After the class a seat's `agent` names that carries no facet.
    pub const IN_AGENT_A_CLASS_WITH_NO_AGENT_FACET: Self =
        Self("in `agent`, a class with no agent facet");
    /// The field a seat answers a surface value in.
    pub const IN_ANSWERS: Self = Self("in `answers`");
    /// After a clash a seat's row answers.
    pub const ITS_ROW_ANSWERS_IT: Self = Self("its row answers it");
    /// Ahead of the classes a seat may dispatch.
    pub const IT_MAY_DISPATCH: Self = Self("it may dispatch");
    /// Between the class asked of and the seat it runs under.
    pub const MAY_BE_DISPATCHED_AND_RUNS_UNDER: Self = Self("may be dispatched, and runs under");
    /// Between a seat and a class it may not dispatch.
    pub const MAY_NOT_DISPATCH: Self = Self("may not dispatch");
    /// Ahead of what a seat names in a field.
    pub const NAMES: Self = Self("names");
    /// After the id of a class whose agent facet names a template the agent corpus does not hold.
    pub const NAMES_A_TEMPLATE_THAT_IS_NOT_AUTHORED: Self =
        Self("names a template that is not authored in the agent corpus");
    /// A list with no item.
    pub const NONE: Self = Self("none");
    /// A seat that may dispatch no class.
    pub const NOTHING: Self = Self("nothing");
    /// A start that finds no role binds no seat.
    pub const NO_ROLE_IS_SET: Self = Self(
        "no role is set, so no seat is bound: set one with `homma local set session.role <role>`, \
         with the variable `[session] role_var` names, or with `--role`, and a start binds it",
    );
    /// Where a seat given nothing is asked what it is given.
    pub const NO_SEAT_IS_BOUND_SO_NOTHING_IS_GIVEN: Self =
        Self("no seat is bound, so nothing is given");
    /// Where a seat offered nothing is asked what it is offered.
    pub const NO_SEAT_IS_BOUND_SO_NOTHING_IS_OFFERED: Self =
        Self("no seat is bound, so nothing is offered: a start binds one with `homma seat bind`");
    /// `may-dispatch` for a session no start bound.
    pub const NO_SEAT_IS_BOUND_SO_NO_CLASS_MAY_BE_DISPATCHED: Self = Self(
        "no seat is bound, so no class may be dispatched: a start binds one with `homma seat bind`",
    );
    /// Where a seat's identity is asked of a session no start bound.
    pub const NO_SEAT_IS_BOUND_SO_NO_IDENTITY_IS_POSTED: Self = Self(
        "no seat is bound, so no identity is posted: a start binds one with `homma seat bind`",
    );
    /// Ahead of the seats there are, where a name `check` is given answers no
    /// seat row and no role row.
    pub const NO_SEAT_OR_ROLE_ROW_ANSWERS_A_NAME_GIVEN: Self =
        Self("no seat row and no role row answers a name given; the seats there are");
    /// Beside an address a session posts under where the start record holds no session's id.
    pub const NO_SESSION_S_ID_IS_RECORDED_SO_THE_ADDRESS_HAS_NO_MARK: Self =
        Self("no session's id is recorded, so the address carries no mark");
    /// After the agent facet's name.
    pub const OF_THE_MAIN_THREAD: Self = Self("of the main thread");
    /// After the count of a set's items the seat lacks, the file having them.
    pub const ONLY_THE_FILE_HOLDS: Self = Self("only the file holds");
    /// After the count of a set's items the file lacks, the seat having them.
    pub const ONLY_THE_SEAT_HOLDS: Self = Self("only the seat holds");
    /// After the levels of a key and the count of the paths below it that differ and which no read
    /// of keys names.
    pub const PATHS_BELOW: Self = Self("paths below");
    /// After the count of the paths that differ and which no read of keys names, nor any key
    /// above them.
    pub const PATHS_THAT_NO_READ_OF_KEYS_NAMES: Self = Self("paths that no read of keys names");
    /// Ahead of the count of the registrations on an event.
    pub const REGISTRATIONS_ON: Self = Self("registrations on");
    /// Where a key's value is its key row's own.
    pub const ROW: Self = Self("row");
    /// After a seat's or a role's id that is one of the words the binding
    /// record writes where an id stands.
    pub const TAKES_A_WORD_WRITTEN_WHERE_AN_ID_STANDS: Self = Self(
        "takes a word the binding record writes where an id stands, and no seat or role row may \
         be `formed` or `any`",
    );
    /// After a count of names no row answers.
    pub const THAT_NO_ROW_ANSWERS: Self = Self("that no row answers");
    /// Ahead of the agent facet's name.
    pub const THE: Self = Self("the");
    /// Ahead of a class's id.
    pub const THE_CLASS: Self = Self("the class");
    /// Ahead of the ids of several classes.
    pub const THE_CLASSES: Self = Self("the classes");
    /// After a seat whose identity's entry holds no address.
    pub const THE_ENTRY_OF_ITS_IDENTITY_HOLDS_NO_ADDRESS: Self =
        Self("works under an identity whose entry holds no address, so none is posted");
    /// Ahead of a removal row's id.
    pub const THE_REMOVAL: Self = Self("the removal");
    /// Ahead of a role's id.
    pub const THE_ROLE: Self = Self("the role");
    /// Ahead of the roles there are, where the role a start takes answers no
    /// role row.
    pub const THE_ROLE_GIVEN_ANSWERS_NO_ROW: Self =
        Self("the role given answers no row; the roles there are");
    /// Ahead of the role `--role` names, where it differs from the variable's.
    pub const THE_ROLE_OPTION_NAMES: Self = Self("`--role` names");
    /// The variable `[session] role_var` names is not valid unicode.
    pub const THE_ROLE_VARIABLE_IS_NOT_VALID_UNICODE: Self = Self(
        "the variable `[session] role_var` names is set and is not valid unicode, so it names \
         no role; unset it or give it a role",
    );
    /// The variable `[session] role_var` names is set and empty.
    pub const THE_ROLE_VARIABLE_IS_SET_AND_EMPTY: Self = Self(
        "the variable `[session] role_var` names is set and empty; unset it or give it a role",
    );
    /// Ahead of the role `[session] role_var`'s variable names, where it
    /// differs from the key's.
    pub const THE_ROLE_VARIABLE_NAMES: Self = Self("the variable `[session] role_var` names");
    /// Ahead of a seat's id.
    pub const THE_SEAT: Self = Self("the seat");
    /// Ahead of a start step row's id.
    pub const THE_START_STEP: Self = Self("the start step");
    /// Ahead of a surface key row's id.
    pub const THE_SURFACE_KEY: Self = Self("the surface key");
    /// The variable's role is taken over the key's.
    pub const THE_VARIABLE_S_IS_TAKEN: Self = Self("the variable's is taken");
    /// Ahead of the classes a bound seat is formed of.
    pub const TO_A_SEAT_FORMED_OF: Self = Self("to a seat formed of");
    /// After an answer where no classes clash.
    pub const WHERE_ITS_CLASSES_DO_NOT_CLASH: Self =
        Self("where its classes do not clash, an answer to nothing");
    /// After an answer whose value no clashing class gives.
    pub const WITH_A_VALUE_NONE_OF_ITS_CLASHING_CLASSES_GIVES: Self = Self(
        "with a value none of its clashing classes gives, and an answer only chooses among them",
    );
    /// After a seat's id whose identity no entry of the catalogue answers.
    pub const WORKS_UNDER_AN_IDENTITY_NO_ENTRY_ANSWERS: Self =
        Self("works under an identity no entry of the catalogue answers");
    /// After a seat, or the classes a role forms one of, that names no identity.
    pub const WORKS_UNDER_NO_IDENTITY_SO_NONE_IS_POSTED: Self =
        Self("works under no identity, so none is posted");
    /// After a seat's id whose identity is the king's.
    pub const WORKS_UNDER_THE_KING_S_IDENTITY: Self =
        Self("works under the king's identity, and a seat's identity is an agent's");
}
