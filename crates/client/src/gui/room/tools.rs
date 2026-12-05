use gpui_kit::{
    base::Button as Pressable, div, prelude::*, px, App, Div, Hsla, Pixels, SharedString, Window,
};

use crate::{
    app::link::Quality,
    gui::{
        assets::Icon,
        theme::{self, Themed},
        widgets::{icon, lit, ring, Tip, Tipped},
    },
};

const BARS: [f32; 3] = [0.5, 0.75, 1.0];
const BAR: f32 = 0.25;
const BAR_UNLIT: f32 = 0.22;
const TROUBLE_DOT: Pixels = px(8.0);
const TROUBLE_DOT_IN: Pixels = px(7.0);
const LEAVING_TINT: f32 = 0.14;

pub(crate) fn quality_colour(quality: Quality, cx: &App) -> Hsla {
    let c = cx.c();
    match quality {
        Quality::Good => c.good,
        Quality::Weak => c.warn,
        Quality::Poor => c.bad,
    }
}

pub(crate) fn signal(quality: Quality, size: Pixels, cx: &App) -> Div {
    let colour = quality_colour(quality, cx);
    let lit = match quality {
        Quality::Good => 3,
        Quality::Weak => 2,
        Quality::Poor => 1,
    };
    div()
        .size(size)
        .flex_none()
        .flex()
        .items_end()
        .justify_between()
        .children(BARS.iter().enumerate().map(|(at, tall)| {
            div()
                .w(size * BAR)
                .h(size * *tall)
                .rounded(px(1.0))
                .bg(colour)
                .when(at >= lit, |bar| bar.opacity(BAR_UNLIT))
        }))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lit {
    No,
    Closed,
    On,
}

pub(crate) struct Tool {
    pub id: &'static str,
    pub label: &'static str,
    pub tip: Tip,
    pub shape: Icon,
    pub lit: Lit,
    pub leaves: bool,
    pub troubled: bool,
}

pub(crate) fn tool(
    tool: Tool,
    pressed: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Tipped {
    let c = *cx.c();
    let (plate, drawn) = match tool.lit {
        Lit::Closed => (Some(c.bad_fill), c.on_accent),
        Lit::On => (Some(c.good_fill), c.on_accent),
        Lit::No => (None, c.text),
    };
    let group = SharedString::from(format!("{}-tool", tool.id));
    let button = Pressable::new(tool.id)
        .accessibility_label(tool.label)
        .group(group.clone())
        .relative()
        .size(theme::TOOL)
        .rounded(theme::RADIUS)
        .map(|button| match plate {
            Some(plate) => button.bg(plate).focus_visible(|button| ring(button, cx)),
            None if tool.leaves => button
                .hover(|button| button.bg(c.bad.opacity(LEAVING_TINT)))
                .focus_visible(|button| lit(button, cx)),
            None => button
                .hover(|button| button.bg(c.raised_hover))
                .focus_visible(|button| lit(button, cx)),
        })
        .active(|button| button.opacity(theme::PRESSED))
        .on_click(move |_, window, cx| pressed(window, cx))
        .child(
            icon(tool.shape, theme::ICON_TOOL, drawn).when(tool.leaves, |drawn| {
                drawn.group_hover(group, |drawn| drawn.text_color(c.bad))
            }),
        )
        .when(tool.troubled, |button| {
            button.child(
                div()
                    .absolute()
                    .top(TROUBLE_DOT_IN)
                    .right(TROUBLE_DOT_IN)
                    .size(TROUBLE_DOT)
                    .rounded_full()
                    .border_1()
                    .border_color(c.surface)
                    .bg(c.warn),
            )
        });
    tool.tip
        .over(SharedString::from(format!("{}-tip", tool.id)), button)
}
