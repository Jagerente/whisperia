use gpui_kit::{point, prelude::*, px, App, BoxShadow, Pixels};

use crate::gui::theme::Themed;

const WIDTH: Pixels = px(3.0);
const STRENGTH: f32 = 0.5;

pub(crate) fn ring<S: Styled>(focused: S, cx: &App) -> S {
    focused.shadow(vec![BoxShadow {
        color: cx.c().accent.opacity(STRENGTH),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: WIDTH,
        inset: false,
    }])
}

pub(crate) fn lit<S: Styled>(focused: S, cx: &App) -> S {
    ring(focused.bg(cx.c().raised_hover), cx)
}
