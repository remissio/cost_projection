//! Settings page: general settings above the entries editor. The editor is built from
//! plain flex rows styled like the gpui-kit table, because table rows can't act as drop
//! targets for drag-and-drop reordering.
use gpui_kit::component::{
    ActiveTheme, IconName, Sizable, StyledExt,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    date_picker::DatePicker,
    group_box::{GroupBox, GroupBoxVariants},
    h_flex,
    input::{Input, NumberInput},
    label::Label,
    select::Select,
    v_flex,
};
use gpui_kit::{prelude::*, *};

use super::app::{CostApp, Field};
use crate::theme;

// Columns share the width by weight; handle and delete columns stay narrow and fixed.
const W_TITLE: f32 = 3.0;
const W_CATEGORY: f32 = 2.0;
const W_FLOW: f32 = 1.2;
const W_AMOUNT: f32 = 1.5;
const W_INTERVAL: f32 = 1.2;
const W_DATE: f32 = 1.6;
const W_MONTHLY: f32 = 1.2;
const COL_HANDLE: Pixels = px(32.);
const COL_ACTION: Pixels = px(64.);

/// Payload carried while an entry row is being dragged; also renders the drag preview.
#[derive(Clone)]
struct DraggedEntry {
    id: usize,
    title: SharedString,
}

impl Render for DraggedEntry {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        div()
            .px_3()
            .py_1p5()
            .rounded_md()
            .border_1()
            .border_color(t.ring)
            .bg(t.popover)
            .text_color(t.popover_foreground)
            .text_sm()
            .shadow_md()
            .child(self.title.clone())
    }
}

/// A weighted table cell.
fn cell(weight: f32) -> Div {
    h_flex()
        .flex_basis(relative(weight))
        .flex_shrink_1()
        .min_w_0()
        .px_2()
        .py_2()
}

/// A fixed-width table cell.
fn fixed(width: Pixels) -> Div {
    h_flex().w(width).flex_none().justify_center().py_2()
}

/// Six-dot grip drawn with plain divs (the bundled icon set has no grip icon).
fn grip(color: Hsla) -> Div {
    let dot = || div().size(px(3.)).rounded_full().bg(color);
    let column = || v_flex().gap(px(3.)).child(dot()).child(dot()).child(dot());
    h_flex().gap(px(3.)).child(column()).child(column())
}

/// A labelled settings field.
fn field(label: &'static str, width: Pixels, control: impl IntoElement) -> Div {
    v_flex()
        .w(width)
        .gap_1()
        .child(Label::new(label).text_sm())
        .child(control)
}

impl CostApp {
    pub(super) fn render_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        v_flex()
            .gap_6()
            .child(self.render_general(cx))
            .child(self.render_entries(window, cx))
    }

    fn render_general(&self, _: &mut Context<Self>) -> impl IntoElement {
        let s = &self.settings;
        GroupBox::new().fill().title("General").child(
            h_flex()
                .gap_4()
                .items_end()
                .flex_wrap()
                .child(field(
                    "Currency",
                    px(280.),
                    Select::new(&s.currency)
                        .search_placeholder("Search currencies")
                        .small(),
                ))
                .child(field(
                    "Show currency as",
                    px(160.),
                    Select::new(&s.show_as).small(),
                ))
                .when(s.other, |row| {
                    row.child(field(
                        "Symbol",
                        px(120.),
                        Input::new(&s.other_symbol).small(),
                    ))
                    .child(field(
                        "Name",
                        px(200.),
                        Input::new(&s.other_name).small(),
                    ))
                }),
        )
    }

    fn render_entries(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let danger = t.danger;
        let muted = t.muted_foreground;
        let row_border = t.table_row_border;
        let head_bg = t.table_head;
        let head_fg = t.table_head_foreground;
        let table_bg = t.table;
        let hover_bg = t.table_hover;
        let drop_color = t.ring;

        let invalid_wrap = |invalid: bool, el: AnyElement| {
            div()
                .w_full()
                .rounded_md()
                .border_1()
                .border_color(if invalid { danger } else { transparent_black() })
                .child(el)
        };

        // Neutral grey (Mocha overlay1) at rest so it doesn't compete with the red
        // amounts; a soft red tint on hover hints that it's destructive.
        let delete_style = ButtonCustomVariant::new(cx)
            .color(transparent_black())
            .foreground(rgb(theme::mocha::OVERLAY1).into())
            .hover(danger.opacity(0.18))
            .active(danger.opacity(0.28));

        let header = h_flex()
            .w_full()
            .bg(head_bg)
            .text_color(head_fg)
            .font_medium()
            .child(fixed(COL_HANDLE))
            .child(cell(W_TITLE).child("Title"))
            .child(cell(W_CATEGORY).child("Category"))
            .child(cell(W_FLOW).child("Type"))
            .child(cell(W_AMOUNT).child("Amount"))
            .child(cell(W_INTERVAL).child("Every (months)"))
            .child(cell(W_DATE).child("Start date"))
            .child(cell(W_MONTHLY).justify_end().child("Per month"))
            .child(fixed(COL_ACTION));

        let unit = SharedString::from(self.money.unit.clone());
        let unit_before = self.money.unit_before;

        let rows = self.rows.iter().enumerate().map(|(ix, r)| {
            let id = r.id;
            let bad = |f: Field| r.invalid.contains(&f);
            let monthly = r.entry.change.signum() * r.entry.monthly();
            let payload = DraggedEntry {
                id,
                title: if r.entry.title.is_empty() {
                    "Entry".into()
                } else {
                    r.entry.title.clone().into()
                },
            };

            h_flex()
                .id(("entry-row", id))
                .w_full()
                .when(ix > 0, |row| row.border_t_1().border_color(row_border))
                .hover(|s| s.bg(hover_bg))
                // Highlight the row a dragged entry would land on.
                .drag_over::<DraggedEntry>(move |s, _, _, _| s.bg(drop_color.opacity(0.15)))
                .on_drop(cx.listener(move |this, dragged: &DraggedEntry, _, cx| {
                    this.move_entry(dragged.id, id, cx);
                }))
                .child(
                    fixed(COL_HANDLE).child(
                        div()
                            .id(("drag-handle", id))
                            .p_1()
                            .rounded_sm()
                            .cursor_grab()
                            .hover(|s| s.bg(drop_color.opacity(0.15)))
                            .child(grip(muted))
                            .on_drag(payload, |dragged, _, _, cx| cx.new(|_| dragged.clone())),
                    ),
                )
                .child(cell(W_TITLE).child(invalid_wrap(
                    bad(Field::Title),
                    Input::new(&r.title).small().into_any_element(),
                )))
                .child(cell(W_CATEGORY).child(invalid_wrap(
                    bad(Field::Category),
                    Input::new(&r.category).small().into_any_element(),
                )))
                .child(cell(W_FLOW).child(div().w_full().child(Select::new(&r.flow).small())))
                .child(
                    cell(W_AMOUNT).child(invalid_wrap(
                        bad(Field::Amount),
                        NumberInput::new(&r.amount)
                            .small()
                            .stepper(false)
                            .when(!unit.is_empty(), |input| {
                                if unit_before {
                                    input.prefix(unit.clone())
                                } else {
                                    input.suffix(unit.clone())
                                }
                            })
                            .into_any_element(),
                    )),
                )
                .child(
                    cell(W_INTERVAL).child(invalid_wrap(
                        bad(Field::Interval),
                        NumberInput::new(&r.interval)
                            .small()
                            .stepper(false)
                            .into_any_element(),
                    )),
                )
                .child(cell(W_DATE).child(invalid_wrap(
                    bad(Field::Date),
                    DatePicker::new(&r.date).small().into_any_element(),
                )))
                .child(
                    cell(W_MONTHLY).justify_end().child(
                        div()
                            .text_color(theme::amount_color(monthly).unwrap_or(muted))
                            .child(self.money.fmt(monthly)),
                    ),
                )
                .child(
                    fixed(COL_ACTION).child(
                        Button::new(("delete", id))
                            .icon(IconName::CircleX)
                            .custom(delete_style)
                            .tooltip("Remove entry")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.confirm_remove(id, window, cx)
                            })),
                    ),
                )
        });

        GroupBox::new()
            .fill()
            .title(
                h_flex().w_full().justify_between().child("Entries").child(
                    Button::new("add-entry")
                        .primary()
                        .small()
                        .icon(IconName::Plus)
                        .label("Add entry")
                        .on_click(cx.listener(|this, _, window, cx| this.add_entry(window, cx))),
                ),
            )
            .child(
                v_flex()
                    .w_full()
                    .text_sm()
                    .bg(table_bg)
                    .rounded_md()
                    .overflow_hidden()
                    .child(header)
                    .children(rows),
            )
            .when(self.rows.is_empty(), |g| {
                g.child(
                    div()
                        .font_semibold()
                        .text_color(muted)
                        .child("No entries yet — add one above."),
                )
            })
    }
}
