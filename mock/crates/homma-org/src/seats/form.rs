//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The form of a composed step: the one text a step is held as where something rests on it being
//! the same step. Its fields are the ones the composed step holds, in the order homma's layer of
//! kinds declares them for a `start_step`, the id first, written as TOML by the writer that writes
//! the binding record; a field the step does not hold is left out. So two engines of one revision
//! write the same bytes for one step, and a change in any layer the step is composed from, which
//! changes a field, changes the text.

use serde::Serialize;

use super::rows::StepMiss;
use super::steps::PlannedStep;

/// A composed step in the order of its form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepForm {
    /// The step row's id.
    pub id:           String,
    /// The program and its arguments.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub run:          Vec<String>,
    /// The steps that must have passed before it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub after:        Vec<String>,
    /// The sources it runs at.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub when:         Vec<String>,
    /// The repositories it needs cloned before it runs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<String>,
    /// It waits for the first accepted prompt.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub prompt:       bool,
    /// The repository whose clone it runs from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub within:       Option<String>,
    /// The seconds each of its programs may run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit:        Option<u64>,
    /// What a failure of it does, left out where it stops.
    #[serde(skip_serializing_if = "is_stop")]
    pub miss:         StepMiss,
    /// The paths its check reads.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inputs:       Vec<String>,
    /// The program that shows whether what it puts in place is there and current.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub check:        Vec<String>,
}

/// Whether `miss` is the word a step holds where it writes none.
fn is_stop(miss: &StepMiss) -> bool {
    *miss == StepMiss::Stop
}

impl StepForm {
    /// The form as the text it is held as.
    ///
    /// # Errors
    /// The step cannot be written as TOML, which no step of the fields above is.
    pub fn text(&self) -> Result<String, String> {
        toml::to_string(self).map_err(|e| e.to_string())
    }
}

impl From<&PlannedStep> for StepForm {
    fn from(step: &PlannedStep) -> Self {
        Self {
            id:           step.id.clone(),
            run:          step.run.clone(),
            after:        step.after.clone(),
            when:         step.when.clone(),
            repositories: step.repositories.clone(),
            prompt:       step.prompt,
            within:       step.within.clone(),
            limit:        step.limit,
            miss:         step.miss,
            inputs:       step.inputs.clone(),
            check:        step.check.clone(),
        }
    }
}
