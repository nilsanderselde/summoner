// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

mod part_1;
mod part_2;
mod part_3;

pub(super) fn normalize_type_name(name: &str) -> Option<&'static str> {
    let clean: String = name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    part_1::normalize_type_name(&clean)
        .or_else(|| part_2::normalize_type_name(&clean))
        .or_else(|| part_3::normalize_type_name(&clean))
}
