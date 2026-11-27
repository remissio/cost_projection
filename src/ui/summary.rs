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
use crate::model::{Entry, Kind};
use crate::projection::{DAYS_PER_MONTH, Summary, fmt_eur};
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
    row.child(cell(fmt_eur(monthly / DAYS_PER_MONTH), color))
        .child(cell(fmt_eur(monthly), color))
        .child(cell(fmt_eur(monthly * 12.0), color))
        .child(cell(format!("{share:.1} %"), None))
}

impl CostApp {
    fn slices(&self) -> Vec<Slice> {
        let s = &self.summary;
        [
            (
                Kind::CostEssentials.label(),
                s.essentials,
                theme::kind_color(Kind::CostEssentials),
            ),
            (
                Kind::CostGrowth.label(),
                s.growth,
                theme::kind_color(Kind::CostGrowth),
            ),
            (
                Kind::CostStability.label(),
                s.stability,
                theme::kind_color(Kind::CostStability),
            ),
            (LEFTOVER_LABEL, s.fun().max(0.0), theme::fun_color()),
        ]
        .into_iter()
        .map(|(name, value, color)| Slice {
            name: name.into(),
            value,
            color,
        })
        .collect()
    }

    /// One table per category: the entries it is made of, with the category total in the footer.
    fn category_table(&self, kind: Kind, total: f64, muted: Hsla) -> impl IntoElement {
        let s = self.summary;
        let mut entries: Vec<&Entry> = self
            .rows
            .iter()
            .map(|r| &r.entry)
            .filter(|e| e.kind == kind)
            .collect();
        entries.sort_by(|a, b| {
            b.monthly()
                .total_cmp(&a.monthly())
                .then_with(|| a.title.cmp(&b.title))
        });

        let body = if entries.is_empty() {
            TableBody::new().child(
                TableRow::new().child(
                    TableCell::new().col_span(6).child(
                        div()
                            .text_color(muted)
                            .child("No entries in this category."),
                    ),
                ),
            )
        } else {
            TableBody::new().children(entries.iter().enumerate().map(|(i, e)| {
                let row = TableRow::new()
                    .id((kind.label(), i))
                    .child(
                        TableCell::new()
                            .flex_basis(relative(NAME_WEIGHT))
                            .child(e.title.clone()),
                    )
                    .child(
                        TableCell::new().child(div().text_color(muted).child(every(e.interval))),
                    );
                amount_cells(row, &s, e.monthly(), None, false, false)
            }))
        };

        let footer_row = TableRow::new()
            .child(
                TableCell::new()
                    .flex_basis(relative(NAME_WEIGHT))
                    .font_semibold()
                    .child("Total"),
            )
            .child(TableCell::new());

        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_2()
                    .font_semibold()
                    .child(swatch(theme::kind_color(kind)))
                    .child(kind.label()),
            )
            .child(Table::new().child(header("Entry", true)).child(body).child(
                TableFooter::new().child(amount_cells(footer_row, &s, total, None, true, false)),
            ))
    }

    pub(super) fn render_summary(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = cx.theme();
        let muted = t.muted_foreground;
        let s = self.summary;
        let fun = s.fun();

        let summary_row =
            |id: &'static str, name: &str, color: Hsla, monthly: f64, value_color: Option<Hsla>| {
                let row = TableRow::new().id(id).child(
                    TableCell::new().flex_basis(relative(NAME_WEIGHT)).child(
                        h_flex()
                            .gap_2()
                            .child(swatch(color))
                            .child(name.to_string()),
                    ),
                );
                amount_cells(row, &s, monthly, value_color, false, false)
            };

        let summary = Table::new()
            .child(header("Category", false))
            .child(
                TableBody::new()
                    .child(summary_row(
                        "income",
                        Kind::Income.label(),
                        theme::kind_color(Kind::Income),
                        s.income,
                        theme::amount_color(s.income),
                    ))
                    .child(summary_row(
                        "essentials",
                        Kind::CostEssentials.label(),
                        theme::kind_color(Kind::CostEssentials),
                        -s.essentials,
                        theme::amount_color(-s.essentials),
                    ))
                    .child(summary_row(
                        "growth",
                        Kind::CostGrowth.label(),
                        theme::kind_color(Kind::CostGrowth),
                        -s.growth,
                        theme::amount_color(-s.growth),
                    ))
                    .child(summary_row(
                        "stability",
                        Kind::CostStability.label(),
                        theme::kind_color(Kind::CostStability),
                        -s.stability,
                        theme::amount_color(-s.stability),
                    )),
            )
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
                    &s,
                    fun,
                    theme::amount_color(fun),
                    true,
                    true,
                )),
            );

        // Single donut: percentage split of income. Colours match the table swatches.
        // Once costs exceed income the slices no longer add up to the income, so the
        // chart is replaced by a notice instead of showing a misleading split.
        let slices = self.slices();
        let total: f64 = slices.iter().map(|s| s.value).sum();
        let chart = if fun < -0.005 {
            v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .gap_1()
                .child(
                    div()
                        .font_semibold()
                        .text_color(theme::amount_color(fun).unwrap_or(muted))
                        .child("Costs exceed income"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(format!("by {} per month", fmt_eur(-fun))),
                )
                .into_any_element()
        } else if total > 0.0 {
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
            .child(
                GroupBox::new().fill().title("Breakdown").child(
                    v_flex()
                        .gap_6()
                        .child(self.category_table(Kind::Income, s.income, muted))
                        .child(self.category_table(Kind::CostEssentials, s.essentials, muted))
                        .child(self.category_table(Kind::CostGrowth, s.growth, muted))
                        .child(self.category_table(Kind::CostStability, s.stability, muted)),
                ),
            )
    }
}
