use gpui_kit::{
    base::{Button as Pressable, TestSupportExt},
    component::button::Button,
    div,
    prelude::*,
    px, AnyElement, App, Entity, FontWeight, Pixels, Role, SharedString,
};
use whisperia_proto::PeerId;

use super::plate;
use crate::gui::{
    assets::Icon,
    theme::{self, Themed},
    widgets::{avatar, caption, heading, icon, text},
    words::Face,
    Act, Front,
};

const CARD: (Pixels, Pixels) = (px(420.0), px(300.0));
const POSTER_FACE: Pixels = px(64.0);
const MARK: Pixels = px(48.0);
const WATCH: Pixels = px(36.0);
const SHELF_CARD: (Pixels, Pixels) = (px(168.0), px(56.0));
const SHELF_FACE: Pixels = px(32.0);

pub(super) enum Tile {
    Offered {
        sharer: PeerId,
        face: Face,
        minimized: bool,
    },
    Ended {
        face: Face,
    },
    Mine {
        label: String,
        sent: String,
        minimized: bool,
    },
}

fn watch_label(face: &Face) -> String {
    format!("Watch what {} shows", face.name)
}

fn watch(front: &Entity<Front>, sharer: PeerId) -> impl Fn(&mut App) {
    let front = front.clone();
    move |cx| front.act(cx, |front| front.core.toggle_watch(sharer))
}

fn card() -> gpui_kit::Div {
    div()
        .w(CARD.0)
        .max_w_full()
        .h(CARD.1)
        .max_h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(theme::SPACE_M)
        .p(theme::SPACE_L)
        .rounded(theme::RADIUS_LARGE)
        .overflow_hidden()
}

fn said_on_stage(said: impl Into<SharedString>, cx: &App) -> crate::gui::widgets::Said {
    text(said, cx)
        .text_color(cx.c().on_stage)
        .text_center()
        .max_w_full()
}

fn poster(
    front: &Entity<Front>,
    sharer: PeerId,
    face: &Face,
    minimized: bool,
    cx: &App,
) -> AnyElement {
    let c = *cx.c();
    let watch = watch(front, sharer);
    Pressable::new(("poster", sharer as usize))
        .accessibility_label(watch_label(face))
        .w(CARD.0)
        .max_w_full()
        .h(CARD.1)
        .max_h_full()
        .flex()
        .flex_col()
        .gap(theme::SPACE_M)
        .p(theme::SPACE_L)
        .rounded(theme::RADIUS_LARGE)
        .bg(c.stage_card)
        .overflow_hidden()
        .line_height(gpui_kit::relative(1.3))
        .hover(|card| card.bg(c.stage_card_lit))
        .on_click(move |_, _, cx| watch(cx))
        .child(avatar(face, POSTER_FACE, false, cx))
        .child(
            div()
                .max_w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(theme::SPACE_XS)
                .child(said_on_stage(
                    format!("{} is sharing their screen", face.name),
                    cx,
                ))
                .when(minimized, |words| {
                    words.child(
                        caption("The window is minimized right now", cx)
                            .text_color(c.on_stage_dim)
                            .text_center(),
                    )
                }),
        )
        .child(
            div()
                .h(WATCH)
                .flex()
                .flex_none()
                .items_center()
                .gap(theme::SPACE_S)
                .pl(theme::SPACE_M)
                .pr(theme::SPACE_L)
                .rounded(theme::RADIUS)
                .bg(c.accent)
                .text_color(c.on_accent)
                .font_weight(FontWeight::MEDIUM)
                .child(icon(Icon::Play, theme::ICON_SMALL, c.on_accent))
                .child("Watch"),
        )
        .into_any_element()
}

fn my_share(
    front: &Entity<Front>,
    label: &str,
    sent: &str,
    minimized: bool,
    cx: &App,
) -> AnyElement {
    let c = *cx.c();
    let changing = front.clone();
    let stopping = front.clone();
    card()
        .bg(c.stage_card)
        .child(
            div()
                .size(MARK)
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(c.good_fill)
                .child(icon(Icon::Screen, theme::ICON_TOOL, c.on_accent)),
        )
        .child(
            div()
                .max_w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(theme::SPACE_XS)
                .child(
                    heading(format!("You are sharing {label}"), cx)
                        .text_color(c.on_stage)
                        .text_center()
                        .max_w_full()
                        .truncate(),
                )
                .child(
                    caption(sent.to_owned(), cx)
                        .text_color(c.on_stage_dim)
                        .text_center(),
                )
                .when(minimized, |words| {
                    words.child(
                        caption(
                            "The window is minimized: the others see its last picture until you open it.",
                            cx,
                        )
                        .text_color(c.on_stage)
                        .text_center()
                        .pt(theme::SPACE_XS),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .gap(theme::SPACE_S)
                .child(
                    worded("change-share", "Change", cx)
                        .accessibility_label("Change what is shared")
                        .on_click(move |_, _, cx| {
                            changing.act(cx, |front| front.core.change_share());
                        }),
                )
                .child(
                    worded("stop-share", "Stop sharing", cx).on_click(move |_, _, cx| {
                        stopping.act(cx, |front| front.core.toggle_share());
                    }),
                ),
        )
        .into_any_element()
}

fn worded(id: &'static str, says: &'static str, cx: &App) -> Button {
    let c = cx.c();
    plate(Button::new(id), c.stage_button, cx)
        .h(theme::CONTROL)
        .px(theme::SPACE_L)
        .label(says)
}

fn gone(face: &Face, cx: &App) -> AnyElement {
    said_on_stage(format!("{} stopped sharing", face.name), cx)
        .text_color(cx.c().on_stage_faint)
        .into_any_element()
}

pub(super) fn large(front: &Entity<Front>, tile: &Tile, cx: &App) -> AnyElement {
    match tile {
        Tile::Offered {
            sharer,
            face,
            minimized,
        } => poster(front, *sharer, face, *minimized, cx),
        Tile::Ended { face } => gone(face, cx),
        Tile::Mine {
            label,
            sent,
            minimized,
        } => my_share(front, label, sent, *minimized, cx),
    }
}

fn shelf_words(title: SharedString, under: SharedString, offered: bool, cx: &App) -> gpui_kit::Div {
    let c = cx.c();
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(theme::SPACE_XXS)
        .line_height(gpui_kit::relative(1.25))
        .child(
            div()
                .text_size(theme::SMALL)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c.on_stage)
                .truncate()
                .child(title),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::SPACE_XXS)
                .min_w_0()
                .text_size(theme::TINY)
                .text_color(c.on_stage_dim)
                .when(offered, |row| {
                    row.child(icon(Icon::Play, theme::ICON_MARK, c.on_stage_dim))
                })
                .child(div().min_w_0().truncate().child(under)),
        )
}

fn shelf_card(cx: &App) -> gpui_kit::Div {
    div()
        .w(SHELF_CARD.0)
        .h(SHELF_CARD.1)
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::SPACE_S)
        .pl(theme::SPACE_S)
        .pr(theme::SPACE_M)
        .rounded(theme::RADIUS)
        .bg(cx.c().stage_card)
}

pub(super) fn small(front: &Entity<Front>, at: usize, tile: &Tile, cx: &App) -> AnyElement {
    let c = *cx.c();
    match tile {
        Tile::Offered { sharer, face, .. } => {
            let watch = watch(front, *sharer);
            Pressable::new(("offer", *sharer as usize))
                .accessibility_label(watch_label(face))
                .w(SHELF_CARD.0)
                .h(SHELF_CARD.1)
                .flex_none()
                .justify_start()
                .gap(theme::SPACE_S)
                .pl(theme::SPACE_S)
                .pr(theme::SPACE_M)
                .rounded(theme::RADIUS)
                .bg(c.stage_card)
                .hover(|card| card.bg(c.stage_card_lit))
                .on_click(move |_, _, cx| watch(cx))
                .child(avatar(face, SHELF_FACE, false, cx))
                .child(shelf_words(face.name.clone(), "Watch".into(), true, cx))
                .into_any_element()
        }
        Tile::Ended { face } => {
            let says = format!("{} stopped sharing", face.name);
            shelf_card(cx)
                .id(("ended", at))
                .role(Role::Label)
                .aria_label(says)
                .test_support()
                .child(avatar(face, SHELF_FACE, false, cx).opacity(theme::DISABLED))
                .child(shelf_words(
                    face.name.clone(),
                    "stopped sharing".into(),
                    false,
                    cx,
                ))
                .into_any_element()
        }
        Tile::Mine { label, .. } => shelf_card(cx)
            .id("mine")
            .role(Role::Label)
            .aria_label(format!("You are sharing {label}"))
            .test_support()
            .child(
                div()
                    .size(SHELF_FACE)
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(c.good_fill)
                    .child(icon(Icon::Screen, theme::ICON_SMALL, c.on_accent)),
            )
            .child(shelf_words(
                "You are sharing".into(),
                SharedString::from(label.clone()),
                false,
                cx,
            ))
            .into_any_element(),
    }
}
