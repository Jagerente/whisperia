use gpui_kit::{App, FocusHandle, Window};

#[derive(Clone)]
pub(crate) struct Borrowed {
    pub focus: FocusHandle,
    from: Option<FocusHandle>,
}

impl Borrowed {
    pub(crate) fn take(window: &mut Window, cx: &mut App) -> Self {
        let focus = cx.focus_handle();
        let from = window.focused(cx);
        window.focus(&focus, cx);
        Self { focus, from }
    }

    pub(crate) fn give_back(&self, window: &mut Window, cx: &mut App) {
        if let Some(from) = &self.from {
            window.focus(from, cx);
        }
    }
}
