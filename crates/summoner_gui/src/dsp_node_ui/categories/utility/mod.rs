// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use std::collections::HashMap;
use super::super::types::*;
use super::super::DspNodeUi;

mod reg_1;
mod reg_2;
mod reg_3;
mod reg_4;
mod ui_1;
mod ui_2;
mod ui_3;
mod ui_4;
mod ui_5;

pub(in crate::dsp_node_ui) fn register_descriptors(
    descriptors: &mut HashMap<String, DspNodeDescriptor>,
) {
    reg_1::register_descriptors(descriptors);
    reg_2::register_descriptors(descriptors);
    reg_3::register_descriptors(descriptors);
    reg_4::register_descriptors(descriptors);
}

pub(in crate::dsp_node_ui) fn create_node_ui(
    target_name: &str,
) -> Option<Box<dyn DspNodeUi>> {
    if let Some(node) = ui_1::create_node_ui(target_name) {
        return Some(node);
    }
    if let Some(node) = ui_2::create_node_ui(target_name) {
        return Some(node);
    }
    if let Some(node) = ui_3::create_node_ui(target_name) {
        return Some(node);
    }
    if let Some(node) = ui_4::create_node_ui(target_name) {
        return Some(node);
    }
    if let Some(node) = ui_5::create_node_ui(target_name) {
        return Some(node);
    }
    None
}
