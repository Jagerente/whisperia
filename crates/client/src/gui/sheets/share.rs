use std::{collections::HashMap, sync::Arc};

use gpui_kit::{
    base::Button as Pressable,
    component::{
        button::{Button, ButtonVariants},
        scroll::ScrollableElement,
        Disableable,
    },
    div, img,
    prelude::*,
    px, AnyElement, App, ClickEvent, Context, Entity, FocusHandle, FontWeight, KeyboardButton,
    ObjectFit, Pixels, RenderImage, Role, SharedString, Subscription, Window,
};

use crate::{
    app::{Choosing, Offered},
    config::{ShareConfig, SHARE_FRAME_RATES, SHARE_RESOLUTIONS},
    gui::{
        assets::Icon,
        theme::{self, Themed},
        widgets::{caption, heading, icon, picture, segments, sheet},
        Act, Front,
    },
    screen::{Preview, SourceKind},
};

const TABS: [(SourceKind, &str); 2] = [
    (SourceKind::Screen, "Screens"),
    (SourceKind::Window, "Windows"),
];
const SCREENS_ACROSS: u16 = 2;
const WINDOWS_ACROSS: u16 = 3;
const PICTURE_SHAPE: f32 = 16.0 / 9.0;
const CARD_EDGE: Pixels = px(2.0);
const CARD_INSET: Pixels = px(6.0);
const PROGRAM_ICON: Pixels = px(20.0);
const EMPTY_MARK: Pixels = px(32.0);
const LIST_AT_LEAST: Pixels = px(150.0);

#[derive(Default)]
struct Pictured {
    counted: u32,
    preview: Option<Arc<RenderImage>>,
    icon: Option<Arc<RenderImage>>,
}

pub(crate) struct ShareSheet {
    front: Entity<Front>,
    focus: FocusHandle,
    pictured: HashMap<i32, Pictured>,
    _focus_kept: Subscription,
}

struct Card {
    id: i32,
    label: SharedString,
    detail: SharedString,
    minimized: bool,
    chosen: bool,
    preview: Option<Arc<RenderImage>>,
    icon: Option<Arc<RenderImage>>,
}

struct Asked {
    changing: bool,
    tab: SourceKind,
    listing: bool,
    chosen: Option<i32>,
    cards: Vec<Card>,
    quality: ShareConfig,
}

fn drawn(preview: &Preview) -> Option<Arc<RenderImage>> {
    picture(preview.width, preview.height, &preview.rgba)
}

fn in_sight(choosing: &Choosing) -> impl Iterator<Item = &Offered> {
    choosing.offered(choosing.tab())
}

impl ShareSheet {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        cx.on_release(|sheet, cx| {
            for pictured in std::mem::take(&mut sheet.pictured).into_values() {
                for picture in [pictured.preview, pictured.icon].into_iter().flatten() {
                    cx.drop_image(picture, None);
                }
            }
        })
        .detach();
        let focus_kept =
            cx.on_focus_lost(window, |sheet, window, cx| window.focus(&sheet.focus, cx));
        Self {
            front,
            focus,
            pictured: HashMap::new(),
            _focus_kept: focus_kept,
        }
    }

    fn choosing<'a>(&self, cx: &'a App) -> Option<&'a Choosing> {
        self.front.read(cx).core.room()?.choosing.as_ref()
    }

    fn picture(&mut self, window: &mut Window, cx: &mut App) {
        let Some(choosing) = self.choosing(cx) else {
            return;
        };
        let mut let_go = Vec::new();
        self.pictured.retain(|id, pictured| {
            let offered = in_sight(choosing).any(|offered| offered.id == *id);
            if !offered {
                let_go.extend(pictured.preview.take());
                let_go.extend(pictured.icon.take());
            }
            offered
        });
        for offered in in_sight(choosing) {
            let pictured = self.pictured.entry(offered.id).or_default();
            if pictured.preview.is_none() || pictured.counted != offered.pictures {
                if let Some(preview) = offered.preview.as_ref().and_then(drawn) {
                    let_go.extend(pictured.preview.replace(preview));
                    pictured.counted = offered.pictures;
                }
            }
            if pictured.icon.is_none() {
                pictured.icon = offered.icon.as_ref().and_then(drawn);
            }
        }
        for picture in let_go {
            cx.drop_image(picture, Some(window));
        }
    }

    fn asked(&self, cx: &App) -> Option<Asked> {
        let core = &self.front.read(cx).core;
        let room = core.room()?;
        let choosing = room.choosing.as_ref()?;
        let chosen = choosing.chosen();
        let cards = in_sight(choosing)
            .map(|offered| {
                let pictured = self.pictured.get(&offered.id);
                Card {
                    id: offered.id,
                    label: offered.source.label.clone().into(),
                    detail: offered.source.detail.clone().into(),
                    minimized: offered.source.minimized,
                    chosen: chosen == Some(offered.id),
                    preview: pictured.and_then(|pictured| pictured.preview.clone()),
                    icon: pictured.and_then(|pictured| pictured.icon.clone()),
                }
            })
            .collect();
        Some(Asked {
            changing: room.share.is_some(),
            tab: choosing.tab(),
            listing: !choosing.is_complete(),
            chosen,
            cards,
            quality: core.config.share.clone(),
        })
    }

    fn card(&self, card: Card, windows: bool, cx: &App) -> AnyElement {
        let c = *cx.c();
        let front = self.front.clone();
        let id = card.id;
        let empty = if windows {
            Icon::AppWindow
        } else {
            Icon::Screen
        };
        let shown = match (card.minimized, card.preview) {
            (true, _) => div()
                .flex()
                .flex_col()
                .items_center()
                .gap(theme::SPACE_S)
                .p(theme::SPACE_S)
                .child(match card.icon.clone() {
                    Some(program) => img(program).size(EMPTY_MARK).into_any_element(),
                    None => icon(Icon::AppWindow, EMPTY_MARK, c.on_stage_faint).into_any_element(),
                })
                .child(
                    caption("Minimized. Sharing opens it.", cx)
                        .text_size(theme::TINY)
                        .text_color(c.on_stage_dim)
                        .text_center(),
                )
                .into_any_element(),
            (false, Some(preview)) => img(preview)
                .size_full()
                .rounded(theme::RADIUS_SMALL)
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            (false, None) => icon(empty, EMPTY_MARK, c.on_stage_faint).into_any_element(),
        };
        Pressable::new(("source", id as usize))
            .role(Role::ListBoxOption)
            .accessibility_label(card.label.clone())
            .aria_selected(card.chosen)
            .min_w_0()
            .flex_col()
            .justify_start()
            .gap(theme::SPACE_S)
            .p(CARD_INSET)
            .rounded(theme::RADIUS)
            .border(CARD_EDGE)
            .line_height(gpui_kit::relative(1.3))
            .map(|source| match card.chosen {
                true => source.border_color(c.accent).bg(c.raised),
                false => source
                    .border_color(gpui_kit::transparent_black())
                    .hover(|source| source.bg(c.raised)),
            })
            .on_click(move |click, _, cx| {
                let at_once = match click {
                    ClickEvent::Keyboard(key) => key.button == KeyboardButton::Enter,
                    pointed => pointed.click_count() == 2,
                };
                front.act(cx, |front| match at_once {
                    true => front.core.share_source(id),
                    false => front.core.pick_source(id),
                });
            })
            .child(
                div()
                    .w_full()
                    .aspect_ratio(PICTURE_SHAPE)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_SMALL)
                    .bg(c.stage)
                    .overflow_hidden()
                    .child(shown),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_S)
                    .px(theme::SPACE_XS)
                    .pb(theme::SPACE_XXS)
                    .children(
                        card.icon
                            .map(|program| img(program).size(PROGRAM_ICON).flex_none()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(theme::SPACE_XXS)
                            .child(
                                div()
                                    .text_size(theme::SMALL)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c.text)
                                    .truncate()
                                    .child(card.label),
                            )
                            .child(caption(card.detail, cx).text_size(theme::TINY).truncate()),
                    ),
            )
            .into_any_element()
    }

    fn choice(
        &self,
        title: &'static str,
        names: Vec<String>,
        chosen: Option<usize>,
        picked: impl Fn(&mut Front, usize) + 'static,
        cx: &App,
    ) -> AnyElement {
        let front = self.front.clone();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(theme::SPACE_S)
            .child(heading(title, cx))
            .child(segments(
                title,
                title,
                names,
                chosen,
                move |at, cx| front.act(cx, |front| picked(front, at)),
                cx,
            ))
            .into_any_element()
    }
}

fn quality_of(front: &mut Front, lines: u32, fps: u32) {
    front.core.set_stream_quality(lines, fps);
}

impl Render for ShareSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.picture(window, cx);
        let Some(asked) = self.asked(cx) else {
            return div().into_any_element();
        };
        let c = *cx.c();
        let windows = asked.tab == SourceKind::Window;
        let chosen = asked.chosen;
        let quality = asked.quality;
        let shown = TABS.iter().position(|(kind, _)| *kind == asked.tab);
        let turning = self.front.clone();
        let closing = self.front.clone();
        let cancelling = self.front.clone();
        let confirming = self.front.clone();
        let sharing = self.front.clone();
        let nothing = asked.cards.is_empty();
        let says = match (asked.listing, nothing, windows) {
            (true, _, _) => Some("Finding screens and windows..."),
            (false, true, false) => Some("No screens found."),
            (false, true, true) => Some("No windows open. Open a program and it appears here."),
            (false, false, _) => None,
        };
        let sound = match (chosen.is_some(), windows) {
            (false, false) => "Choose a screen.",
            (false, true) => "Choose a window.",
            (true, false) => "With everything this PC plays, except the voices here.",
            (true, true) => "With the sound of this program.",
        };
        let cards: Vec<AnyElement> = asked
            .cards
            .into_iter()
            .map(|card| self.card(card, windows, cx))
            .collect();
        let (lines, fps) = (quality.max_height, quality.fps);
        let resolution = self.choice(
            "Resolution",
            SHARE_RESOLUTIONS
                .iter()
                .map(|lines| ShareConfig::resolution_name(*lines))
                .collect(),
            SHARE_RESOLUTIONS.iter().position(|preset| *preset == lines),
            move |front, at| quality_of(front, SHARE_RESOLUTIONS[at], fps),
            cx,
        );
        let frame_rate = self.choice(
            "Frames per second",
            SHARE_FRAME_RATES.iter().map(u32::to_string).collect(),
            SHARE_FRAME_RATES.iter().position(|preset| *preset == fps),
            move |front, at| quality_of(front, lines, SHARE_FRAME_RATES[at]),
            cx,
        );
        sheet(
            if asked.changing {
                "Change what you share"
            } else {
                "Share your screen"
            },
            &self.focus,
        )
        .width(theme::SHEET_WIDE)
        .on_close(move |_, cx| closing.act(cx, |front| front.core.cancel_choosing()))
        .on_confirm(move |_, cx| {
            if let Some(id) = chosen {
                confirming.act(cx, |front| front.core.share_source(id));
            }
        })
        .child(div().flex().justify_center().child(segments(
            "what-to-share",
            "What to share",
            TABS.map(|(_, name)| name),
            shown,
            move |at, cx| {
                let (kind, _) = TABS[at];
                turning.act(cx, |front| front.core.show_share_tab(kind));
            },
            cx,
        )))
        .child(
            div()
                .id("sources")
                .min_h(LIST_AT_LEAST)
                .flex()
                .flex_col()
                .gap(theme::SPACE_S)
                .child(
                    div()
                        .id("offered")
                        .role(Role::ListBox)
                        .aria_label(if windows { "Windows" } else { "Screens" })
                        .grid()
                        .grid_cols(if windows {
                            WINDOWS_ACROSS
                        } else {
                            SCREENS_ACROSS
                        })
                        .gap(theme::SPACE_S)
                        .children(cards),
                )
                .children(says.map(|says| caption(says, cx)))
                .overflow_y_scrollbar(),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_x(theme::SPACE_XL)
                .gap_y(theme::SPACE_M)
                .child(resolution)
                .child(frame_rate),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::SPACE_S)
                .child(caption(sound, cx).flex_1().min_w_0().text_color(c.text_dim))
                .child(
                    Button::new("cancel-sharing")
                        .ghost()
                        .label("Cancel")
                        .on_click(move |_, _, cx| {
                            cancelling.act(cx, |front| front.core.cancel_choosing());
                        }),
                )
                .child(
                    Button::new("share")
                        .primary()
                        .label(if asked.changing { "Apply" } else { "Share" })
                        .disabled(chosen.is_none())
                        .on_click(move |_, _, cx| {
                            if let Some(id) = chosen {
                                sharing.act(cx, |front| front.core.share_source(id));
                            }
                        }),
                ),
        )
        .into_any_element()
    }
}
