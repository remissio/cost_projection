use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub costs: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub title: String,
    pub change: f64,
    pub interval: u32,
    #[serde(with = "date_format")]
    pub start_date: NaiveDate,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Income,
    CostEssentials,
    CostGrowth,
    CostStability,
}

impl Kind {
    pub const ALL: [Kind; 4] = [
        Kind::Income,
        Kind::CostEssentials,
        Kind::CostGrowth,
        Kind::CostStability,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Income => "Income",
            Kind::CostEssentials => "Cost - Essentials",
            Kind::CostGrowth => "Cost - Growth",
            Kind::CostStability => "Cost - Stability",
        }
    }

    pub fn is_income(self) -> bool {
        self == Kind::Income
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|k| *k == self).unwrap()
    }
}

impl Entry {
    /// Amount normalized to one month (always positive).
    pub fn monthly(&self) -> f64 {
        self.change.abs() / self.interval.max(1) as f64
    }

    /// Make the sign of `change` consistent with the kind: income positive, costs negative.
    pub fn normalize_sign(&mut self) {
        let abs = self.change.abs();
        self.change = if self.kind.is_income() { abs } else { -abs };
        if self.interval == 0 {
            self.interval = 1;
        }
    }
}

impl Config {
    pub fn normalize(&mut self) {
        self.costs.iter_mut().for_each(Entry::normalize_sign);
    }
}

pub const DATE_FMT: &str = "%d.%m.%Y";

mod date_format {
    use super::DATE_FMT;
    use chrono::NaiveDate;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(date: &NaiveDate, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&date.format(DATE_FMT).to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<NaiveDate, D::Error> {
        let s = String::deserialize(d)?;
        NaiveDate::parse_from_str(&s, DATE_FMT).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("fixtures/sample.json");

    #[test]
    fn sample_round_trip() {
        let cfg: Config = serde_json::from_str(SAMPLE).unwrap();
        assert_eq!(cfg.costs.len(), 14);
        assert_eq!(cfg.costs[0].kind, Kind::Income);
        assert_eq!(
            cfg.costs[0].start_date,
            NaiveDate::from_ymd_opt(2023, 3, 15).unwrap()
        );
        let json = serde_json::to_string_pretty(&cfg).unwrap();
        assert!(json.contains("\"start_date\": \"15.03.2023\""));
        assert!(json.contains("\"kind\": \"cost_essentials\""));
        let back: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg, back);
    }

    #[test]
    fn normalize_sign() {
        let mut e = Entry {
            title: "x".into(),
            change: 5.0,
            interval: 0,
            start_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            kind: Kind::CostGrowth,
        };
        e.normalize_sign();
        assert_eq!(e.change, -5.0);
        assert_eq!(e.interval, 1);
    }

    #[test]
    fn monthly() {
        let e = Entry {
            title: "x".into(),
            change: -24.0,
            interval: 12,
            start_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            kind: Kind::CostEssentials,
        };
        assert_eq!(e.monthly(), 2.0);
    }
}
