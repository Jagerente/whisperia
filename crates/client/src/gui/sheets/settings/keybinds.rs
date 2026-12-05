use gpui_kit::{
    base::Button as Pressable,
    component::{button::Button, Disableable},
    div,
    prelude::*,
    App, Entity, FontWeight, Pixels,
};

use super::parts::{icon_button, setting};
use crate::{
    app::KeyRemark,
    config::{HotkeyAction, Hotkeys},
    gui::{
        assets::Icon,
        theme::{self, Themed},
        widgets::{caption, ring},
        words::keys_in_words,
        Act, Core, Front,
    },
};

const CAP: (Pixels, Pixels) = (gpui_kit::px(170.0), gpui_kit::px(30.0));
const ASKING_TINT: f32 = 0.16;

fn remark(core: &Core, action: HotkeyAction) -> Option<(String, bool)> {
    match &core.key_remark {
        Some(KeyRemark::Refused { action: at, why }) if *at == action => {
            Some(((*why).to_owned(), true))
        }
        Some(KeyRemark::Taken { action: at, keys }) if *at == action => Some((
            format!(
                "{} was the key for \"{}\", which has none now",
                keys_in_words(Some(*keys)),
                action.name()
            ),
            false,
        )),
        _ if core.capturing == Some(action) => Some(("Esc leaves it as it is".to_owned(), false)),
        _ => None,
    }
}

fn line(front: &Entity<Front>, at: usize, action: HotkeyAction, cx: &App) -> impl IntoElement {
    let c = *cx.c();
    let core = &front.read(cx).core;
    let name = action.name();
    let keys = core.config.hotkeys.get(action);
    let asking = core.capturing == Some(action);
    let said = match (asking, keys) {
        (true, _) => "Press the keys...".to_owned(),
        (false, None) => "Not set".to_owned(),
        (false, keys) => keys_in_words(keys),
    };
    let is_usual = keys == Hotkeys::default().get(action);
    let (asked, reset, removed) = (front.clone(), front.clone(), front.clone());
    let cap = Pressable::new(("key", at))
        .accessibility_label(format!("Key for {name}"))
        .aria_value(said.clone())
        .w(CAP.0)
        .h(CAP.1)
        .flex_none()
        .rounded(theme::RADIUS_SMALL)
        .bg(if asking {
            c.accent.opacity(ASKING_TINT)
        } else {
            c.raised
        })
        .hover(|cap| {
            cap.bg(if asking {
                c.accent.opacity(ASKING_TINT)
            } else {
                c.raised_hover
            })
        })
        .focus_visible(|cap| ring(cap, cx))
        .text_size(theme::SMALL)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(match (asking, keys) {
            (true, _) => c.accent,
            (false, None) => c.text_faint,
            (false, Some(_)) => c.text,
        })
        .on_click(move |_, _, cx| asked.act(cx, |front| front.core.capture_hotkey(action)))
        .child(said);
    let row = setting(name).control(
        div()
            .flex()
            .items_center()
            .gap(theme::SPACE_XS)
            .child(cap)
            .child(icon_button(
                ("reset-key", at),
                format!("Back to the usual key for {name}"),
                "Reset",
                Icon::Revert,
                !is_usual,
                move |cx| reset.act(cx, |front| front.core.reset_hotkey(action)),
                cx,
            ))
            .child(icon_button(
                ("remove-key", at),
                format!("Remove the key for {name}"),
                "Unbind",
                Icon::Close,
                keys.is_some(),
                move |cx| removed.act(cx, |front| front.core.clear_hotkey(action)),
                cx,
            )),
    );
    match remark(core, action) {
        Some((said, refused)) => row.remark(said, if refused { c.bad } else { c.text_dim }),
        None => row,
    }
}

pub(super) fn keybinds(front: &Entity<Front>, cx: &App) -> impl IntoElement {
    let core = &front.read(cx).core;
    let column = div().flex().flex_col().gap(theme::SPACE_XS);
    if !core.has_tray() {
        return column.child(caption(
            "Keys that work from any window come with the system tray icon, and it did not start on this PC.",
            cx,
        ));
    }
    let all_usual = core.config.hotkeys == Hotkeys::default();
    let all = front.clone();
    column
        .child(caption("These keys work from any window.", cx).pb(theme::SPACE_S))
        .children(
            HotkeyAction::ALL
                .into_iter()
                .enumerate()
                .map(|(at, action)| line(front, at, action, cx)),
        )
        .child(
            div().flex().justify_end().pt(theme::SPACE_M).child(
                Button::new("reset-keys")
                    .label("Reset all")
                    .accessibility_label("Reset all keys")
                    .disabled(all_usual)
                    .on_click(move |_, _, cx| all.act(cx, |front| front.core.reset_hotkeys())),
            ),
        )
}
