use chrono::{Datelike, NaiveDate};

use crate::model::Entry;

/// Signed net monthly amount of one category (credit positive, debit negative).
#[derive(Debug, Clone, PartialEq)]
pub struct CategoryTotal {
    pub name: String,
    pub monthly: f64,
}

/// Normalized monthly totals.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Summary {
    /// Categories in order of first appearance among the entries.
    pub categories: Vec<CategoryTotal>,
    /// Sum of all credit entries (positive).
    pub credit: f64,
    /// Sum of all debit entries (positive).
    pub debit: f64,
}

impl Summary {
    pub fn from_entries(entries: &[Entry]) -> Self {
        let mut s = Summary::default();
        for e in entries {
            let monthly = e.monthly();
            if e.flow.is_credit() {
                s.credit += monthly;
            } else {
                s.debit += monthly;
            }
            let signed = if e.flow.is_credit() {
                monthly
            } else {
                -monthly
            };
            match s.categories.iter_mut().find(|c| c.name == e.category) {
                Some(c) => c.monthly += signed,
                None => s.categories.push(CategoryTotal {
                    name: e.category.clone(),
                    monthly: signed,
                }),
            }
        }
        s
    }

    /// Position of a category, used to pick its colour consistently across pages.
    pub fn index_of(&self, name: &str) -> usize {
        self.categories
            .iter()
            .position(|c| c.name == name)
            .unwrap_or(0)
    }

    /// Money left after all debits (may be negative).
    pub fn leftover(&self) -> f64 {
        self.credit - self.debit
    }

    /// Share of total credit in percent (0 when there is no credit).
    pub fn percent(&self, value: f64) -> f64 {
        if self.credit > 0.0 {
            value / self.credit * 100.0
        } else {
            0.0
        }
    }
}

fn last_day_of_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(28)
}

/// The date the entry is booked in the given month, if any.
pub fn due_date_in_month(entry: &Entry, year: i32, month: u32) -> Option<NaiveDate> {
    let start = entry.start_date;
    let months_since = (year - start.year()) as i64 * 12 + month as i64 - start.month() as i64;
    if months_since < 0 || months_since % entry.interval.max(1) as i64 != 0 {
        return None;
    }
    let day = start.day().min(last_day_of_month(year, month));
    NaiveDate::from_ymd_opt(year, month, day)
}

pub type Scheduled<'a> = Vec<(NaiveDate, &'a Entry)>;

/// Entries due in the given month, split into (remaining after `today`, booked up to and
/// incl. `today`),
/// sorted by date. Past months are entirely booked, future months entirely remaining.
pub fn month_schedule(
    entries: &[Entry],
    year: i32,
    month: u32,
    today: NaiveDate,
) -> (Scheduled<'_>, Scheduled<'_>) {
    let mut due: Vec<_> = entries
        .iter()
        .filter_map(|e| due_date_in_month(e, year, month).map(|d| (d, e)))
        .collect();
    due.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.title.cmp(&b.1.title)));
    due.into_iter().partition(|(d, _)| *d > today)
}

/// Average days per month used for the daily allocation, so daily × 365 = yearly.
pub const DAYS_PER_MONTH: f64 = 365.0 / 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Config, Flow};

    fn sample() -> Config {
        serde_json::from_str(include_str!("fixtures/sample.json")).unwrap()
    }

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn entry(start: NaiveDate, interval: u32) -> Entry {
        Entry {
            title: "t".into(),
            change: -10.0,
            interval,
            start_date: start,
            category: "c".into(),
            flow: Flow::Debit,
        }
    }

    #[test]
    fn sample_totals() {
        let s = Summary::from_entries(&sample().costs);
        assert!((s.credit - 3200.0).abs() < 1e-6);
        // Monthly essentials plus the two yearly domains spread over 12 months.
        let ess = 1149.98 + 12.0 / 12.0 + 18.0 / 12.0;
        assert!((s.debit - (ess + 400.0)).abs() < 1e-6);
        let names: Vec<_> = s.categories.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Income", "Cost", "Investment", "Saving"]);
        assert!((s.categories[0].monthly - 3200.0).abs() < 1e-6);
        assert!((s.categories[1].monthly + ess).abs() < 1e-6);
        assert_eq!(s.categories[2].monthly, -250.0);
        assert_eq!(s.categories[3].monthly, -150.0);
        assert_eq!(s.index_of("Investment"), 2);
        assert!((s.leftover() - (3200.0 - ess - 400.0)).abs() < 1e-6);
    }

    #[test]
    fn mixed_category_nets_out() {
        let mut refund = entry(date(2025, 1, 1), 1);
        refund.change = 4.0;
        refund.flow = Flow::Credit;
        let s = Summary::from_entries(&[entry(date(2025, 1, 1), 1), refund]);
        assert_eq!(s.categories.len(), 1);
        assert_eq!(s.categories[0].monthly, -6.0);
        assert_eq!(s.credit, 4.0);
        assert_eq!(s.debit, 10.0);
    }

    #[test]
    fn yearly_interval() {
        let e = entry(date(2025, 3, 10), 12);
        assert_eq!(due_date_in_month(&e, 2026, 3), Some(date(2026, 3, 10)));
        assert_eq!(due_date_in_month(&e, 2026, 4), None);
        assert_eq!(due_date_in_month(&e, 2025, 3), Some(date(2025, 3, 10)));
    }

    #[test]
    fn clamps_to_month_end() {
        let e = entry(date(2025, 1, 31), 1);
        assert_eq!(due_date_in_month(&e, 2026, 2), Some(date(2026, 2, 28)));
        assert_eq!(due_date_in_month(&e, 2028, 2), Some(date(2028, 2, 29)));
        assert_eq!(due_date_in_month(&e, 2026, 4), Some(date(2026, 4, 30)));
    }

    #[test]
    fn future_start_not_due() {
        let e = entry(date(2027, 1, 1), 1);
        assert_eq!(due_date_in_month(&e, 2026, 12), None);
    }

    #[test]
    fn sample_schedule() {
        let cfg = sample();
        let (remaining, booked) = month_schedule(&cfg.costs, 2026, 11, date(2026, 11, 27));
        // All 12 monthly entries are due in November, neither yearly one is.
        let titles: Vec<_> = remaining.iter().map(|(_, e)| e.title.as_str()).collect();
        assert_eq!(titles, ["Streaming B"]);
        assert_eq!(booked.len(), 11);
        let (remaining, _) = month_schedule(&cfg.costs, 2026, 11, date(2026, 11, 10));
        let titles: Vec<_> = remaining.iter().map(|(_, e)| e.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Streaming A",
                "Salary",
                "Electricity (night storage)",
                "Streaming B"
            ]
        );
    }

    #[test]
    fn due_today_is_booked() {
        let cfg = sample();
        // Salary is due on the 15th.
        let (remaining, booked) = month_schedule(&cfg.costs, 2026, 11, date(2026, 11, 15));
        assert!(booked.iter().any(|(_, e)| e.title == "Salary"));
        assert!(remaining.iter().all(|(_, e)| e.title != "Salary"));
    }

    #[test]
    fn other_month_schedule() {
        let cfg = sample();
        let today = date(2026, 11, 27);
        // A past month is fully booked.
        let (remaining, booked) = month_schedule(&cfg.costs, 2026, 10, today);
        assert!(remaining.is_empty());
        assert_eq!(booked.len(), 12);
        // A future month is fully open; the yearly domain shows up in its due month.
        let (remaining, booked) = month_schedule(&cfg.costs, 2027, 2, today);
        assert!(booked.is_empty());
        assert_eq!(remaining.len(), 13);
        assert!(
            remaining
                .iter()
                .any(|(d, e)| e.title == "Domain A" && *d == date(2027, 2, 22))
        );
    }
}
