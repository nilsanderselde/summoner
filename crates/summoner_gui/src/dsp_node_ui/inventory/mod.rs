// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::types::DspNodeCategory;

mod part_1;
mod part_2;

pub(super) fn inventory_list() -> Vec<(&'static str, DspNodeCategory, &'static str)> {
    let mut list = Vec::new();
    list.extend(part_1::entries());
    list.extend(part_2::entries());
    list
}
