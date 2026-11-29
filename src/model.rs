use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub show_currency_as: ShowCurrencyAs,
    #[serde(default)]
    pub currency: Currency,
    pub costs: Vec<Entry>,
}

/// Whether amounts are labelled with the currency's symbol or its name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShowCurrencyAs {
    #[default]
    Symbol,
    Name,
}

impl ShowCurrencyAs {
    pub const ALL: [ShowCurrencyAs; 2] = [ShowCurrencyAs::Symbol, ShowCurrencyAs::Name];

    pub fn label(self) -> &'static str {
        match self {
            ShowCurrencyAs::Symbol => "Symbol",
            ShowCurrencyAs::Name => "Name",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|s| *s == self).unwrap()
    }
}

/// The currency amounts are shown in. Both fields are free text and may be empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Currency {
    pub symbol: String,
    pub name: String,
}

impl Default for Currency {
    fn default() -> Self {
        Self {
            symbol: "€".into(),
            name: "Euro".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub title: String,
    pub change: f64,
    pub interval: u32,
    #[serde(with = "date_format")]
    pub start_date: NaiveDate,
    /// Free-form category name; the set of categories is discovered from the entries.
    pub category: String,
    #[serde(rename = "type")]
    pub flow: Flow,
}

/// Whether an entry adds money (credit) or removes it (debit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Flow {
    Credit,
    Debit,
}

impl Flow {
    pub const ALL: [Flow; 2] = [Flow::Credit, Flow::Debit];

    pub fn label(self) -> &'static str {
        match self {
            Flow::Credit => "Credit",
            Flow::Debit => "Debit",
        }
    }

    pub fn is_credit(self) -> bool {
        self == Flow::Credit
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|f| *f == self).unwrap()
    }
}

impl Entry {
    /// Amount normalized to one month (always positive).
    pub fn monthly(&self) -> f64 {
        self.change.abs() / self.interval.max(1) as f64
    }

    /// Make the sign of `change` consistent with the flow: credit positive, debit negative.
    pub fn normalize_sign(&mut self) {
        let abs = self.change.abs();
        self.change = if self.flow.is_credit() { abs } else { -abs };
        if self.interval == 0 {
            self.interval = 1;
        }
        let trimmed = self.category.trim();
        if trimmed.len() != self.category.len() {
            self.category = trimmed.to_string();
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
        assert_eq!(cfg.currency, Currency::default());
        assert_eq!(cfg.costs[0].flow, Flow::Credit);
        assert_eq!(cfg.costs[0].category, "Income");
        assert_eq!(
            cfg.costs[0].start_date,
            NaiveDate::from_ymd_opt(2023, 3, 15).unwrap()
        );
        let json = serde_json::to_string_pretty(&cfg).unwrap();
        assert!(json.contains("\"start_date\": \"15.03.2023\""));
        assert!(json.contains("\"type\": \"debit\""));
        assert!(json.contains("\"category\": \"Cost\""));
        assert!(json.contains("\"show_currency_as\": \"Symbol\""));
        let back: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg, back);
    }

    #[test]
    fn currency_defaults_when_missing() {
        let cfg: Config = serde_json::from_str(r#"{ "costs": [] }"#).unwrap();
        assert_eq!(cfg.show_currency_as, ShowCurrencyAs::Symbol);
        assert_eq!(cfg.currency, Currency::default());
        assert_eq!(cfg.currency.symbol, "€");
        assert_eq!(cfg.currency.name, "Euro");
    }

    #[test]
    fn currency_round_trip() {
        let cfg = Config {
            show_currency_as: ShowCurrencyAs::Name,
            currency: Currency {
                symbol: String::new(),
                name: String::new(),
            },
            costs: Vec::new(),
        };
        let json = serde_json::to_string(&cfg).unwrap();
        assert_eq!(
            json,
            r#"{"show_currency_as":"Name","currency":{"symbol":"","name":""},"costs":[]}"#
        );
        assert_eq!(serde_json::from_str::<Config>(&json).unwrap(), cfg);
    }

    #[test]
    fn normalize_sign() {
        let mut e = Entry {
            title: "x".into(),
            change: 5.0,
            interval: 0,
            start_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            category: " Investment ".into(),
            flow: Flow::Debit,
        };
        e.normalize_sign();
        assert_eq!(e.change, -5.0);
        assert_eq!(e.interval, 1);
        assert_eq!(e.category, "Investment");
    }

    #[test]
    fn monthly() {
        let e = Entry {
            title: "x".into(),
            change: -24.0,
            interval: 12,
            start_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            category: "Cost".into(),
            flow: Flow::Debit,
        };
        assert_eq!(e.monthly(), 2.0);
    }
}
