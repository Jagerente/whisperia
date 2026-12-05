use gpui_kit::{
    component::input::{Input, InputState},
    prelude::*,
    App, Entity, Focusable, Window,
};

use crate::gui::theme::Themed;

pub(crate) trait Field: Styled + Sized {
    fn field_look(self, focused: bool, wrong: bool, cx: &App) -> Self {
        let c = cx.c();
        self.bg(if focused { c.raised_hover } else { c.raised })
            .border_1()
            .border_color(if wrong {
                c.bad
            } else {
                gpui_kit::transparent_black()
            })
    }
}

impl<S: Styled> Field for S {}

pub(crate) fn field(state: &Entity<InputState>, wrong: bool, window: &Window, cx: &App) -> Input {
    let focused = state.focus_handle(cx).is_focused(window);
    Input::new(state)
        .bordered(false)
        .field_look(focused, wrong, cx)
}
