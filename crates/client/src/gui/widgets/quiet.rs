use gpui_kit::{base::Button as Pressable, prelude::*, App, ElementId, Hsla, Pixels};

use super::lit;
use crate::gui::theme;

pub(crate) const QUIET_INSET: Pixels = theme::SPACE_S;

pub(crate) fn quiet_button(id: impl Into<ElementId>, hover: Hsla, cx: &App) -> Pressable {
    Pressable::new(id)
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::SPACE_XS)
        .h(theme::CONTROL_COMPACT)
        .px(QUIET_INSET)
        .rounded(theme::RADIUS_SMALL)
        .hover(move |button| button.bg(hover))
        .active(|button| button.opacity(theme::PRESSED))
        .focus_visible(|button| lit(button, cx))
}
