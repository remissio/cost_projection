use chrono::Datelike;
use gpui_kit::component::{
    ActiveTheme, IconName, StyledExt,
    button::{Button, ButtonVariants},
    group_box::{GroupBox, GroupBoxVariants},
    h_flex,
    table::{Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow},
};
use gpui_kit::{prelude::*, *};

use super::MONTHS;
use super::app::CostApp;
use crate::model::Entry;
use crate::projection::month_schedule;
use crate::theme;

impl CostApp {
    pub(super) fn render_upcoming(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = cx.theme();
        let entries = self.entries();
        let (remaining, booked) = month_schedule(
            &entries,
            self.viewed_month.year(),
            self.viewed_month.month(),
            self.today,
        );
        // A past month has nothing left to pay, so its footer totals what was booked instead.
        let past_month = (self.viewed_month.year(), self.viewed_month.month())
            < (self.today.year(), self.today.month());
        let (footer_items, footer_label, footer_unit, income_label) = if past_month {
            (&booked, "Booked", "item(s)", "received")
        } else {
            (&remaining, "Still due", "open item(s)", "incoming")
        };
        let footer_costs: f64 = footer_items
            .iter()
            .filter(|(_, e)| !e.flow.is_credit())
            .map(|(_, e)| e.change)
            .sum();
        let footer_income: f64 = footer_items
            .iter()
            .filter(|(_, e)| e.flow.is_credit())
            .map(|(_, e)| e.change)
            .sum();
        let muted = t.muted_foreground;

        let row = |ix: ElementId, date: chrono::NaiveDate, e: &Entry, done: bool| {
            let category_color = theme::category_color(self.summary.index_of(&e.category));
            let color = if e.flow.is_credit() {
                theme::amount_color(e.change).unwrap_or(t.foreground)
            } else {
                t.foreground
            };
            TableRow::new()
                .id(ix)
                .when(done, |r| r.text_color(muted).line_through())
                .child(TableCell::new().child(date.format("%a, %d.%m.").to_string()))
                .child(TableCell::new().child(e.title.clone()))
                .child(
                    TableCell::new().child(
                        h_flex()
                            .gap_2()
                            .child(div().size_3().rounded_full().bg(category_color))
                            .child(e.category.clone()),
                    ),
                )
                .child(
                    TableCell::new().text_right().child(
                        div()
                            .when(!done, |d| d.text_color(color))
                            .child(self.money.fmt(e.change)),
                    ),
                )
        };

        let month_label = format!(
            "{} {}",
            MONTHS[self.viewed_month.month0() as usize],
            self.viewed_month.year()
        );
        let title = h_flex()
            .w_full()
            .justify_between()
            .items_center()
            .child(
                Button::new("prev-month")
                    .ghost()
                    .icon(IconName::ChevronLeft)
                    .on_click(cx.listener(|this, _, _, cx| this.shift_month(-1, cx))),
            )
            .child(div().font_semibold().child(month_label.clone()))
            .child(
                Button::new("next-month")
                    .ghost()
                    .icon(IconName::ChevronRight)
                    .on_click(cx.listener(|this, _, _, cx| this.shift_month(1, cx))),
            );

        let body = TableBody::new()
            .children(
                booked
                    .iter()
                    .enumerate()
                    .map(|(i, (d, e))| row(("booked", i).into(), *d, e, true)),
            )
            .children(
                remaining
                    .iter()
                    .enumerate()
                    .map(|(i, (d, e))| row(("remaining", i).into(), *d, e, false)),
            );

        GroupBox::new()
            .fill()
            .title(title)
            .child(if remaining.is_empty() && booked.is_empty() {
                div()
                    .text_color(muted)
                    .child(format!("Nothing is due in {month_label}."))
                    .into_any_element()
            } else {
                Table::new()
                    .child(
                        TableHeader::new().child(
                            TableRow::new()
                                .child(TableHead::new().child("Due"))
                                .child(TableHead::new().child("Title"))
                                .child(TableHead::new().child("Category"))
                                .child(TableHead::new().text_right().child("Amount")),
                        ),
                    )
                    .child(body)
                    .child(
                        TableFooter::new().child(
                            TableRow::new()
                                .child(TableCell::new().col_span(3).font_semibold().child(format!(
                                    "{footer_label}: {} {footer_unit}{}",
                                    footer_items.len(),
                                    if footer_income > 0.0 {
                                        format!(
                                            ", {income_label} {}",
                                            self.money.fmt(footer_income)
                                        )
                                    } else {
                                        String::new()
                                    }
                                )))
                                .child(
                                    TableCell::new()
                                        .text_right()
                                        .font_semibold()
                                        .child(self.money.fmt(footer_costs)),
                                ),
                        ),
                    )
                    .into_any_element()
            })
    }
}
