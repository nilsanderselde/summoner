// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

pub struct SclTuning {
    pub title: String,
    pub num_notes: usize,
    pub cents_or_ratios: Vec<f64>,
}

impl SclTuning {
    pub fn parse(content: &str) -> Result<Self, &'static str> {
        let mut lines = content
            .lines()
            .filter(|l| !l.trim().starts_with('!') && !l.trim().is_empty());
        let title = lines.next().ok_or("Missing title")?.trim().to_string();
        let num_notes_str = lines.next().ok_or("Missing number of notes")?;
        let num_notes = num_notes_str
            .trim()
            .parse::<usize>()
            .map_err(|_| "Invalid number of notes")?;

        let mut cents_or_ratios = Vec::new();
        for line in lines.take(num_notes) {
            let val_str = line.split_whitespace().next().unwrap_or("");
            if val_str.contains('.') {
                // Cents
                let cents: f64 = val_str.parse().map_err(|_| "Invalid cents value")?;
                if !cents.is_finite() {
                    return Err("Non-finite cents value");
                }
                cents_or_ratios.push(cents);
            } else if val_str.contains('/') {
                // Ratio
                let mut parts = val_str.split('/');
                let num: f64 = parts
                    .next()
                    .ok_or("Invalid ratio num")?
                    .parse()
                    .map_err(|_| "Invalid ratio num")?;
                let den: f64 = parts
                    .next()
                    .unwrap_or("1")
                    .parse()
                    .map_err(|_| "Invalid ratio den")?;
                if !num.is_finite() || !den.is_finite() || num <= 0.0 || den <= 0.0 {
                    return Err("Ratio numerator and denominator must be positive");
                }
                let cents = 1200.0 * (num / den).log2();
                if !cents.is_finite() {
                    return Err("Non-finite ratio");
                }
                cents_or_ratios.push(cents);
            } else {
                // Integer ratio
                let num: f64 = val_str.parse().map_err(|_| "Invalid integer ratio")?;
                if !num.is_finite() || num <= 0.0 {
                    return Err("Integer ratio must be positive");
                }
                let cents = 1200.0 * num.log2();
                cents_or_ratios.push(cents);
            }
        }

        Ok(Self {
            title,
            num_notes,
            cents_or_ratios,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scl_rejects_invalid_and_non_finite_values() {
        assert!(SclTuning::parse("bad\n1\n3/0\n").is_err());
        assert!(SclTuning::parse("bad\n1\n-5/4\n").is_err());
        assert!(SclTuning::parse("bad\n1\n0\n").is_err());
        assert!(SclTuning::parse("bad\n1\nNaN.\n").is_err());
        assert!(SclTuning::parse("bad\n1\ninf.\n").is_err());

        let valid = SclTuning::parse("JI\n2\n3/2\n2/1\n").unwrap();
        assert_eq!(valid.num_notes, 2);
        assert!((valid.cents_or_ratios[0] - 701.955).abs() < 1e-2);
        assert!((valid.cents_or_ratios[1] - 1200.0).abs() < 1e-6);
    }
}
