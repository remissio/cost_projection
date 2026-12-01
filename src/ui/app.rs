use std::time::Duration;

use chrono::{Datelike, Local, Months, NaiveDate};
use gpui_kit::component::{
    ActiveTheme, Icon, IconName, IndexPath, WindowExt,
    button::{Button, ButtonVariant, ButtonVariants},
    date_picker::{DatePickerEvent, DatePickerState},
    h_flex,
    input::{InputEvent, InputState},
    label::Label,
    scroll::ScrollableElement,
    select::{SearchableVec, SelectEvent, SelectItem, SelectState},
    tab::{Tab, TabBar},
    v_flex,
};
use gpui_kit::{prelude::*, *};

use crate::currency::{self, KNOWN, Money};
use crate::model::{Config, Currency, DATE_FMT, Entry, Flow, ShowCurrencyAs};
use crate::projection::Summary;
use crate::storage;

use super::MONTHS;

/// A select over plain text labels.
pub type LabelSelect = SelectState<SearchableVec<SharedString>>;
pub type CurrencySelect = SelectState<SearchableVec<CurrencyChoice>>;

/// What the currency dropdown has selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrencyKey {
    /// Index into [`KNOWN`].
    Known(usize),
    None,
    Other,
}

impl CurrencyKey {
    /// The selection that represents `currency`.
    fn of(currency: &Currency) -> Self {
        match currency::lookup(currency) {
            Some(i) => CurrencyKey::Known(i),
            None if currency.symbol.is_empty() && currency.name.is_empty() => CurrencyKey::None,
            None => CurrencyKey::Other,
        }
    }

    /// Position in the dropdown: the known currencies, then "None", then "Other".
    fn index(self) -> usize {
        match self {
            CurrencyKey::Known(i) => i,
            CurrencyKey::None => KNOWN.len(),
            CurrencyKey::Other => KNOWN.len() + 1,
        }
    }
}

/// One row of the currency dropdown: the name with its symbol beside it.
#[derive(Clone)]
pub struct CurrencyChoice {
    key: CurrencyKey,
    name: SharedString,
    symbol: SharedString,
    code: &'static str,
}

impl SelectItem for CurrencyChoice {
    type Value = CurrencyKey;

    fn title(&self) -> SharedString {
        if self.symbol.is_empty() {
            self.name.clone()
        } else {
            format!("{} ({})", self.name, self.symbol).into()
        }
    }

    fn render(&self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        h_flex()
            .w_full()
            .gap_4()
            .justify_between()
            .child(self.name.clone())
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.symbol.clone()),
            )
    }

    fn value(&self) -> &CurrencyKey {
        &self.key
    }

    /// Match the name, the symbol or the ISO code.
    fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        [self.name.as_ref(), self.symbol.as_ref(), self.code]
            .iter()
            .any(|s| s.to_lowercase().contains(&query))
    }
}

fn currency_items() -> SearchableVec<CurrencyChoice> {
    let known = KNOWN.iter().enumerate().map(|(i, k)| CurrencyChoice {
        key: CurrencyKey::Known(i),
        name: k.name.into(),
        symbol: k.symbol.into(),
        code: k.code,
    });
    let extra = [(CurrencyKey::None, "None"), (CurrencyKey::Other, "Other")].map(|(key, name)| {
        CurrencyChoice {
            key,
            name: name.into(),
            symbol: SharedString::default(),
            code: "",
        }
    });
    SearchableVec::new(known.chain(extra).collect::<Vec<_>>())
}

/// Widgets of the general settings section.
pub struct SettingsForm {
    pub currency: Entity<CurrencySelect>,
    pub show_as: Entity<LabelSelect>,
    pub other_symbol: Entity<InputState>,
    pub other_name: Entity<InputState>,
    /// Whether "Other" is selected, which shows the two inputs.
    pub other: bool,
    _subs: Vec<Subscription>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Title,
    Category,
    Amount,
    Interval,
    Date,
}

/// One editable row of the entries table.
pub struct EntryRow {
    pub id: usize,
    pub entry: Entry,
    pub title: Entity<InputState>,
    pub amount: Entity<InputState>,
    pub interval: Entity<InputState>,
    pub date: Entity<DatePickerState>,
    pub category: Entity<InputState>,
    pub flow: Entity<LabelSelect>,
    pub invalid: Vec<Field>,
    _subs: Vec<Subscription>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Overview,
    ThisMonth,
    Settings,
}

impl Page {
    const ALL: [Page; 3] = [Page::Overview, Page::ThisMonth, Page::Settings];

    fn label(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::ThisMonth => "Upcoming Transactions",
            Page::Settings => "Settings",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Page::Overview => IconName::ChartPie,
            Page::ThisMonth => IconName::Calendar,
            Page::Settings => IconName::Settings,
        }
    }
}

pub struct CostApp {
    pub page: Page,
    pub rows: Vec<EntryRow>,
    pub summary: Summary,
    pub currency: Currency,
    pub show_as: ShowCurrencyAs,
    /// Formatter for the current currency settings.
    pub money: Money,
    pub settings: SettingsForm,
    pub today: NaiveDate,
    /// First day of the month shown on the Upcoming Transactions page.
    pub viewed_month: NaiveDate,
    pub status: Option<SharedString>,
    /// Set while the config file on disk cannot be parsed; blocks the UI and all saving.
    pub config_error: Option<SharedString>,
    next_id: usize,
    /// Text last read from or written to the config file, used to spot external edits.
    disk_text: Option<String>,
    /// Edits not yet written to disk.
    dirty: bool,
    /// Pending debounced save; replacing it cancels the previous one.
    save_task: Option<Task<()>>,
    _watch_task: Task<()>,
    _lifecycle: Vec<Subscription>,
}

/// How long to wait after the last edit before writing the config.
const SAVE_DELAY: Duration = Duration::from_millis(500);
/// How often to check the config file for external changes.
const WATCH_INTERVAL: Duration = Duration::from_secs(1);

fn label_items(labels: impl IntoIterator<Item = &'static str>) -> SearchableVec<SharedString> {
    SearchableVec::new(
        labels
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>(),
    )
}

fn config_error_message(e: &anyhow::Error) -> SharedString {
    format!("{e:#}").into()
}

impl CostApp {
    pub fn new(
        loaded: anyhow::Result<(Config, String)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (config, disk_text, config_error) = match loaded {
            Ok((config, text)) => (config, Some(text), None),
            // Remember the broken text so the watcher only reacts once it changes.
            Err(e) => (
                Config::default(),
                storage::read_text().ok().flatten(),
                Some(config_error_message(&e)),
            ),
        };

        let watch_task = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(WATCH_INTERVAL).await;
                if this
                    .update_in(cx, |this, window, cx| this.tick(window, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        // Write pending edits when the window closes or the app quits.
        let lifecycle = vec![
            cx.on_release(|this, _| this.flush()),
            cx.on_app_quit(|this, _| {
                this.flush();
                async {}
            }),
        ];

        let settings = Self::build_settings(&config, window, cx);
        let today = Local::now().date_naive();
        let mut this = Self {
            page: Page::Overview,
            rows: Vec::new(),
            summary: Summary::default(),
            currency: config.currency.clone(),
            show_as: config.show_currency_as,
            money: Money::new(&config.currency, config.show_currency_as),
            settings,
            today,
            viewed_month: first_of_month(today),
            status: None,
            config_error,
            next_id: 0,
            disk_text,
            dirty: false,
            save_task: None,
            _watch_task: watch_task,
            _lifecycle: lifecycle,
        };
        this.apply_config(config, window, cx);
        this
    }

    /// Replace all state with a freshly loaded config.
    fn apply_config(&mut self, config: Config, window: &mut Window, cx: &mut Context<Self>) {
        self.settings = Self::build_settings(&config, window, cx);
        self.money = Money::new(&config.currency, config.show_currency_as);
        self.currency = config.currency;
        self.show_as = config.show_currency_as;
        self.replace_rows(config.costs, window, cx);
    }

    fn replace_rows(&mut self, entries: Vec<Entry>, window: &mut Window, cx: &mut Context<Self>) {
        self.rows.clear();
        for entry in entries {
            self.push_row(entry, window, cx);
        }
        self.recompute();
    }

    fn build_settings(
        config: &Config,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> SettingsForm {
        let key = CurrencyKey::of(&config.currency);
        let other = key == CurrencyKey::Other;
        let currency = cx.new(|cx| {
            SelectState::new(
                currency_items(),
                Some(IndexPath::new(key.index())),
                window,
                cx,
            )
            .searchable(true)
        });
        let show_as = cx.new(|cx| {
            SelectState::new(
                label_items(ShowCurrencyAs::ALL.map(ShowCurrencyAs::label)),
                Some(IndexPath::new(config.show_currency_as.index())),
                window,
                cx,
            )
        });
        // Prefilled only when the stored currency is a custom one; empty otherwise.
        let prefill = |value: &str| {
            if other {
                value.to_string()
            } else {
                String::new()
            }
        };
        let other_symbol = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Symbol")
                .default_value(prefill(&config.currency.symbol))
        });
        let other_name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Name")
                .default_value(prefill(&config.currency.name))
        });

        let subs = vec![
            cx.subscribe_in(
                &currency,
                window,
                |this, _, ev: &SelectEvent<SearchableVec<CurrencyChoice>>, window, cx| {
                    if let SelectEvent::Confirm(Some(key)) = ev {
                        this.select_currency(*key, window, cx);
                    }
                },
            ),
            cx.subscribe_in(
                &show_as,
                window,
                |this, _, ev: &SelectEvent<SearchableVec<SharedString>>, window, cx| {
                    let SelectEvent::Confirm(Some(label)) = ev else {
                        return;
                    };
                    if let Some(s) = ShowCurrencyAs::ALL
                        .iter()
                        .find(|s| s.label() == label.as_ref())
                    {
                        let s = *s;
                        this.update_currency(window, cx, |this| this.show_as = s);
                    }
                },
            ),
            cx.subscribe_in(
                &other_symbol,
                window,
                |this, input, ev: &InputEvent, window, cx| {
                    if let InputEvent::Change = ev
                        && this.settings.other
                    {
                        let value = input.read(cx).value().to_string();
                        this.update_currency(window, cx, |this| this.currency.symbol = value);
                    }
                },
            ),
            cx.subscribe_in(
                &other_name,
                window,
                |this, input, ev: &InputEvent, window, cx| {
                    if let InputEvent::Change = ev
                        && this.settings.other
                    {
                        let value = input.read(cx).value().to_string();
                        this.update_currency(window, cx, |this| this.currency.name = value);
                    }
                },
            ),
        ];

        SettingsForm {
            currency,
            show_as,
            other_symbol,
            other_name,
            other,
            _subs: subs,
        }
    }

    fn select_currency(&mut self, key: CurrencyKey, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.other = key == CurrencyKey::Other;
        let currency = match key {
            CurrencyKey::Known(i) => KNOWN[i].currency(),
            CurrencyKey::None => Currency {
                symbol: String::new(),
                name: String::new(),
            },
            CurrencyKey::Other => Currency {
                symbol: self.settings.other_symbol.read(cx).value().to_string(),
                name: self.settings.other_name.read(cx).value().to_string(),
            },
        };
        self.update_currency(window, cx, |this| this.currency = currency);
        cx.notify();
    }

    /// Change the currency settings and save them. If the number format changes, the
    /// entry rows are rebuilt so their amount fields use the new separators.
    fn update_currency(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        apply: impl FnOnce(&mut Self),
    ) {
        let before = (self.currency.clone(), self.show_as);
        apply(self);
        if (self.currency.clone(), self.show_as) == before {
            return;
        }
        let money = Money::new(&self.currency, self.show_as);
        let reformat = money.format != self.money.format;
        self.money = money;
        if reformat {
            self.replace_rows(self.entries(), window, cx);
        }
        self.commit(cx);
    }

    /// Periodic housekeeping: roll over to a new day and pick up external file changes.
    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let today = Local::now().date_naive();
        if today != self.today {
            // Follow the month change if the current month was being shown.
            if self.viewed_month == first_of_month(self.today) {
                self.viewed_month = first_of_month(today);
            }
            self.today = today;
            cx.notify();
        }
        self.check_disk(window, cx);
    }

    /// Move the Upcoming Transactions page `delta` months forward (or back if negative).
    pub fn shift_month(&mut self, delta: i32, cx: &mut Context<Self>) {
        let months = Months::new(delta.unsigned_abs());
        let shifted = if delta < 0 {
            self.viewed_month.checked_sub_months(months)
        } else {
            self.viewed_month.checked_add_months(months)
        };
        if let Some(m) = shifted {
            self.viewed_month = m;
            cx.notify();
        }
    }

    /// Reload the config if the file was changed outside the app.
    /// External changes win over edits that have not been saved yet.
    fn check_disk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = match storage::read_text() {
            Ok(Some(text)) => text,
            // The file is missing while loading has failed (e.g. it couldn't be created
            // at startup): retry a full load, which recreates the default file.
            Ok(None) if self.config_error.is_some() => {
                self.retry_load(window, cx);
                return;
            }
            _ => return,
        };
        if self.disk_text.as_deref() == Some(text.as_str()) {
            return;
        }
        let discarded = std::mem::take(&mut self.dirty);
        self.save_task = None;
        match storage::parse(&text) {
            Ok(config) => {
                self.config_error = None;
                self.status = discarded
                    .then(|| "Config changed on disk; unsaved edits were discarded.".into());
                self.apply_config(config, window, cx);
            }
            Err(e) => self.config_error = Some(config_error_message(&e)),
        }
        self.disk_text = Some(text);
        cx.notify();
    }

    fn retry_load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match storage::load() {
            Ok((config, text)) => {
                self.config_error = None;
                self.status = None;
                self.dirty = false;
                self.save_task = None;
                self.disk_text = Some(text);
                self.apply_config(config, window, cx);
                cx.notify();
            }
            Err(e) => {
                let message = config_error_message(&e);
                if self.config_error.as_ref() != Some(&message) {
                    self.config_error = Some(message);
                    cx.notify();
                }
            }
        }
    }

    /// Write pending edits to disk now.
    fn flush(&mut self) {
        if !self.dirty || self.config_error.is_some() {
            return;
        }
        let config = Config {
            show_currency_as: self.show_as,
            currency: self.currency.clone(),
            costs: self.entries(),
        };
        match storage::save(&config) {
            Ok(text) => {
                self.disk_text = Some(text);
                self.dirty = false;
                self.status = None;
            }
            Err(e) => self.status = Some(format!("Saving failed: {e:#}").into()),
        }
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.rows.iter().map(|r| r.entry.clone()).collect()
    }

    fn recompute(&mut self) {
        self.summary = Summary::from_entries(&self.entries());
    }

    /// Recompute projections and schedule a save once edits pause for `SAVE_DELAY`.
    fn commit(&mut self, cx: &mut Context<Self>) {
        self.recompute();
        if self.config_error.is_none() {
            self.dirty = true;
            self.save_task = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SAVE_DELAY).await;
                this.update(cx, |this, cx| {
                    this.flush();
                    cx.notify();
                })
                .ok();
            }));
        }
        cx.notify();
    }

    fn push_row(&mut self, entry: Entry, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.next_id;
        self.next_id += 1;

        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Title")
                .default_value(entry.title.clone())
        });
        let category = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Category")
                .default_value(entry.category.clone())
        });
        let amount = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(self.money.fmt_input(entry.change.abs()))
                .step(1.)
                .min(0.)
        });
        let interval = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(entry.interval.to_string())
                .step(1.)
                .min(1.)
        });
        let start = entry.start_date;
        let date = cx.new(|cx| {
            let mut s = DatePickerState::new(window, cx).date_format(DATE_FMT);
            s.set_date(start, window, cx);
            s
        });
        let flow = cx.new(|cx| {
            SelectState::new(
                label_items(Flow::ALL.map(Flow::label)),
                Some(IndexPath::new(entry.flow.index())),
                window,
                cx,
            )
        });

        let subs = vec![
            cx.subscribe_in(
                &title,
                window,
                move |this, input, ev: &InputEvent, _, cx| {
                    if let InputEvent::Change = ev {
                        let value = input.read(cx).value().to_string();
                        this.edit(id, Field::Title, cx, |e| {
                            e.title = value.trim().to_string();
                            !e.title.is_empty()
                        });
                    }
                },
            ),
            cx.subscribe_in(
                &category,
                window,
                move |this, input, ev: &InputEvent, _, cx| {
                    if let InputEvent::Change = ev {
                        let value = input.read(cx).value().to_string();
                        this.edit(id, Field::Category, cx, |e| {
                            e.category = value.trim().to_string();
                            !e.category.is_empty()
                        });
                    }
                },
            ),
            cx.subscribe_in(
                &amount,
                window,
                move |this, input, ev: &InputEvent, _, cx| {
                    if let InputEvent::Change = ev {
                        let parsed = this.money.parse(&input.read(cx).value());
                        this.edit(id, Field::Amount, cx, |e| match parsed {
                            Some(v) => {
                                e.change = v;
                                e.normalize_sign();
                                true
                            }
                            None => false,
                        });
                    }
                },
            ),
            cx.subscribe_in(
                &interval,
                window,
                move |this, input, ev: &InputEvent, _, cx| {
                    if let InputEvent::Change = ev {
                        let parsed = input
                            .read(cx)
                            .value()
                            .trim()
                            .parse::<u32>()
                            .ok()
                            .filter(|v| *v > 0);
                        this.edit(id, Field::Interval, cx, |e| match parsed {
                            Some(v) => {
                                e.interval = v;
                                true
                            }
                            None => false,
                        });
                    }
                },
            ),
            cx.subscribe_in(
                &date,
                window,
                move |this, _, ev: &DatePickerEvent, _, cx| {
                    let DatePickerEvent::Change(dt) = ev;
                    let picked = dt.start().map(|d| d.date());
                    this.edit(id, Field::Date, cx, |e| match picked {
                        Some(d) => {
                            e.start_date = d;
                            true
                        }
                        None => false,
                    });
                },
            ),
            cx.subscribe_in(
                &flow,
                window,
                move |this, _, ev: &SelectEvent<SearchableVec<SharedString>>, _, cx| {
                    let SelectEvent::Confirm(Some(label)) = ev else {
                        return;
                    };
                    if let Some(f) = Flow::ALL.iter().find(|f| f.label() == label.as_ref()) {
                        let f = *f;
                        this.edit_valid(id, cx, |e| {
                            e.flow = f;
                            e.normalize_sign();
                        });
                    }
                },
            ),
        ];

        self.rows.push(EntryRow {
            id,
            entry,
            title,
            amount,
            interval,
            date,
            category,
            flow,
            invalid: Vec::new(),
            _subs: subs,
        });
    }

    /// Apply an edit to a text field; `apply` returns whether the value was valid.
    /// Invalid values are flagged and the last valid entry is kept.
    fn edit(
        &mut self,
        id: usize,
        field: Field,
        cx: &mut Context<Self>,
        apply: impl FnOnce(&mut Entry) -> bool,
    ) {
        let Some(row) = self.rows.iter_mut().find(|r| r.id == id) else {
            return;
        };
        let mut candidate = row.entry.clone();
        row.invalid.retain(|f| *f != field);
        if apply(&mut candidate) {
            if candidate == row.entry {
                cx.notify();
                return;
            }
            row.entry = candidate;
            self.commit(cx);
        } else {
            row.invalid.push(field);
            cx.notify();
        }
    }

    fn edit_valid(&mut self, id: usize, cx: &mut Context<Self>, apply: impl FnOnce(&mut Entry)) {
        let Some(row) = self.rows.iter_mut().find(|r| r.id == id) else {
            return;
        };
        let before = row.entry.clone();
        apply(&mut row.entry);
        if row.entry != before {
            self.commit(cx);
        }
    }

    pub fn add_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entry = Entry {
            title: "New entry".into(),
            change: 0.0,
            interval: 1,
            start_date: self.today,
            category: "Uncategorized".into(),
            flow: Flow::Debit,
        };
        self.push_row(entry, window, cx);
        self.commit(cx);
    }

    /// Open the config file in the user's default JSON editor.
    fn open_config(&mut self, cx: &mut Context<Self>) {
        cx.open_with_system(&storage::config_path());
        self.status = None;
        cx.notify();
    }

    /// Ask for confirmation before removing an entry.
    pub fn confirm_remove(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.rows.iter().find(|r| r.id == id) else {
            return;
        };
        let title: SharedString = if row.entry.title.is_empty() {
            "this entry".into()
        } else {
            format!("\"{}\"", row.entry.title).into()
        };
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let this = this.clone();
            alert
                .confirm()
                .title("Delete entry?")
                .description(format!("{title} will be removed permanently."))
                .ok_text("Delete")
                .ok_variant(ButtonVariant::Danger)
                .cancel_text("Cancel")
                .on_ok(move |_, _, cx| {
                    this.update(cx, |this, cx| this.remove_entry(id, cx)).ok();
                    true
                })
        });
    }

    /// Move the dragged entry into the target entry's position and persist the new order.
    pub fn move_entry(&mut self, dragged: usize, target: usize, cx: &mut Context<Self>) {
        let from = self.rows.iter().position(|r| r.id == dragged);
        let to = self.rows.iter().position(|r| r.id == target);
        if let (Some(from), Some(to)) = (from, to)
            && from != to
        {
            let row = self.rows.remove(from);
            self.rows.insert(to, row);
            self.commit(cx);
        }
    }

    pub fn remove_entry(&mut self, id: usize, cx: &mut Context<Self>) {
        self.rows.retain(|r| r.id != id);
        self.commit(cx);
    }
}

impl Render for CostApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (bg, fg, danger, muted) = {
            let t = cx.theme();
            (t.background, t.foreground, t.danger, t.muted_foreground)
        };

        let header = h_flex()
            .px_6()
            .pt_4()
            .justify_between()
            .items_center()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .child("Cost Projection"),
            )
            .child(
                h_flex()
                    .gap_4()
                    .when_some(self.status.clone(), |el, status| {
                        el.child(Label::new(status).text_color(danger))
                    })
                    .child(
                        Button::new("open-config")
                            .icon(IconName::FolderOpen)
                            .label("Open config")
                            .on_click(cx.listener(|this, _, _, cx| this.open_config(cx))),
                    ),
            );

        let selected = Page::ALL.iter().position(|p| *p == self.page).unwrap_or(0);
        let nav = div().px_6().pt_2().child(
            TabBar::new("nav")
                .underline()
                .selected_index(selected)
                .children(Page::ALL.map(|p| {
                    Tab::new()
                        .prefix(div().pl_3().child(Icon::new(p.icon()).size_4()))
                        .label(p.label())
                        // Mirror the prefix's left padding so the underline extends
                        // equally past the icon and the label.
                        .suffix(div().pr_3())
                }))
                .suffix(div().pr_3().text_color(muted).child(format!(
                    "{} {} {}",
                    self.today.day(),
                    MONTHS[self.today.month0() as usize],
                    self.today.year()
                )))
                .on_click(cx.listener(|this, ix: &usize, window, cx| {
                    let page = Page::ALL[*ix];
                    if page != this.page {
                        // Don't leave a hidden input focused while another page shows.
                        window.blur(cx);
                        this.page = page;
                        this.viewed_month = first_of_month(this.today);
                        cx.notify();
                    }
                })),
        );

        let content = match self.page {
            Page::Overview => self.render_summary(window, cx).into_any_element(),
            Page::ThisMonth => self.render_upcoming(window, cx).into_any_element(),
            Page::Settings => self.render_settings(window, cx).into_any_element(),
        };

        let overlay = self
            .config_error
            .clone()
            .map(|err| Self::render_config_error(err, self.status.clone(), cx));

        v_flex()
            .relative()
            .size_full()
            // Clicking anywhere that isn't a focusable control clears focus. Controls
            // take focus first and mark the event as handled, so they are unaffected.
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                if !window.default_prevented() {
                    window.blur(cx);
                }
            })
            .bg(bg)
            .text_color(fg)
            .child(header)
            .child(nav)
            .child(
                div()
                    .id("page")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(div().p_6().child(content)),
            )
            .children(overlay)
    }
}

impl CostApp {
    /// Full-window overlay shown while the config file can't be parsed. It covers the
    /// whole UI so nothing can be edited (and saved over the file) until it is fixed;
    /// the file watcher removes it as soon as the file parses again.
    fn render_config_error(
        error: SharedString,
        status: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = cx.theme();
        div()
            .id("config-error")
            .absolute()
            .inset_0()
            .occlude()
            .bg(t.overlay)
            .flex()
            .items_center()
            .justify_center()
            .child(
                v_flex()
                    .max_w(px(560.))
                    .gap_3()
                    .p_6()
                    .rounded_lg()
                    .border_1()
                    .border_color(t.danger)
                    .bg(t.popover)
                    .text_color(t.popover_foreground)
                    .shadow_lg()
                    .child(
                        h_flex()
                            .gap_2()
                            .text_color(t.danger)
                            .child(Icon::new(IconName::TriangleAlert).size_5())
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .child("Configuration could not be loaded"),
                            ),
                    )
                    .child(div().text_sm().text_color(t.muted_foreground).child(error))
                    .child(
                        div()
                            .text_sm()
                            .child("Fix the file and save it; the app reloads it automatically."),
                    )
                    .when_some(status, |el, status| {
                        el.child(div().text_sm().text_color(t.danger).child(status))
                    })
                    .child(
                        h_flex().justify_end().child(
                            Button::new("overlay-open-config")
                                .primary()
                                .icon(IconName::FolderOpen)
                                .label("Open config")
                                .on_click(cx.listener(|this, _, _, cx| this.open_config(cx))),
                        ),
                    ),
            )
    }
}

fn first_of_month(date: NaiveDate) -> NaiveDate {
    date.with_day(1).unwrap_or(date)
}
