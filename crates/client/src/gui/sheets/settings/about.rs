use gpui_kit::{component::button::Button, div, prelude::*, App, Entity, FontWeight, Pixels};

use super::parts::link;
use crate::gui::{
    assets::Icon,
    theme::{self, Themed},
    widgets::{caption, icon, lead, text},
    Act, Front,
};

const MARK: Pixels = gpui_kit::px(72.0);
const LICENCE: &str = "https://www.gnu.org/licenses/gpl-3.0.html";
const LICENCE_SAID: &str = "Free software under the GNU GPL 3.0 or later, with no warranty";
const WINDOW_KIT: &str = "https://github.com/longbridge/gpui-kit";
const WINDOW_KIT_SAID: &str = "Built with GPUI by Zed Industries and GPUI Component";

pub(super) fn about(front: &Entity<Front>, cx: &App) -> impl IntoElement {
    let c = *cx.c();
    let source = front.clone();
    div()
        .min_h_full()
        .flex()
        .flex_col()
        .items_center()
        .child(div().flex_grow(1.0).flex_shrink_0().min_h(theme::SPACE_XL))
        .child(icon(Icon::Logo, MARK, c.accent))
        .child(
            text("Whisperia", cx)
                .pt(theme::SPACE_L)
                .text_size(theme::BRAND)
                .font_weight(FontWeight::BOLD),
        )
        .child(caption(
            format!("Version {}", env!("CARGO_PKG_VERSION")),
            cx,
        ))
        .child(
            lead(
                "Voice chat with screen sharing, on a server of your own.",
                cx,
            )
            .pt(theme::SPACE_M)
            .pb(theme::SPACE_XL),
        )
        .child(
            Button::new("source")
                .accessibility_label("Source code on GitHub")
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::SPACE_S)
                        .child(icon(Icon::Code, theme::ICON_SMALL, c.text_dim))
                        .child("Source code on GitHub"),
                )
                .on_click(move |_, _, cx| {
                    source.act(cx, |front| {
                        front.core.open_link(env!("CARGO_PKG_REPOSITORY"))
                    })
                }),
        )
        .child(div().flex_grow(1.0).flex_shrink_0().min_h(theme::SPACE_XXL))
        .child(fine_print(LICENCE_SAID, LICENCE, front, cx))
        .child(fine_print(WINDOW_KIT_SAID, WINDOW_KIT, front, cx))
}

fn fine_print(
    said: &'static str,
    url: &'static str,
    front: &Entity<Front>,
    cx: &App,
) -> impl IntoElement {
    link(said, url, front, cx).child(
        text(said, cx)
            .text_size(theme::TINY)
            .text_color(cx.c().text_faint),
    )
}
