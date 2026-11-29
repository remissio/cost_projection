//! Currency catalogue and money formatting.
//!
//! The config only stores a currency's symbol and name. Well-known currencies are
//! recognized by that pair and formatted the way they are usually written; anything
//! else falls back to the German format (`1.050,00 X`).

use crate::model::{Currency, ShowCurrencyAs};

/// How numbers are written for a currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberFormat {
    pub decimal: char,
    pub group: char,
    pub decimals: u8,
    /// Whether the symbol goes before the number (`$1.00`) or after it (`1,00 €`).
    pub symbol_before: bool,
    /// Whether a space separates symbol and number.
    pub space: bool,
}

const fn nf(
    decimal: char,
    group: char,
    decimals: u8,
    symbol_before: bool,
    space: bool,
) -> NumberFormat {
    NumberFormat {
        decimal,
        group,
        decimals,
        symbol_before,
        space,
    }
}

/// `1.050,00 €`: the fallback for currencies without a known convention.
pub const GERMAN: NumberFormat = nf(',', '.', 2, false, true);
/// `$1,050.00`
const ENGLISH: NumberFormat = nf('.', ',', 2, true, false);
/// `¥1,050`
const ENGLISH_NO_CENTS: NumberFormat = nf('.', ',', 0, true, false);
/// `1 050,00 kr`
const SPACED: NumberFormat = nf(',', ' ', 2, false, true);

pub struct KnownCurrency {
    /// ISO 4217 code; only used to make the list searchable, never stored.
    pub code: &'static str,
    pub name: &'static str,
    pub symbol: &'static str,
    pub format: NumberFormat,
}

const fn known(
    code: &'static str,
    name: &'static str,
    symbol: &'static str,
    format: NumberFormat,
) -> KnownCurrency {
    KnownCurrency {
        code,
        name,
        symbol,
        format,
    }
}

/// Euro first (the default), the rest alphabetically by name.
pub const KNOWN: &[KnownCurrency] = &[
    known("EUR", "Euro", "€", GERMAN),
    known("AUD", "Australian Dollar", "A$", ENGLISH),
    known("BRL", "Brazilian Real", "R$", nf(',', '.', 2, true, true)),
    known("GBP", "British Pound", "£", ENGLISH),
    known("CAD", "Canadian Dollar", "CA$", ENGLISH),
    known("CNY", "Chinese Yuan", "CN¥", ENGLISH),
    known("CZK", "Czech Koruna", "Kč", SPACED),
    known("DKK", "Danish Krone", "kr.", GERMAN),
    known("HKD", "Hong Kong Dollar", "HK$", ENGLISH),
    known(
        "HUF",
        "Hungarian Forint",
        "Ft",
        nf(',', ' ', 0, false, true),
    ),
    known("INR", "Indian Rupee", "₹", ENGLISH),
    known("ILS", "Israeli New Shekel", "₪", ENGLISH),
    known("JPY", "Japanese Yen", "¥", ENGLISH_NO_CENTS),
    known("MXN", "Mexican Peso", "MX$", ENGLISH),
    known("NZD", "New Zealand Dollar", "NZ$", ENGLISH),
    known("NOK", "Norwegian Krone", "kr", SPACED),
    known("PLN", "Polish Złoty", "zł", SPACED),
    known("RUB", "Russian Ruble", "₽", SPACED),
    known("SGD", "Singapore Dollar", "S$", ENGLISH),
    known(
        "ZAR",
        "South African Rand",
        "R",
        nf(',', ' ', 2, true, false),
    ),
    known("KRW", "South Korean Won", "₩", ENGLISH_NO_CENTS),
    known("SEK", "Swedish Krona", "kr", SPACED),
    known("CHF", "Swiss Franc", "CHF", nf('.', '\'', 2, true, true)),
    known("THB", "Thai Baht", "฿", ENGLISH),
    known("TRY", "Turkish Lira", "₺", nf(',', '.', 2, true, false)),
    known("UAH", "Ukrainian Hryvnia", "₴", SPACED),
    known("USD", "US Dollar", "$", ENGLISH),
];

/// Index into [`KNOWN`] of the currency with exactly this symbol and name.
pub fn lookup(currency: &Currency) -> Option<usize> {
    KNOWN
        .iter()
        .position(|k| k.symbol == currency.symbol && k.name == currency.name)
}

impl KnownCurrency {
    pub fn currency(&self) -> Currency {
        Currency {
            symbol: self.symbol.into(),
            name: self.name.into(),
        }
    }
}

impl NumberFormat {
    /// Format the absolute value, optionally with thousands grouping.
    /// Returns whether the rounded value is negative, so tiny negatives don't print as `-0,00`.
    fn digits(&self, value: f64, group: bool) -> (bool, String) {
        let scale = 10u64.pow(self.decimals as u32);
        let units = (value.abs() * scale as f64).round() as u64;
        let negative = value < 0.0 && units > 0;
        let int = (units / scale).to_string();
        let mut out = String::new();
        for (i, c) in int.chars().enumerate() {
            if group && i > 0 && (int.len() - i).is_multiple_of(3) {
                out.push(self.group);
            }
            out.push(c);
        }
        if self.decimals > 0 {
            out.push(self.decimal);
            out.push_str(&format!(
                "{:0width$}",
                units % scale,
                width = self.decimals as usize
            ));
        }
        (negative, out)
    }

    /// Parse a non-negative amount written in this format. Thousands separators are
    /// optional and spaces/apostrophes are always ignored. With a comma decimal, `12.5`
    /// (no comma at all) is still read as a decimal.
    pub fn parse(&self, s: &str) -> Option<f64> {
        let s: String = s
            .trim()
            .chars()
            .filter(|c| !matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\'' | '’'))
            .collect();
        let normalized = if self.decimal == ',' {
            if s.contains(',') {
                s.replace('.', "").replace(',', ".")
            } else {
                s
            }
        } else {
            s.replace(',', "")
        };
        let v: f64 = normalized.parse().ok()?;
        (v.is_finite() && v >= 0.0).then_some(v)
    }
}

/// Formats amounts in the configured currency.
#[derive(Debug, Clone, PartialEq)]
pub struct Money {
    pub format: NumberFormat,
    /// Symbol or name shown next to the number; empty shows only the number.
    pub unit: String,
    pub unit_before: bool,
    space: bool,
}

impl Default for Money {
    fn default() -> Self {
        Self::new(&Currency::default(), ShowCurrencyAs::default())
    }
}

impl Money {
    pub fn new(currency: &Currency, show_as: ShowCurrencyAs) -> Self {
        let known = lookup(currency).map(|i| &KNOWN[i]);
        let format = known.map_or(GERMAN, |k| k.format);
        let (symbol, name) = (currency.symbol.trim(), currency.name.trim());
        // Prefer the requested representation, but show the other one rather than nothing.
        let (unit, use_symbol) = match show_as {
            ShowCurrencyAs::Symbol if !symbol.is_empty() || name.is_empty() => (symbol, true),
            ShowCurrencyAs::Name if name.is_empty() => (symbol, true),
            _ => (name, false),
        };
        let (unit_before, space) = match known {
            Some(k) if use_symbol => (k.format.symbol_before, k.format.space),
            _ => (false, true),
        };
        Self {
            format,
            unit: unit.to_string(),
            unit_before,
            space,
        }
    }

    /// Format an amount for display, e.g. `1.050,00 €` or `-$42.75`.
    pub fn fmt(&self, value: f64) -> String {
        let (negative, digits) = self.format.digits(value, true);
        let sign = if negative { "-" } else { "" };
        let space = if self.space { " " } else { "" };
        match (self.unit.as_str(), self.unit_before) {
            ("", _) => format!("{sign}{digits}"),
            (unit, true) => format!("{sign}{unit}{space}{digits}"),
            (unit, false) => format!("{sign}{digits}{space}{unit}"),
        }
    }

    /// The absolute value as plain number for an input field (no grouping, no unit).
    pub fn fmt_input(&self, value: f64) -> String {
        self.format.digits(value.abs(), false).1
    }

    pub fn parse(&self, s: &str) -> Option<f64> {
        self.format.parse(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cur(symbol: &str, name: &str) -> Currency {
        Currency {
            symbol: symbol.into(),
            name: name.into(),
        }
    }

    fn money(symbol: &str, name: &str) -> Money {
        Money::new(&cur(symbol, name), ShowCurrencyAs::Symbol)
    }

    #[test]
    fn euro_default() {
        let m = Money::default();
        assert_eq!(m.fmt(2480.0), "2.480,00 €");
        assert_eq!(m.fmt(-42.75), "-42,75 €");
        assert_eq!(m.fmt(1234567.891), "1.234.567,89 €");
        assert_eq!(m.fmt(0.0), "0,00 €");
        assert_eq!(m.fmt(-0.001), "0,00 €");
        assert_eq!(m.fmt_input(1050.0), "1050,00");
    }

    #[test]
    fn known_formats() {
        assert_eq!(money("$", "US Dollar").fmt(-1050.0), "-$1,050.00");
        assert_eq!(money("¥", "Japanese Yen").fmt(1050.4), "¥1,050");
        assert_eq!(money("CHF", "Swiss Franc").fmt(1050.0), "CHF 1'050.00");
        assert_eq!(money("kr", "Swedish Krona").fmt(1050.0), "1 050,00 kr");
        assert_eq!(money("R$", "Brazilian Real").fmt(1050.0), "R$ 1.050,00");
    }

    #[test]
    fn show_as_name() {
        let m = Money::new(&cur("$", "US Dollar"), ShowCurrencyAs::Name);
        assert_eq!(m.fmt(1050.0), "1,050.00 US Dollar");
        let m = Money::new(&Currency::default(), ShowCurrencyAs::Name);
        assert_eq!(m.fmt(1050.0), "1.050,00 Euro");
    }

    #[test]
    fn missing_representation_falls_back() {
        let m = Money::new(&cur("X", ""), ShowCurrencyAs::Name);
        assert_eq!(m.fmt(1.0), "1,00 X");
        let m = Money::new(&cur("", "Coins"), ShowCurrencyAs::Symbol);
        assert_eq!(m.fmt(1.0), "1,00 Coins");
    }

    #[test]
    fn unknown_and_empty() {
        assert_eq!(money("", "").fmt(1050.0), "1.050,00");
        assert_eq!(money("Bt", "Bitcoin").fmt(1050.0), "1.050,00 Bt");
        // Only an exact symbol+name pair counts as known.
        assert_eq!(money("$", "Dollar").fmt(1050.0), "1.050,00 $");
    }

    #[test]
    fn lookup_pairs() {
        assert_eq!(lookup(&Currency::default()), Some(0));
        assert!(lookup(&cur("$", "US Dollar")).is_some());
        assert_eq!(lookup(&cur("", "")), None);
        assert_eq!(lookup(&cur("€", "Euros")), None);
    }

    #[test]
    fn catalogue_is_unique() {
        for (i, a) in KNOWN.iter().enumerate() {
            for b in &KNOWN[i + 1..] {
                assert_ne!(a.code, b.code);
                assert!(a.symbol != b.symbol || a.name != b.name);
            }
        }
    }

    #[test]
    fn prefill_round_trips() {
        for k in KNOWN {
            let m = money(k.symbol, k.name);
            for v in [0.0_f64, 7.5, 1050.0, 1234567.89] {
                let expected = if k.format.decimals == 0 { v.round() } else { v };
                assert_eq!(m.parse(&m.fmt_input(v)), Some(expected), "{}", k.code);
                assert_eq!(
                    m.parse(&m.fmt(v).replace(k.symbol, "")),
                    Some(expected),
                    "{}",
                    k.code
                );
            }
        }
    }

    #[test]
    fn german_amounts() {
        let p = |s| GERMAN.parse(s);
        assert_eq!(p("12.34"), Some(12.34));
        assert_eq!(p("1,5"), Some(1.5));
        assert_eq!(p(" 7 "), Some(7.0));
        assert_eq!(p("2.480,00"), Some(2480.0));
        assert_eq!(p("1.234.567,89"), Some(1234567.89));
        assert_eq!(p("0"), Some(0.0));
    }

    #[test]
    fn english_amounts() {
        let p = |s| ENGLISH.parse(s);
        assert_eq!(p("12.34"), Some(12.34));
        assert_eq!(p("2,480.00"), Some(2480.0));
        assert_eq!(p("1,234,567.89"), Some(1234567.89));
        assert_eq!(p("1'050.5"), Some(1050.5));
    }

    #[test]
    fn rejected_amounts() {
        for f in [GERMAN, ENGLISH] {
            assert_eq!(f.parse("-1"), None);
            assert_eq!(f.parse(""), None);
            assert_eq!(f.parse("abc"), None);
            assert_eq!(f.parse("inf"), None);
            assert_eq!(f.parse("NaN"), None);
        }
        assert_eq!(GERMAN.parse("1,2,3"), None);
        assert_eq!(ENGLISH.parse("1.2.3"), None);
    }
}
