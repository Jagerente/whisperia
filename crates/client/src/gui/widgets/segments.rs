use std::rc::Rc;

use gpui_kit::{
    accesskit::Toggled, base::Button as Pressable, div, prelude::*, App, ElementId, FontWeight,
    Role, SharedString, Stateful,
};

use super::{lit, ring};
use crate::gui::theme::{self, Themed};

pub(crate) fn segments(
    id: impl Into<ElementId>,
    group: impl Into<SharedString>,
    words: impl IntoIterator<Item = impl Into<SharedString>>,
    chosen: Option<usize>,
    picked: impl Fn(usize, &mut App) + 'static,
    cx: &App,
) -> Stateful<gpui_kit::Div> {
    let c = *cx.c();
    let group = group.into();
    let picked = Rc::new(picked);
    div()
        .id(id)
        .role(Role::RadioGroup)
        .aria_label(group.clone())
        .flex()
        .flex_none()
        .h(theme::CONTROL_SMALL)
        .p(theme::SPACE_XXS)
        .gap(theme::SPACE_XXS)
        .rounded(theme::RADIUS_SMALL)
        .bg(c.raised)
        .children(words.into_iter().enumerate().map(|(at, word)| {
            let word = word.into();
            let on = chosen == Some(at);
            let picked = picked.clone();
            Pressable::new(at)
                .role(Role::RadioButton)
                .accessibility_label(format!("{group}: {word}"))
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .h_full()
                .flex()
                .items_center()
                .px(theme::SPACE_M)
                .rounded(theme::RADIUS_SMALL - theme::SPACE_XXS)
                .text_size(theme::SMALL)
                .font_weight(FontWeight::MEDIUM)
                .map(|segment| match on {
                    true => segment
                        .bg(c.segment)
                        .shadow_sm()
                        .text_color(c.text)
                        .focus_visible(|segment| ring(segment, cx)),
                    false => segment
                        .text_color(c.text_dim)
                        .hover(|segment| segment.bg(c.raised_hover).text_color(c.text))
                        .focus_visible(|segment| lit(segment, cx)),
                })
                .on_click(move |_, _, cx| picked(at, cx))
                .child(word)
        }))
}
