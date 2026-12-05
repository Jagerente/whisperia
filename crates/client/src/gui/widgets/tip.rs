use gpui_kit::{
    deferred, div, prelude::*, px, App, Div, ElementId, FontWeight, Interactivity, MouseButton,
    Pixels, SharedString, Stateful, Window,
};

use super::text;
use crate::gui::theme::{self, Themed};

const PLATE: Pixels = px(26.0);
const GAP: Pixels = px(6.0);
const KEYS_FADE: f32 = 0.65;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Above,
    Below,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Along {
    Start,
    Middle,
    End,
}

pub(crate) struct Tip {
    says: SharedString,
    keys: Option<SharedString>,
    side: Side,
    along: Along,
}

pub(crate) fn tip(says: impl Into<SharedString>) -> Tip {
    Tip {
        says: says.into(),
        keys: None,
        side: Side::Above,
        along: Along::Middle,
    }
}

impl Tip {
    pub(crate) fn keys(mut self, keys: String) -> Self {
        self.keys = Some(keys).filter(|keys| !keys.is_empty()).map(Into::into);
        self
    }

    pub(crate) fn below(mut self) -> Self {
        self.side = Side::Below;
        self
    }

    pub(crate) fn at_the_start(mut self) -> Self {
        self.along = Along::Start;
        self
    }

    pub(crate) fn at_the_end(mut self) -> Self {
        self.along = Along::End;
        self
    }

    pub(crate) fn over(self, id: impl Into<ElementId>, pointed_at: impl IntoElement) -> Tipped {
        let id = id.into();
        Tipped {
            base: div()
                .id(id.clone())
                .relative()
                .flex_none()
                .child(pointed_at),
            id,
            tip: self,
        }
    }
}

#[derive(IntoElement)]
pub(crate) struct Tipped {
    base: Stateful<Div>,
    id: ElementId,
    tip: Tip,
}

impl InteractiveElement for Tipped {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl RenderOnce for Tipped {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.c();
        let Tip {
            says,
            keys,
            side,
            along,
        } = self.tip;
        let pointing = window.use_keyed_state(self.id, cx, |_, _| false);
        let pressed = pointing.clone();
        let shown = *pointing.read(cx);
        let plate = div()
            .flex_none()
            .h(PLATE)
            .px(theme::SPACE_S)
            .flex()
            .items_center()
            .gap(theme::SPACE_S)
            .rounded(theme::RADIUS_SMALL)
            .bg(c.toast)
            .shadow_md()
            .whitespace_nowrap()
            .child(
                text(says, cx)
                    .text_size(theme::SMALL)
                    .text_color(c.on_accent)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .children(keys.map(|keys| {
                text(keys, cx)
                    .text_size(theme::SMALL)
                    .text_color(c.on_accent.opacity(KEYS_FADE))
            }));
        let line = div()
            .absolute()
            .left_0()
            .right_0()
            .flex()
            .map(|line| match along {
                Along::Start => line.justify_start(),
                Along::Middle => line.justify_center(),
                Along::End => line.justify_end(),
            })
            .map(|line| match side {
                Side::Above => line.bottom_full().mb(GAP),
                Side::Below => line.top_full().mt(GAP),
            })
            .child(plate);
        self.base
            .on_hover(move |over, _, cx| {
                pointing.update(cx, |pointing, cx| {
                    *pointing = *over;
                    cx.notify();
                });
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                pressed.update(cx, |pointing, cx| {
                    *pointing = false;
                    cx.notify();
                });
            })
            .when(shown, |tipped| tipped.child(deferred(line)))
    }
}
