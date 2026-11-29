use gpui_kit::component::{
    ActiveTheme, StyledExt,
    chart::PieChart,
    group_box::{GroupBox, GroupBoxVariants},
    h_flex,
    table::{Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow},
    v_flex,
};
use gpui_kit::{prelude::*, *};

use super::app::CostApp;
use crate::currency::Money;
use crate::model::Entry;
use crate::projection::{DAYS_PER_MONTH, Summary};
use crate::theme;

const LEFTOVER_LABEL: &str = "Leftover";

// Columns share the width proportionally; the name column gets twice the share.
const NAME_WEIGHT: f32 = 2.0;

#[derive(Clone)]
struct Slice {
    name: SharedString,
    value: f64,
    color: Hsla,
}

fn swatch(color: Hsla) -> Div {
    div().size_3().rounded_full().bg(color).flex_none()
}

fn every(interval: u32) -> String {
    match interval {
        1 => "monthly".into(),
        12 => "yearly".into(),
        n => format!("every {n} months"),
    }
}

/// Header row shared by all overview tables.
fn header(first: &'static str, with_every: bool) -> TableHeader {
    TableHeader::new().child(
        TableRow::new()
            .child(
                TableHead::new()
                    .flex_basis(relative(NAME_WEIGHT))
                    .child(first),
            )
            .when(with_every, |r| r.child(TableHead::new().child("Interval")))
            .child(TableHead::new().text_right().child("Daily"))
            .child(TableHead::new().text_right().child("Monthly"))
            .child(TableHead::new().text_right().child("Yearly"))
            .child(TableHead::new().text_right().child("Share of income")),
    )
}

/// Daily / monthly / yearly / share cells for a normalized monthly amount.
fn amount_cells(
    row: TableRow,
    s: &Summary,
    money: &Money,
    monthly: f64,
    color: Option<Hsla>,
    bold: bool,
    signed_share: bool,
) -> TableRow {
    let cell = |text: String, color: Option<Hsla>| {
        TableCell::new()
            .text_right()
            .when(bold, |c| c.font_semibold())
            .child(div().when_some(color, |d, c| d.text_color(c)).child(text))
    };
    // Only the euro values are coloured; the share column keeps the default text colour.
    // Shares are shown unsigned, except where a negative value is meaningful (a deficit).
    let share = s.percent(monthly);
    let share = if signed_share { share } else { share.abs() };
    row.child(cell(money.fmt(monthly / DAYS_PER_MONTH), color))
        .child(cell(money.fmt(monthly), color))
        .child(cell(money.fmt(monthly * 12.0), color))
        .child(cell(format!("{share:.1} %"), None))
}

impl CostApp {
    /// Pie slices: every category that costs money on balance, plus what is left over.
    fn slices(&self) -> Vec<Slice> {
        let s = &self.summary;
        s.categories
            .iter()
            .enumerate()
            .filter(|(_, c)| c.monthly < 0.0)
            .map(|(i, c)| Slice {
                name: c.name.clone().into(),
                value: -c.monthly,
                color: theme::category_color(i),
            })
            .chain(std::iter::once(Slice {
                name: LEFTOVER_LABEL.into(),
                value: s.leftover().max(0.0),
                color: theme::fun_color(),
            }))
            .collect()
    }

    /// One table per category: the entries it is made of, with the category total in the footer.
    fn category_table(&self, index: usize, muted: Hsla) -> impl IntoElement {
        let s = &self.summary;
        let category = &s.categories[index];
        let mut entries: Vec<&Entry> = self
            .rows
            .iter()
            .map(|r| &r.entry)
            .filter(|e| e.category == category.name)
            .collect();
        entries.sort_by(|a, b| {
            b.monthly()
                .total_cmp(&a.monthly())
                .then_with(|| a.title.cmp(&b.title))
        });
        // Signs only matter when credit and debit entries share a category.
        let mixed = entries.iter().any(|e| e.flow != entries[0].flow);
        let shown = |monthly: f64| if mixed { monthly } else { monthly.abs() };

        let body = TableBody::new().children(entries.iter().enumerate().map(|(i, e)| {
            let row = TableRow::new()
                .id((SharedString::from(format!("category-{index}")), i))
                .child(
                    TableCell::new()
                        .flex_basis(relative(NAME_WEIGHT))
                        .child(e.title.clone()),
                )
                .child(TableCell::new().child(div().text_color(muted).child(every(e.interval))));
            let monthly = e.change.signum() * e.monthly();
            let color = mixed.then(|| theme::amount_color(monthly)).flatten();
            amount_cells(row, s, &self.money, shown(monthly), color, false, mixed)
        }));

        let footer_row = TableRow::new()
            .child(
                TableCell::new()
                    .flex_basis(relative(NAME_WEIGHT))
                    .font_semibold()
                    .child("Total"),
            )
            .child(TableCell::new());
        let total_color = mixed
            .then(|| theme::amount_color(category.monthly))
            .flatten();

        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_2()
                    .font_semibold()
                    .child(swatch(theme::category_color(index)))
                    .child(category.name.clone()),
            )
            .child(Table::new().child(header("Entry", true)).child(body).child(
                TableFooter::new().child(amount_cells(
                    footer_row,
                    s,
                    &self.money,
                    shown(category.monthly),
                    total_color,
                    true,
                    mixed,
                )),
            ))
    }

    pub(super) fn render_summary(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = cx.theme();
        let muted = t.muted_foreground;
        let s = &self.summary;
        let leftover = s.leftover();

        let summary_rows = s.categories.iter().enumerate().map(|(i, c)| {
            let row = TableRow::new().id(("summary", i)).child(
                TableCell::new().flex_basis(relative(NAME_WEIGHT)).child(
                    h_flex()
                        .gap_2()
                        .child(swatch(theme::category_color(i)))
                        .child(c.name.clone()),
                ),
            );
            amount_cells(
                row,
                s,
                &self.money,
                c.monthly,
                theme::amount_color(c.monthly),
                false,
                false,
            )
        });

        let summary = Table::new()
            .child(header("Category", false))
            .child(TableBody::new().children(summary_rows))
            .child(
                TableFooter::new().child(amount_cells(
                    TableRow::new().child(
                        TableCell::new()
                            .flex_basis(relative(NAME_WEIGHT))
                            .font_semibold()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(swatch(theme::fun_color()))
                                    .child(LEFTOVER_LABEL),
                            ),
                    ),
                    s,
                    &self.money,
                    leftover,
                    theme::amount_color(leftover),
                    true,
                    true,
                )),
            );

        // Single donut: percentage split of income. Colours match the table swatches.
        // Once costs exceed income the slices no longer add up to the income, so the
        // chart is replaced by a notice instead of showing a misleading split.
        let slices = self.slices();
        let chart = if leftover < -0.005 {
            v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .gap_1()
                .child(
                    div()
                        .font_semibold()
                        .text_color(theme::amount_color(leftover).unwrap_or(muted))
                        .child("Costs exceed income"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(format!("by {} per month", self.money.fmt(-leftover))),
                )
                .into_any_element()
        } else if s.credit > 0.0 {
            PieChart::new(slices)
                .id("pie-split")
                .value(|d: &Slice| d.value as f32)
                .color(|d: &Slice| d.color)
                .inner_radius_ratio(0.55)
                .pad_angle(0.02)
                .tooltip_name(|d: &Slice| d.name.clone())
                .tooltip_value(|_: &Slice, _, pct| format!("{pct:.1} %").into())
                .into_any_element()
        } else {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(muted)
                .child("No income yet")
                .into_any_element()
        };

        let breakdown = if s.categories.is_empty() {
            div()
                .text_color(muted)
                .child("No entries yet.")
                .into_any_element()
        } else {
            v_flex()
                .gap_6()
                .children((0..s.categories.len()).map(|i| self.category_table(i, muted)))
                .into_any_element()
        };

        v_flex()
            .gap_6()
            .child(
                GroupBox::new().fill().title("Projections").child(
                    h_flex()
                        .w_full()
                        .items_start()
                        .child(div().w(relative(0.75)).pr_6().child(summary))
                        .child(div().w(relative(0.25)).h(px(260.)).child(chart)),
                ),
            )
            .child(GroupBox::new().fill().title("Breakdown").child(breakdown))
    }
}
