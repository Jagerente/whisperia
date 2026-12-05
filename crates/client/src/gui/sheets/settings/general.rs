use gpui_kit::{
    accesskit::Toggled, base::Button as Pressable, div, prelude::*, rgb, App, Div, Entity,
    FontWeight, Pixels, Role,
};

use super::parts::{section, setting};
use crate::{
    config::Appearance,
    gui::{
        theme::{self, Colours, Themed},
        widgets::{caption, lit, switch, text},
        Act, Front,
    },
};

const SKETCH: (Pixels, Pixels) = (gpui_kit::px(112.0), gpui_kit::px(70.0));
const SKETCH_SIDE: Pixels = gpui_kit::px(38.0);
const SKETCH_FACES: [u32; 2] = [0x5bb8c4, 0x8a6ad0];
const SKETCH_NAMES: [f32; 2] = [16.0, 12.0];
const SKETCH_WORDS: [f32; 3] = [20.0, 44.0, 30.0];
const FRAME: Pixels = gpui_kit::px(2.0);
const CARDS: [(Appearance, &str); 3] = [
    (Appearance::System, "Like Windows"),
    (Appearance::Light, "Light"),
    (Appearance::Dark, "Dark"),
];

fn stroke(x: f32, y: f32, width: f32) -> Div {
    div()
        .absolute()
        .left(gpui_kit::px(x))
        .top(gpui_kit::px(y))
        .w(gpui_kit::px(width))
        .h(gpui_kit::px(3.0))
        .rounded_full()
}

fn sketch(colours: &Colours, accent: gpui_kit::Hsla) -> Div {
    let faces = SKETCH_FACES.into_iter().enumerate().map(|(at, face)| {
        div()
            .absolute()
            .left(gpui_kit::px(6.0))
            .top(gpui_kit::px(8.0 + at as f32 * 12.0))
            .size(gpui_kit::px(8.0))
            .rounded_full()
            .bg(rgb(face))
    });
    let names = SKETCH_NAMES
        .into_iter()
        .enumerate()
        .map(|(at, width)| stroke(17.0, 10.5 + at as f32 * 12.0, width).bg(colours.sketch_line));
    let words = SKETCH_WORDS.into_iter().enumerate().map(|(at, width)| {
        stroke(46.0, 12.0 + at as f32 * 8.0, width).bg(if at == 0 {
            accent
        } else {
            colours.sketch_line
        })
    });
    div()
        .absolute()
        .top_0()
        .w(SKETCH.0)
        .h(SKETCH.1)
        .rounded(theme::RADIUS_SMALL)
        .bg(colours.window)
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(SKETCH_SIDE)
                .rounded_l(theme::RADIUS_SMALL)
                .bg(colours.surface),
        )
        .children(faces)
        .children(names)
        .children(words)
        .child(
            div()
                .absolute()
                .left(gpui_kit::px(44.0))
                .top(gpui_kit::px(55.0))
                .w(gpui_kit::px(60.0))
                .h(gpui_kit::px(8.0))
                .rounded(gpui_kit::px(3.0))
                .bg(colours.raised),
        )
}

fn miniature(appearance: Appearance, cx: &App) -> Div {
    let c = *cx.c();
    let (light, dark) = (theme::light(), theme::dark());
    let half = SKETCH.0 / 2.0;
    div()
        .relative()
        .w(SKETCH.0)
        .h(SKETCH.1)
        .rounded(theme::RADIUS_SMALL)
        .shadow_sm()
        .overflow_hidden()
        .map(|picture| match appearance {
            Appearance::Light => picture.child(sketch(&light, c.accent).left_0()),
            Appearance::Dark => picture.child(sketch(&dark, c.accent).left_0()),
            Appearance::System => picture.child(sketch(&light, c.accent).left_0()).child(
                div()
                    .absolute()
                    .left(half)
                    .top_0()
                    .w(half)
                    .h(SKETCH.1)
                    .overflow_hidden()
                    .child(sketch(&dark, c.accent).left(-half)),
            ),
        })
}

fn card(
    front: &Entity<Front>,
    appearance: Appearance,
    name: &'static str,
    cx: &App,
) -> impl IntoElement {
    let c = *cx.c();
    let chosen = front.read(cx).core.config.appearance == appearance;
    let front = front.clone();
    Pressable::new(name)
        .role(Role::RadioButton)
        .accessibility_label(format!("Appearance: {name}"))
        .aria_toggled(if chosen {
            Toggled::True
        } else {
            Toggled::False
        })
        .flex_col()
        .flex_none()
        .gap(theme::SPACE_S)
        .rounded(theme::RADIUS)
        .focus_visible(|card| lit(card, cx))
        .on_click(move |_, _, cx| front.act(cx, |front| front.core.set_appearance(appearance)))
        .child(
            div()
                .p(FRAME)
                .rounded(theme::RADIUS)
                .border(FRAME)
                .border_color(match chosen {
                    true => c.accent,
                    false => gpui_kit::transparent_black(),
                })
                .child(miniature(appearance, cx)),
        )
        .child(
            text(name, cx)
                .text_size(theme::SMALL)
                .font_weight(if chosen {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                }),
        )
}

pub(super) fn general(front: &Entity<Front>, cx: &App) -> impl IntoElement {
    let c = *cx.c();
    let core = &front.read(cx).core;
    let stays = core.config.close_to_tray;
    let closing = match core.has_tray() {
        true => {
            let front = front.clone();
            setting("Minimize Whisperia to the system tray")
                .remark(
                    "Clicking X minimizes Whisperia instead of closing it completely.",
                    c.text_dim,
                )
                .control(
                    switch(
                        "close-to-tray",
                        stays,
                        "Minimize Whisperia to the system tray",
                    )
                    .on_change(move |on, cx| {
                        front.act(cx, |front| front.core.set_close_to_tray(on))
                    }),
                )
                .into_any_element()
        }
        false => caption(
            "Clicking X quits Whisperia: the system tray icon did not start on this PC.",
            cx,
        )
        .into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .gap(theme::SPACE_XL)
        .child(
            section("Appearance", cx).child(
                div()
                    .id("appearance")
                    .role(Role::RadioGroup)
                    .aria_label("Appearance")
                    .flex()
                    .flex_wrap()
                    .gap(theme::SPACE_M)
                    .children(
                        CARDS
                            .into_iter()
                            .map(|(appearance, name)| card(front, appearance, name, cx)),
                    ),
            ),
        )
        .child(section("Window", cx).child(closing))
}
