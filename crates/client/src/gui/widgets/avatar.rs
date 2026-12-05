use gpui_kit::{base::TestTextExt, div, prelude::*, App, Div, FontWeight, Pixels};

use crate::gui::{
    theme::{self, Themed},
    words::Face,
};

const RING: Pixels = gpui_kit::px(2.0);
const GAP: Pixels = gpui_kit::px(4.0);

pub(crate) fn avatar(face: &Face, size: Pixels, talking: bool, cx: &App) -> Div {
    let c = cx.c();
    let worn = !face.animal.is_empty();
    let shown = if worn {
        gpui_kit::SharedString::new_static(face.animal)
    } else {
        face.initial.clone()
    };
    let ring = if talking {
        c.good
    } else {
        gpui_kit::transparent_black()
    };
    let (fill, ink) = if worn {
        (c.raised, c.text)
    } else {
        (theme::avatar(face.tint), c.on_accent)
    };
    div()
        .size(size)
        .flex_none()
        .rounded_full()
        .border(RING)
        .border_color(ring)
        .p(GAP - RING)
        .child(
            div()
                .size_full()
                .rounded_full()
                .bg(fill)
                .flex()
                .items_center()
                .justify_center()
                .text_color(ink)
                .text_size(size * if worn { 0.5 } else { 0.34 })
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(size * 0.7)
                .child(shown.clone())
                .test_text(shown),
        )
}
