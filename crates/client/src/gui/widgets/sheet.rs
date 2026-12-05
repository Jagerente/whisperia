use std::rc::Rc;

use gpui_kit::{
    base::{FocusTrapElement, TestSupportExt},
    component::{
        button::{Button, ButtonVariants},
        Sizable,
    },
    deferred, div,
    prelude::*,
    AnyElement, App, ClickEvent, FocusHandle, KeyDownEvent, MouseButton, Pixels, SharedString,
    Window,
};

use super::{icon, title};
use crate::gui::{
    assets::Icon,
    theme::{self, Themed},
};

type Asked = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct Sheet {
    title: SharedString,
    width: Pixels,
    focus: FocusHandle,
    closed: Option<Asked>,
    confirmed: Option<Asked>,
    children: Vec<AnyElement>,
}

pub(crate) fn sheet(title: impl Into<SharedString>, focus: &FocusHandle) -> Sheet {
    Sheet {
        title: title.into(),
        width: theme::SHEET_NARROW,
        focus: focus.clone(),
        closed: None,
        confirmed: None,
        children: Vec::new(),
    }
}

impl Sheet {
    pub(crate) fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub(crate) fn on_close(mut self, closed: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.closed = Some(Rc::new(closed));
        self
    }

    pub(crate) fn on_confirm(
        mut self,
        confirmed: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.confirmed = Some(Rc::new(confirmed));
        self
    }
}

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sheet {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.c();
        let closed = self.closed.clone();
        let on_scrim = self.closed.clone();
        let on_escape = self.closed.clone();
        let on_enter = self.confirmed.clone();
        let own = self.focus.clone();
        let taken_back = self.focus.clone();
        let card = div()
            .id("sheet-card")
            .w(self.width)
            .max_w_full()
            .max_h_full()
            .flex()
            .flex_col()
            .rounded(theme::RADIUS_LARGE)
            .bg(c.surface)
            .shadow_xl()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !window.default_prevented() {
                    window.focus(&taken_back, cx);
                }
                cx.stop_propagation();
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(theme::SPACE_S)
                    .min_h(gpui_kit::px(30.0))
                    .px(theme::SPACE_XL)
                    .pt(theme::SPACE_XL)
                    .child(title(self.title, cx).flex_1().truncate())
                    .when_some(closed, |row, closed| {
                        row.child(
                            Button::new("sheet-close")
                                .ghost()
                                .small()
                                .accessibility_label("Close")
                                .child(icon(Icon::Close, theme::ICON, c.text_dim))
                                .on_click(move |_: &ClickEvent, window, cx| closed(window, cx)),
                        )
                    }),
            )
            .child(
                div()
                    .id("sheet-content")
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_L)
                    .p(theme::SPACE_XL)
                    .overflow_y_scroll()
                    .children(self.children),
            );
        deferred(
            div()
                .id("sheet")
                .test_support()
                .track_focus(&self.focus)
                .focus_trap("sheet-keys", &self.focus)
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .pt(theme::CHROME)
                .px(theme::SPACE_L)
                .pb(theme::SPACE_L)
                .bg(c.scrim)
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if let Some(closed) = &on_scrim {
                        closed(window, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => {
                            if let Some(closed) = &on_escape {
                                closed(window, cx);
                                cx.stop_propagation();
                            }
                        }
                        "enter" if own.is_focused(window) => {
                            if let Some(confirmed) = &on_enter {
                                confirmed(window, cx);
                                cx.stop_propagation();
                            }
                        }
                        _ => {}
                    }
                })
                .child(card),
        )
        .with_priority(1)
    }
}
