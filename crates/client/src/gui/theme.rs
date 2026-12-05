use gpui_kit::{
    component::{Theme, ThemeMode},
    px, rgb, rgba, App, Global, Hsla, Pixels,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Colours {
    pub window: Hsla,
    pub link: Hsla,
    pub surface: Hsla,
    pub card: Hsla,
    pub card_hover: Hsla,
    pub raised: Hsla,
    pub raised_hover: Hsla,
    pub segment: Hsla,
    pub line: Hsla,
    pub edge: Hsla,
    pub text: Hsla,
    pub text_dim: Hsla,
    pub text_faint: Hsla,
    pub good: Hsla,
    pub bad: Hsla,
    pub warn: Hsla,
    pub gold: Hsla,
    pub scrim: Hsla,
    pub toast: Hsla,
    pub menu: Hsla,
    pub menu_hover: Hsla,
    pub sketch_line: Hsla,
    pub scroll_thumb: Hsla,
    pub scroll_thumb_hover: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub on_accent: Hsla,
    pub good_fill: Hsla,
    pub bad_fill: Hsla,
    pub knob: Hsla,
    pub stage: Hsla,
    pub on_stage: Hsla,
    pub on_stage_dim: Hsla,
    pub on_stage_faint: Hsla,
    pub stage_card: Hsla,
    pub stage_card_lit: Hsla,
    pub stage_edge: Hsla,
    pub stage_button: Hsla,
    pub stage_button_lit: Hsla,
    pub stage_plate: Hsla,
    pub stage_bar: Hsla,
}

pub(crate) const AVATARS: [u32; 10] = [
    0xc34e4e, 0xaa6244, 0x916e3a, 0x367f87, 0x407aa1, 0x4f72c4, 0x6652cc, 0x9952cc, 0xb548b5,
    0xbe4c85,
];

pub(crate) fn avatar(tint: usize) -> Hsla {
    rgb(AVATARS[tint % AVATARS.len()]).into()
}

struct Shades {
    window: u32,
    link: u32,
    surface: u32,
    card: u32,
    card_hover: u32,
    raised: u32,
    raised_hover: u32,
    segment: u32,
    line: u32,
    edge: u32,
    text: u32,
    text_dim: u32,
    text_faint: u32,
    good: u32,
    bad: u32,
    warn: u32,
    gold: u32,
    scrim_with_alpha: u32,
    toast: u32,
    menu: u32,
    menu_hover: u32,
    sketch_line: u32,
    scroll_thumb: u32,
    scroll_thumb_hover: u32,
}

fn colours(shades: Shades) -> Colours {
    Colours {
        window: rgb(shades.window).into(),
        link: rgb(shades.link).into(),
        surface: rgb(shades.surface).into(),
        card: rgb(shades.card).into(),
        card_hover: rgb(shades.card_hover).into(),
        raised: rgb(shades.raised).into(),
        raised_hover: rgb(shades.raised_hover).into(),
        segment: rgb(shades.segment).into(),
        line: rgb(shades.line).into(),
        edge: rgb(shades.edge).into(),
        text: rgb(shades.text).into(),
        text_dim: rgb(shades.text_dim).into(),
        text_faint: rgb(shades.text_faint).into(),
        good: rgb(shades.good).into(),
        bad: rgb(shades.bad).into(),
        warn: rgb(shades.warn).into(),
        gold: rgb(shades.gold).into(),
        scrim: rgba(shades.scrim_with_alpha).into(),
        toast: rgb(shades.toast).into(),
        menu: rgb(shades.menu).into(),
        menu_hover: rgb(shades.menu_hover).into(),
        sketch_line: rgb(shades.sketch_line).into(),
        scroll_thumb: rgb(shades.scroll_thumb).into(),
        scroll_thumb_hover: rgb(shades.scroll_thumb_hover).into(),
        accent: rgb(0xff0054).into(),
        accent_hover: rgb(0xff1f69).into(),
        on_accent: rgb(0xffffff).into(),
        good_fill: rgb(0x248a3d).into(),
        bad_fill: rgb(0xd70015).into(),
        knob: rgb(0xffffff).into(),
        stage: rgb(0x000000).into(),
        on_stage: rgb(0xffffff).into(),
        on_stage_dim: rgba(0xffffffb3).into(),
        on_stage_faint: rgba(0xffffff99).into(),
        stage_card: rgba(0xffffff12).into(),
        stage_card_lit: rgba(0xffffff1f).into(),
        stage_edge: rgba(0xffffff26).into(),
        stage_button: rgba(0xffffff1f).into(),
        stage_button_lit: rgba(0xffffff2e).into(),
        stage_plate: rgba(0x000000a6).into(),
        stage_bar: rgba(0x000000b8).into(),
    }
}

pub(crate) fn light() -> Colours {
    colours(Shades {
        window: 0xf5f5f7,
        link: 0xd6004a,
        surface: 0xffffff,
        card: 0xffffff,
        card_hover: 0xf0f0f3,
        raised: 0xececf0,
        raised_hover: 0xe2e2e8,
        segment: 0xffffff,
        line: 0xdedee3,
        edge: 0xdedee3,
        text: 0x1d1d1f,
        text_dim: 0x636366,
        text_faint: 0x86868b,
        good: 0x248a3d,
        bad: 0xd70015,
        warn: 0xb35c00,
        gold: 0x9c7500,
        scrim_with_alpha: 0x00000047,
        toast: 0x1d1d1f,
        menu: 0xffffff,
        menu_hover: 0xececf0,
        sketch_line: 0xd6d6db,
        scroll_thumb: 0xc7c7cc,
        scroll_thumb_hover: 0xa1a1a6,
    })
}

pub(crate) fn dark() -> Colours {
    colours(Shades {
        window: 0x0e0f11,
        link: 0xff2d6b,
        surface: 0x16171b,
        card: 0x1b1c21,
        card_hover: 0x24262c,
        raised: 0x1f2126,
        raised_hover: 0x292b32,
        segment: 0x3a3c43,
        line: 0x26282f,
        edge: 0x3a3c43,
        text: 0xecedf0,
        text_dim: 0x9a9ea8,
        text_faint: 0x7a7e87,
        good: 0x34c759,
        bad: 0xff453a,
        warn: 0xff9f0a,
        gold: 0xffd60a,
        scrim_with_alpha: 0x00000085,
        toast: 0x2c2e35,
        menu: 0x26282e,
        menu_hover: 0x32343c,
        sketch_line: 0x3a3c43,
        scroll_thumb: 0x3a3c43,
        scroll_thumb_hover: 0x565963,
    })
}

fn nothing() -> Hsla {
    gpui_kit::transparent_black()
}

pub(crate) struct Look {
    pub c: Colours,
}

impl Global for Look {}

pub(crate) trait Themed {
    fn c(&self) -> &Colours;
}

impl Themed for App {
    fn c(&self) -> &Colours {
        &self.global::<Look>().c
    }
}

pub(crate) const CHROME: Pixels = px(34.0);
pub(crate) const CHROME_BUTTON: Pixels = px(46.0);

pub(crate) const RADIUS: Pixels = px(10.0);
pub(crate) const RADIUS_SMALL: Pixels = px(7.0);
pub(crate) const RADIUS_TINY: Pixels = px(5.0);
pub(crate) const RADIUS_LARGE: Pixels = px(14.0);
pub(crate) const SIDEBAR: Pixels = px(292.0);
pub(crate) const POPOVER: Pixels = px(268.0);
pub(crate) const SHEET_NARROW: Pixels = px(400.0);
pub(crate) const SHEET_MEDIUM: Pixels = px(560.0);
pub(crate) const SHEET_WIDE: Pixels = px(760.0);

pub(crate) const CONTROL_LARGE: Pixels = px(40.0);
pub(crate) const CONTROL: Pixels = px(36.0);
pub(crate) const CONTROL_SMALL: Pixels = px(32.0);
pub(crate) const CONTROL_COMPACT: Pixels = px(28.0);
pub(crate) const TOOL: Pixels = px(40.0);
pub(crate) const ROW: Pixels = px(36.0);
pub(crate) const CHAT_AVATAR: Pixels = px(36.0);
pub(crate) const CARD_AVATAR: Pixels = px(40.0);
pub(crate) const CHAT_CARD: Pixels = px(432.0);
pub(crate) const EMBED_THUMB: Pixels = px(80.0);

pub(crate) const ICON_MARK: Pixels = px(14.0);
pub(crate) const ICON_SMALL: Pixels = px(16.0);
pub(crate) const ICON: Pixels = px(18.0);
pub(crate) const ICON_TOOL: Pixels = px(20.0);
pub(crate) const ICON_CHROME: Pixels = px(10.0);

pub(crate) const SPACE_XXS: Pixels = px(2.0);
pub(crate) const SPACE_XS: Pixels = px(4.0);
pub(crate) const SPACE_S: Pixels = px(8.0);
pub(crate) const SPACE_M: Pixels = px(12.0);
pub(crate) const SPACE_L: Pixels = px(16.0);
pub(crate) const SPACE_XL: Pixels = px(24.0);
pub(crate) const SPACE_XXL: Pixels = px(32.0);

pub(crate) const TINY: Pixels = px(11.0);
pub(crate) const SMALL: Pixels = px(12.0);
pub(crate) const BODY: Pixels = px(13.5);
pub(crate) const TITLE: Pixels = px(16.0);
pub(crate) const SIDE_TITLE: Pixels = px(18.0);
pub(crate) const FIGURE: Pixels = px(19.0);
pub(crate) const LARGE: Pixels = px(24.0);
pub(crate) const BRAND: Pixels = px(30.0);
pub(crate) const MONO: &str = "Consolas";

pub(crate) const DISABLED: f32 = 0.4;
pub(crate) const PRESSED: f32 = 0.7;

pub(crate) fn apply(dark: bool, cx: &mut App) {
    let c = if dark { self::dark() } else { light() };
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.font_size = BODY;
        theme.mono_font_family = MONO.into();
        theme.radius = RADIUS_SMALL;
        theme.radius_lg = RADIUS_LARGE;
        let t = &mut theme.colors;
        t.background = c.window;
        t.foreground = c.text;
        t.border = nothing();
        t.button = c.raised;
        t.button_hover = c.raised_hover;
        t.button_active = c.raised_hover;
        t.button_foreground = c.text;
        t.muted = c.raised;
        t.muted_foreground = c.text_dim;
        t.accent = c.raised_hover;
        t.accent_foreground = c.text;
        t.primary = c.accent;
        t.primary_hover = c.accent_hover;
        t.primary_active = c.accent;
        t.primary_foreground = c.on_accent;
        t.button_primary = c.accent;
        t.button_primary_hover = c.accent_hover;
        t.button_primary_active = c.accent;
        t.button_primary_foreground = c.on_accent;
        t.secondary = c.raised;
        t.secondary_hover = c.raised_hover;
        t.secondary_active = c.raised_hover;
        t.secondary_foreground = c.text;
        t.button_secondary = c.raised;
        t.button_secondary_hover = c.raised_hover;
        t.button_secondary_active = c.raised_hover;
        t.button_secondary_foreground = c.text;
        t.danger = c.bad_fill;
        t.danger_hover = c.bad;
        t.danger_active = c.bad_fill;
        t.danger_foreground = c.on_accent;
        t.button_danger = c.bad_fill;
        t.button_danger_hover = c.bad;
        t.button_danger_active = c.bad_fill;
        t.button_danger_foreground = c.on_accent;
        t.success = c.good_fill;
        t.success_foreground = c.on_accent;
        t.warning = c.warn;
        t.input = nothing();
        t.ring = c.accent;
        t.caret = c.text;
        t.selection = c.accent.opacity(0.3);
        t.link = c.link;
        t.link_hover = c.link;
        t.link_active = c.link;
        t.popover = c.menu;
        t.popover_foreground = c.text;
        t.list = c.surface;
        t.list_hover = c.raised_hover;
        t.list_active = c.raised;
        t.sidebar = c.surface;
        t.sidebar_foreground = c.text;
        t.sidebar_border = c.line;
        t.scrollbar = nothing();
        t.scrollbar_thumb = c.scroll_thumb;
        t.scrollbar_thumb_hover = c.scroll_thumb_hover;
        t.slider_bar = c.accent;
        t.slider_thumb = c.knob;
        t.switch = c.edge;
        t.switch_thumb = c.knob;
        t.title_bar = c.window;
        t.title_bar_border = nothing();
        t.overlay = c.scrim;
        t.window_border = c.line;
    });
    cx.set_global(Look { c });
    cx.refresh_windows();
}
