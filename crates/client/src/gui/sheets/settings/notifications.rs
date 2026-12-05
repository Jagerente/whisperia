use gpui_kit::{div, prelude::*, App, Entity};

use super::parts::{icon_button, setting};
use crate::{
    dsp::cue::Cue,
    gui::{
        assets::Icon,
        theme,
        widgets::{heading, switch},
        Act, Front,
    },
};

const SOUNDS: [(Cue, Option<&str>, &str); 11] = [
    (Cue::Join, Some("People"), "Somebody joins the room"),
    (Cue::Leave, None, "Somebody leaves the room"),
    (Cue::Message, None, "A message arrives"),
    (Cue::Mute, Some("You"), "Microphone muted"),
    (Cue::Unmute, None, "Microphone unmuted"),
    (Cue::Deafen, None, "Deafened"),
    (Cue::Undeafen, None, "Undeafened"),
    (Cue::ShareStart, Some("Screens"), "A screen is shared"),
    (Cue::ShareStop, None, "A screen is no longer shared"),
    (Cue::Connected, Some("Connection"), "You are in the room"),
    (Cue::Lost, None, "The connection is lost"),
];

pub(super) fn notifications(front: &Entity<Front>, cx: &App) -> impl IntoElement {
    let config = &front.read(cx).core.config;
    let sounds = config.sounds;
    let all = front.clone();
    let lines = SOUNDS
        .into_iter()
        .enumerate()
        .flat_map(|(at, (cue, group, name))| {
            let (played, switched) = (front.clone(), front.clone());
            let line = setting(name).dim(!sounds).control(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_S)
                    .child(icon_button(
                        ("play", at),
                        format!("Play: {name}"),
                        "Play",
                        Icon::Play,
                        true,
                        move |cx| played.act(cx, |front| front.core.play_cue(cue)),
                        cx,
                    ))
                    .child(
                        switch(
                            ("sound", at),
                            config.notifications.allows(cue),
                            format!("Sound: {name}"),
                        )
                        .disabled(!sounds)
                        .on_change(move |_, cx| {
                            switched.act(cx, |front| front.core.toggle_notification(cue))
                        }),
                    ),
            );
            let title = group.map(|group| {
                heading(group, cx)
                    .pt(theme::SPACE_L)
                    .pb(theme::SPACE_XS)
                    .into_any_element()
            });
            title.into_iter().chain([line.into_any_element()])
        });
    div()
        .flex()
        .flex_col()
        .child(
            setting("Notification sounds").control(
                switch("sounds", sounds, "Notification sounds")
                    .on_change(move |_, cx| all.act(cx, |front| front.core.toggle_sounds())),
            ),
        )
        .children(lines)
}
