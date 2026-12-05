use gpui_kit::{
    base::{ObservedTextElement, TestTextExt},
    div,
    prelude::*,
    App, Div, FontWeight, SharedString,
};

use crate::gui::theme::{self, Themed};

pub(crate) type Said = ObservedTextElement<Div>;

pub(crate) fn text(said: impl Into<SharedString>, cx: &App) -> Said {
    let said = said.into();
    div()
        .text_size(theme::BODY)
        .text_color(cx.c().text)
        .child(said.clone())
        .test_text(said)
}

pub(crate) fn caption(said: impl Into<SharedString>, cx: &App) -> Said {
    text(said, cx)
        .text_size(theme::SMALL)
        .text_color(cx.c().text_dim)
}

pub(crate) fn note(said: impl Into<SharedString>, cx: &App) -> Said {
    text(said, cx)
        .text_size(theme::TINY)
        .text_color(cx.c().text_faint)
        .truncate()
}

pub(crate) fn heading(said: impl Into<SharedString>, cx: &App) -> Said {
    text(said, cx).font_weight(FontWeight::SEMIBOLD)
}

pub(crate) fn title(said: impl Into<SharedString>, cx: &App) -> Said {
    heading(said, cx).text_size(theme::TITLE)
}

pub(crate) fn page_title(said: impl Into<SharedString>, cx: &App) -> Said {
    text(said, cx)
        .text_size(theme::LARGE)
        .font_weight(FontWeight::BOLD)
        .text_center()
}

pub(crate) fn lead(said: impl Into<SharedString>, cx: &App) -> Said {
    text(said, cx).text_color(cx.c().text_dim).text_center()
}
