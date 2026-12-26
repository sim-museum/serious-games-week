// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::play::{lead_sim, learned_infer, signals};
use pyo3::prelude::*;
use std::sync::Arc;

#[pyfunction]
fn rs_signals_set_enabled(on: bool) {
    signals::set_enabled(on);
}

#[pyfunction]
fn rs_signals_set_convention(udca: bool) {
    signals::set_convention(udca);
}

#[pyfunction]
fn rs_lead_sim_set_enabled(on: bool) {
    lead_sim::set_enabled(on);
}

#[pyfunction]
fn rs_learned_set_seat_types(types: Option<Vec<String>>) {
    learned_infer::set_seat_types(types.as_deref());
}

#[pyfunction]
fn rs_learned_set_provider_value(active: bool, value: Option<Vec<String>>) {
    if !active {
        learned_infer::set_seat_provider(None);
    } else {
        learned_infer::set_seat_provider(Some(Arc::new(move || Ok(value.clone()))));
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(rs_signals_set_enabled, m)?)?;
    m.add_function(wrap_pyfunction!(rs_signals_set_convention, m)?)?;
    m.add_function(wrap_pyfunction!(rs_lead_sim_set_enabled, m)?)?;
    m.add_function(wrap_pyfunction!(rs_learned_set_seat_types, m)?)?;
    m.add_function(wrap_pyfunction!(rs_learned_set_provider_value, m)?)?;
    Ok(())
}
