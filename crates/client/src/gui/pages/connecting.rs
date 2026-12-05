use gpui_kit::{component::button::Button, div, prelude::*, App, Entity};

use crate::{
    app::Stage,
    gui::{
        theme,
        widgets::{caption, lead, page_title},
        words::sentence,
        Act, Front,
    },
};

pub(crate) fn connecting_page(front: &Entity<Front>, cx: &App) -> impl IntoElement {
    let core = &front.read(cx).core;
    let (target, attempt, reason) = match &core.stage {
        Stage::Connecting(connecting) => (
            connecting.target.label.clone(),
            connecting.retry.as_ref().map_or(0, |retry| retry.attempt),
            connecting
                .retry
                .as_ref()
                .map(|retry| sentence(&retry.reason))
                .unwrap_or_default(),
        ),
        _ => (String::new(), 0, String::new()),
    };
    let lost = attempt > 0;
    let (muted, deafened) = core.voice_kept().unwrap_or_default();
    let (title, said) = match lost {
        true => (
            "Connection lost",
            format!("Reconnecting to {target} - attempt {attempt}"),
        ),
        false => ("Connecting", format!("to {target}...")),
    };
    let comes_back = match (lost, deafened, muted) {
        (true, true, _) => Some("You come back deafened."),
        (true, false, true) => Some("You come back muted."),
        _ => None,
    };
    let cancelling = front.clone();
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(theme::SPACE_L)
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(theme::SPACE_S)
                .child(page_title(title, cx))
                .child(lead(said, cx))
                .when(!reason.is_empty(), |words| {
                    words.child(caption(reason, cx).text_center())
                })
                .children(comes_back.map(|said| caption(said, cx).text_center())),
        )
        .child(
            Button::new("cancel")
                .label("Cancel")
                .on_click(move |_, _, cx| cancelling.act(cx, |front| front.core.cancel_connect())),
        )
}
