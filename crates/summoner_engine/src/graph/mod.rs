// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

mod catalog_aliases_a;
mod catalog_aliases_b;
mod factory;
mod factory_extended;
mod factory_extended_b;
mod factory_extended_c;
mod factory_extended_d;
mod pdc;
mod runner;
mod sampler_loader;
mod schedule;
mod schedule_params;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_b;
#[cfg(test)]
mod tests_c;
#[cfg(test)]
mod tests_d;
pub mod worker_pool;

pub use factory::{
    graph_from_project, NodeConstructor, NodeFactory, NodeRegistration, NODE_REGISTRY,
};
pub use pdc::{
    compute_topological_pdc, ChannelMeter, MasterMeterTelemetry, PdcDelayBuffer, SoakTestReport,
    WorkStealingGraphScheduler, MAX_PDC_DELAY_SAMPLES,
};
pub use runner::{GraphRunner, TrackFilters};
pub use schedule::{CompiledAudioClip, CompiledSidechainRoute, TrackMeta};
pub use worker_pool::RtWorkerPool;
