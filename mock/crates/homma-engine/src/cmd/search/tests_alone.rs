//! A question that is a run of its own, as most tests ask one: no index was brought current before it.

use std::time::SystemTime;

use homma_api::SummaryConfig;

use super::current::Brought;
use super::discover::Place;
use super::{Asked, Beside, SearchOut};
use crate::cmd::summary::OneShot;

/// A run that has asked nothing yet, for a test that is not about the wait.
///
/// A `git` that another test starts holds the lock of an index this process has open, from its fork to
/// its exec. So an index just let go may read as held for a moment, and this waits longer than that.
pub fn a_run() -> Brought {
    Brought::waiting(60)
}

/// [`super::ask`], as the first question of its run.
pub fn ask(places: &[Place], asked: &Asked, limit: usize, now: SystemTime) -> SearchOut {
    super::ask(places, asked, limit, now, &mut a_run())
}

/// [`super::answer`], as the first question of its run and with nothing beside it.
pub fn answer<M: OneShot>(
    places: &[Place],
    asked: &Asked,
    limit: usize,
    summarise: Option<(&SummaryConfig, &M)>,
    now: SystemTime,
) -> SearchOut {
    super::answer(
        places,
        asked,
        limit,
        &Beside::default(),
        summarise,
        now,
        &mut a_run(),
    )
}
