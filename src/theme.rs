//! Catppuccin Mocha palette applied on top of the dark base theme.
use gpui_kit::component::{Colorize, Theme, ThemeMode};
use gpui_kit::{App, Hsla, rgb};

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

#[allow(dead_code)]
pub mod mocha {
    pub const ROSEWATER: u32 = 0xf5e0dc;
    pub const FLAMINGO: u32 = 0xf2cdcd;
    pub const PINK: u32 = 0xf5c2e7;
    pub const MAUVE: u32 = 0xcba6f7;
    pub const RED: u32 = 0xf38ba8;
    pub const MAROON: u32 = 0xeba0ac;
    pub const PEACH: u32 = 0xfab387;
    pub const YELLOW: u32 = 0xf9e2af;
    pub const GREEN: u32 = 0xa6e3a1;
    pub const TEAL: u32 = 0x94e2d5;
    pub const SKY: u32 = 0x89dceb;
    pub const SAPPHIRE: u32 = 0x74c7ec;
    pub const BLUE: u32 = 0x89b4fa;
    pub const LAVENDER: u32 = 0xb4befe;
    pub const TEXT: u32 = 0xcdd6f4;
    pub const SUBTEXT1: u32 = 0xbac2de;
    pub const SUBTEXT0: u32 = 0xa6adc8;
    pub const OVERLAY2: u32 = 0x9399b2;
    pub const OVERLAY1: u32 = 0x7f849c;
    pub const OVERLAY0: u32 = 0x6c7086;
    pub const SURFACE2: u32 = 0x585b70;
    pub const SURFACE1: u32 = 0x45475a;
    pub const SURFACE0: u32 = 0x313244;
    pub const BASE: u32 = 0x1e1e2e;
    pub const MANTLE: u32 = 0x181825;
    pub const CRUST: u32 = 0x11111b;
}

use mocha::*;

/// Category colours, assigned in order of first appearance. Peach (leftover) and
/// red (negative amounts) are left out so they keep their meaning.
const CATEGORY_PALETTE: [u32; 12] = [
    GREEN, BLUE, MAUVE, TEAL, SAPPHIRE, PINK, YELLOW, LAVENDER, FLAMINGO, SKY, MAROON, ROSEWATER,
];

/// Colour used for a category everywhere (tables, legend, pies), by its index in the summary.
pub fn category_color(index: usize) -> Hsla {
    c(CATEGORY_PALETTE[index % CATEGORY_PALETTE.len()])
}

pub fn fun_color() -> Hsla {
    c(PEACH)
}

/// Colour for a signed euro amount: Mocha green when positive, Mocha red when
/// negative, `None` (default text colour) for zero.
pub fn amount_color(value: f64) -> Option<Hsla> {
    if value > 0.005 {
        Some(c(GREEN))
    } else if value < -0.005 {
        Some(c(RED))
    } else {
        None
    }
}

pub fn apply(cx: &mut App) {
    // Switching mode reloads colours, so do it in a separate step first.
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |t| {
        let col = &mut t.colors;
        let accent = |hex: u32| (c(hex), c(hex).lighten(0.08), c(hex).darken(0.08));

        col.background = c(BASE);
        col.foreground = c(TEXT);
        col.border = c(SURFACE1);
        col.input = c(SURFACE1);
        col.ring = c(LAVENDER);
        col.caret = c(ROSEWATER);
        col.selection = c(OVERLAY2).opacity(0.3);
        col.muted = c(SURFACE0);
        col.muted_foreground = c(SUBTEXT0);
        col.accent = c(SURFACE0);
        col.accent_foreground = c(TEXT);
        col.popover = c(MANTLE);
        col.popover_foreground = c(TEXT);
        col.overlay = c(CRUST).opacity(0.6);
        col.window_border = c(SURFACE0);

        (col.primary, col.primary_hover, col.primary_active) = accent(MAUVE);
        col.primary_foreground = c(CRUST);
        col.secondary = c(SURFACE0);
        col.secondary_hover = c(SURFACE1);
        col.secondary_active = c(SURFACE2);
        col.secondary_foreground = c(TEXT);
        (col.danger, col.danger_hover, col.danger_active) = accent(RED);
        col.danger_foreground = c(CRUST);
        (col.success, col.success_hover, col.success_active) = accent(GREEN);
        col.success_foreground = c(CRUST);
        (col.warning, col.warning_hover, col.warning_active) = accent(YELLOW);
        col.warning_foreground = c(CRUST);
        (col.info, col.info_hover, col.info_active) = accent(SAPPHIRE);
        col.info_foreground = c(CRUST);

        col.button = c(SURFACE0);
        col.button_hover = c(SURFACE1);
        col.button_active = c(SURFACE2);
        col.button_foreground = c(TEXT);
        (
            col.button_primary,
            col.button_primary_hover,
            col.button_primary_active,
        ) = accent(MAUVE);
        col.button_primary_foreground = c(CRUST);
        (
            col.button_danger,
            col.button_danger_hover,
            col.button_danger_active,
        ) = accent(RED);
        col.button_danger_foreground = c(CRUST);
        (
            col.button_success,
            col.button_success_hover,
            col.button_success_active,
        ) = accent(GREEN);
        col.button_success_foreground = c(CRUST);
        (
            col.button_warning,
            col.button_warning_hover,
            col.button_warning_active,
        ) = accent(YELLOW);
        col.button_warning_foreground = c(CRUST);
        (
            col.button_info,
            col.button_info_hover,
            col.button_info_active,
        ) = accent(SAPPHIRE);
        col.button_info_foreground = c(CRUST);
        col.button_secondary = c(SURFACE0);
        col.button_secondary_hover = c(SURFACE1);
        col.button_secondary_active = c(SURFACE2);
        col.button_secondary_foreground = c(TEXT);

        col.link = c(BLUE);
        col.link_hover = c(SAPPHIRE);
        col.link_active = c(LAVENDER);

        col.group_box = c(MANTLE);
        col.group_box_foreground = c(SUBTEXT1);

        col.table = c(MANTLE);
        col.table_head = c(CRUST);
        col.table_head_foreground = c(SUBTEXT1);
        col.table_even = c(BASE);
        col.table_hover = c(SURFACE0);
        col.table_active = c(SURFACE0);
        col.table_active_border = c(LAVENDER);
        col.table_row_border = c(SURFACE0);
        col.table_foot = c(CRUST);
        col.table_foot_foreground = c(TEXT);

        col.list = c(MANTLE);
        col.list_even = c(BASE);
        col.list_head = c(CRUST);
        col.list_hover = c(SURFACE0);
        col.list_active = c(SURFACE0);
        col.list_active_border = c(LAVENDER);
        col.list_highlight_foreground = c(MAUVE);

        col.tab = c(MANTLE);
        col.tab_active = c(BASE);
        col.tab_active_foreground = c(TEXT);
        col.tab_bar = c(CRUST);
        col.tab_bar_segmented = c(SURFACE0);
        col.tab_foreground = c(SUBTEXT0);

        col.title_bar = c(CRUST);
        col.title_bar_border = c(SURFACE0);
        col.status_bar = c(CRUST);
        col.status_bar_border = c(SURFACE0);
        col.sidebar = c(MANTLE);
        col.sidebar_border = c(SURFACE0);
        col.sidebar_foreground = c(TEXT);
        col.sidebar_accent = c(SURFACE0);
        col.sidebar_accent_foreground = c(TEXT);
        col.sidebar_primary = c(MAUVE);
        col.sidebar_primary_foreground = c(CRUST);

        col.scrollbar = c(MANTLE).opacity(0.0);
        col.scrollbar_thumb = c(SURFACE2);
        col.scrollbar_thumb_hover = c(OVERLAY0);
        col.skeleton = c(SURFACE0);
        col.progress_bar = c(MAUVE);
        col.slider_bar = c(MAUVE);
        col.slider_thumb = c(TEXT);
        col.switch = c(SURFACE1);
        col.switch_thumb = c(TEXT);
        col.accordion = c(MANTLE);
        col.drag_border = c(LAVENDER);
        col.drop_target = c(LAVENDER).opacity(0.2);
        col.description_list_label = c(MANTLE);
        col.description_list_label_foreground = c(SUBTEXT0);

        col.chart_1 = c(BLUE);
        col.chart_2 = c(MAUVE);
        col.chart_3 = c(TEAL);
        col.chart_4 = c(PEACH);
        col.chart_5 = c(GREEN);
        col.chart_bullish = c(GREEN);
        col.chart_bearish = c(RED);
        col.chart_grid = c(SURFACE0);

        col.red = c(RED);
        col.red_light = c(MAROON);
        col.green = c(GREEN);
        col.green_light = c(TEAL);
        col.blue = c(BLUE);
        col.blue_light = c(SAPPHIRE);
        col.yellow = c(YELLOW);
        col.yellow_light = c(PEACH);
        col.magenta = c(PINK);
        col.magenta_light = c(FLAMINGO);
        col.cyan = c(SKY);
        col.cyan_light = c(TEAL);
    });
}
