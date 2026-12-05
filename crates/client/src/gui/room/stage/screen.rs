use gpui_kit::{
    base::TestSupportExt, div, prelude::*, px, AnyElement, App, Context, FontWeight, MouseButton,
    Pixels, Role,
};
use whisperia_proto::PeerId;

use super::{round, Stage};
use crate::gui::{
    assets::Icon,
    audio::UNITY_DB,
    theme::{self, Themed},
    widgets::{avatar, caption, slider, text, tip},
    words::Face,
    Act,
};

const WAITING_FACE: Pixels = px(64.0);
const BAR_FACE: Pixels = px(28.0);
const NAME_AT_MOST: Pixels = px(120.0);
const VOLUME: Pixels = px(168.0);
const VOLUME_AT_LEAST: Pixels = px(64.0);
const RULE: Pixels = px(20.0);

pub(super) struct Watched {
    pub sharer: PeerId,
    pub face: Face,
    pub sound: bool,
    pub minimized: bool,
    pub volume: f32,
}

impl Watched {
    fn paused(&self) -> String {
        format!(
            "{} minimized the window. The picture comes back when it is open.",
            self.face.name
        )
    }
}

#[cfg(windows)]
fn picture_of(sharer: PeerId, cx: &App) -> Option<AnyElement> {
    crate::gui::pictures::current(sharer, cx).map(IntoElement::into_any_element)
}

#[cfg(not(windows))]
fn picture_of(_: PeerId, _: &App) -> Option<AnyElement> {
    None
}

impl Stage {
    pub(super) fn screen(
        &self,
        watched: &Watched,
        full_screen: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = *cx.c();
        let picture = picture_of(watched.sharer, cx);
        let pictured = picture.is_some();
        let front = self.front.clone();
        let shown = match picture {
            Some(picture) => picture,
            None => div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(theme::SPACE_M)
                .px(theme::SPACE_XL)
                .child(avatar(&watched.face, WAITING_FACE, false, cx))
                .child(
                    text(
                        match watched.minimized {
                            true => watched.paused(),
                            false => format!("Waiting for {}'s picture...", watched.face.name),
                        },
                        cx,
                    )
                    .text_color(c.on_stage_faint)
                    .text_center(),
                )
                .into_any_element(),
        };
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .child(
                div()
                    .id("watched")
                    .role(Role::Group)
                    .aria_label(format!("{}'s screen", watched.face.name))
                    .test_support()
                    .size_full()
                    .on_click(move |event, _, cx| {
                        if event.click_count() == 2 {
                            front.act(cx, |front| front.ui.full_screen = !front.ui.full_screen);
                        }
                    })
                    .child(shown),
            )
            .when(watched.minimized && pictured, |screen| {
                screen.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom(theme::TOOL + theme::SPACE_L * 2.0)
                        .flex()
                        .justify_center()
                        .px(theme::SPACE_M)
                        .child(
                            div()
                                .max_w_full()
                                .px(theme::SPACE_L)
                                .py(theme::SPACE_S)
                                .rounded_full()
                                .bg(c.stage_bar)
                                .child(
                                    caption(watched.paused(), cx)
                                        .text_color(c.on_stage)
                                        .truncate(),
                                ),
                        ),
                )
            })
            .child(self.bar(watched, full_screen, cx))
            .into_any_element()
    }

    fn bar(&self, watched: &Watched, full_screen: bool, cx: &mut Context<Self>) -> AnyElement {
        let c = *cx.c();
        let name = watched.face.name.clone();
        let sharer = watched.sharer;
        let silent = crate::dsp::is_silent(watched.volume);
        let clear = gpui_kit::transparent_black();
        let muting = self.front.clone();
        let filling = self.front.clone();
        let stopping = self.front.clone();
        let rule = || div().w_px().h(RULE).flex_none().bg(c.stage_edge);
        let sound = watched.sound.then(|| {
            let (says, said, shape) = match silent {
                true => (format!("Unmute {name}'s screen"), "Unmute", Icon::VolumeOff),
                false => (format!("Mute {name}'s screen"), "Mute", Icon::Volume),
            };
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap(theme::SPACE_S)
                .child(rule())
                .child(tip(said).over(
                    "mute-screen-tip",
                    round("mute-screen", says, shape, clear, cx).on_click(move |_, _, cx| {
                        muting.act(cx, |front| front.core.toggle_screen_mute(sharer));
                    }),
                ))
                .child(
                    div().w(VOLUME).min_w(VOLUME_AT_LEAST).child(
                        slider(
                            &self.volume,
                            format!("Volume of {name}'s screen"),
                            watched.volume,
                        )
                        .mark(UNITY_DB)
                        .on_stage(),
                    ),
                )
                .child(div().w(theme::SPACE_XS))
        });
        let (fills, shape) = match full_screen {
            true => ("Leave full screen", Icon::Window),
            false => ("Full screen", Icon::FullScreen),
        };
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(theme::SPACE_L)
            .flex()
            .justify_center()
            .px(theme::SPACE_M)
            .opacity(if self.controls.shown { 1.0 } else { 0.0 })
            .child(
                div()
                    .id("screen-bar")
                    .h(theme::TOOL)
                    .max_w_full()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_S)
                    .pl(theme::SPACE_S)
                    .pr(theme::SPACE_S)
                    .rounded_full()
                    .bg(c.stage_bar)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_hover(cx.listener(|stage, over: &bool, _, _| {
                        stage.controls.pointed_at = *over;
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(theme::SPACE_S)
                            .flex_none()
                            .pr(theme::SPACE_XS)
                            .child(avatar(&watched.face, BAR_FACE, false, cx))
                            .child(
                                div()
                                    .max_w(NAME_AT_MOST)
                                    .text_size(theme::SMALL)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c.on_stage)
                                    .truncate()
                                    .child(name.clone()),
                            ),
                    )
                    .children(sound)
                    .child(rule())
                    .child(tip(fills).over(
                        "full-screen-tip",
                        round("full-screen", fills, shape, clear, cx).on_click(move |_, _, cx| {
                            filling.act(cx, |front| front.ui.full_screen = !front.ui.full_screen);
                        }),
                    ))
                    .child(
                        tip("Stop watching").over(
                            "stop-watching-tip",
                            round(
                                "stop-watching",
                                format!("Stop watching {name}"),
                                Icon::Close,
                                clear,
                                cx,
                            )
                            .on_click(move |_, _, cx| {
                                stopping.act(cx, |front| front.core.toggle_watch(sharer));
                            }),
                        ),
                    ),
            )
            .into_any_element()
    }
}
