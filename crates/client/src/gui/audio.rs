use std::ops::RangeInclusive;

use gpui_kit::{
    base::TestSupportExt,
    component::{
        button::{Button, ButtonVariants},
        Sizable,
    },
    div,
    prelude::*,
    relative, App, Context, Div, Entity, FontWeight, Hsla, Pixels, Role, Window,
};

use super::{
    sheets::settings::parts::link,
    theme::{self, Themed},
    widgets::{
        self, segments, switch, text, Slider, SliderBar, Switch, QUIET_INSET, SLIDER_TRACK_INSET,
    },
    words, Act, Core, Front,
};
use crate::{
    config::MIC_GAIN_RANGE_DB,
    dsp::{self, denoise::DenoiseMode},
};

pub(crate) const UNITY_DB: f32 = 0.0;
const METER: Pixels = gpui_kit::px(6.0);
const NARROWEST: Pixels = gpui_kit::px(80.0);
const TEST_BUTTON: Pixels = gpui_kit::px(64.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    MicrophoneGain,
    SpeakerVolume,
}

impl Level {
    fn label(self) -> &'static str {
        match self {
            Level::MicrophoneGain => "Microphone gain",
            Level::SpeakerVolume => "Speaker volume",
        }
    }

    fn range(self) -> RangeInclusive<f32> {
        match self {
            Level::MicrophoneGain => MIC_GAIN_RANGE_DB,
            Level::SpeakerVolume => 0.0..=dsp::VOLUME_PERCENT_MAX,
        }
    }

    fn usual(self) -> f32 {
        match self {
            Level::MicrophoneGain => UNITY_DB,
            Level::SpeakerVolume => 100.0,
        }
    }

    fn is_set_by_hand(self, core: &Core) -> bool {
        match self {
            Level::MicrophoneGain => !core.config.agc,
            Level::SpeakerVolume => true,
        }
    }

    fn of(self, front: &Front) -> f32 {
        let config = &front.core.config;
        match self {
            Level::MicrophoneGain if config.agc => front.meters().1.round() + 0.0,
            Level::MicrophoneGain => config.mic_gain_db,
            Level::SpeakerVolume => dsp::volume_to_percent(config.volume_db),
        }
    }

    fn set(self, core: &mut Core, value: f32) {
        match self {
            Level::MicrophoneGain => core.set_mic_gain(value),
            Level::SpeakerVolume => core.set_volume(dsp::percent_to_volume(value)),
        }
    }

    pub(crate) fn in_words(self, front: &Front) -> String {
        let value = self.of(front);
        match self {
            Level::MicrophoneGain => words::loudness(value),
            Level::SpeakerVolume => words::percentage(value),
        }
    }

    pub(crate) fn slider(
        self,
        front: &Entity<Front>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Slider> {
        let (moving, settling) = (front.clone(), front.clone());
        cx.new(|cx| {
            Slider::new(
                self.range(),
                move |value, _, cx| moving.act(cx, |front| self.set(&mut front.core, value)),
                move |_, cx| settling.act(cx, |front| front.core.save_config()),
                window,
                cx,
            )
        })
    }

    pub(crate) fn bar(self, slider: &Entity<Slider>, front: &Front) -> SliderBar {
        widgets::slider(slider, self.label(), self.of(front))
            .mark(self.usual())
            .settable(self.is_set_by_hand(&front.core))
    }
}

pub(crate) fn level_meter(front: &Entity<Front>, cx: &App) -> impl IntoElement {
    let c = *cx.c();
    let (level, _) = front.read(cx).meters();
    let along = words::along_the_meter(level);
    let percent = (along * 100.0).round();
    div()
        .id("microphone-level")
        .role(Role::ProgressIndicator)
        .aria_label("Microphone level")
        .aria_numeric_value(f64::from(percent))
        .aria_min_numeric_value(0.0)
        .aria_max_numeric_value(100.0)
        .aria_value(percent.to_string())
        .test_support()
        .flex_1()
        .min_w(NARROWEST)
        .h(theme::CONTROL_COMPACT)
        .flex()
        .items_center()
        .px(SLIDER_TRACK_INSET)
        .child(
            div()
                .relative()
                .w_full()
                .h(METER)
                .rounded_full()
                .bg(c.raised_hover)
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(relative(along))
                        .rounded_full()
                        .bg(c.good),
                ),
        )
}

pub(crate) fn test_trouble(front: &Front) -> Option<String> {
    let core = &front.core;
    core.audio_troubles()
        .next()
        .filter(|_| core.is_testing_microphone())
        .map(|trouble| words::trouble_in_words(trouble).title)
}

pub(crate) fn test_button(front: &Entity<Front>, cx: &App) -> Button {
    let testing = front.read(cx).core.is_testing_microphone();
    let front = front.clone();
    let (said, label) = if testing {
        ("Stop", "Stop the microphone test")
    } else {
        ("Test", "Test the microphone")
    };
    Button::new("microphone-test")
        .label(said)
        .accessibility_label(label)
        .min_w(TEST_BUTTON)
        .map(|button| if testing { button.primary() } else { button })
        .on_click(move |_, _, cx| {
            front.act(cx, |front| {
                if front.core.is_testing_microphone() {
                    front.core.stop_mic_test();
                } else {
                    front.core.start_mic_test();
                }
            })
        })
}

pub(crate) fn automatic_gain(front: &Entity<Front>, cx: &App) -> Switch {
    let on = front.read(cx).core.config.agc;
    let front = front.clone();
    switch("automatic-gain", on, "Automatic gain control")
        .on_change(move |_, cx| front.act(cx, |front| front.core.toggle_agc()))
}

const NOISE_KINDS: [(DenoiseMode, &str); 3] = [
    (DenoiseMode::Off, "Off"),
    (DenoiseMode::Light, "Light"),
    (DenoiseMode::Strong, "Strong"),
];

pub(crate) fn noise_choice(front: &Entity<Front>, cx: &App) -> impl IntoElement {
    let chosen = front.read(cx).core.config.denoise;
    let front = front.clone();
    segments(
        "noise-suppression",
        "Noise suppression",
        NOISE_KINDS.map(|(_, word)| word),
        NOISE_KINDS.iter().position(|(kind, _)| *kind == chosen),
        move |at, cx| {
            let (kind, _) = NOISE_KINDS[at];
            front.act(cx, |front| front.core.set_denoise(kind))
        },
        cx,
    )
}

pub(crate) fn noise_credit(front: &Entity<Front>, cx: &App) -> Option<impl IntoElement> {
    let c = *cx.c();
    let (name, url) = words::credit_for(front.read(cx).core.config.denoise)?;
    Some(
        link(format!("Powered by {name}"), url, front, cx)
            .ml(-QUIET_INSET)
            .child(
                text("Powered by", cx)
                    .text_size(theme::TINY)
                    .text_color(c.text_dim),
            )
            .child(
                text(name, cx)
                    .text_size(theme::TINY)
                    .font_weight(FontWeight::SEMIBOLD),
            ),
    )
}

pub(crate) struct QuickAudio {
    front: Entity<Front>,
    gain: Entity<Slider>,
    volume: Entity<Slider>,
}

impl QuickAudio {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let gain = Level::MicrophoneGain.slider(&front, window, cx);
        let volume = Level::SpeakerVolume.slider(&front, window, cx);
        Self {
            front,
            gain,
            volume,
        }
    }
}

fn line(name: &'static str, value: Option<(String, Hsla)>, cx: &App) -> Div {
    div().flex().flex_col().gap(theme::SPACE_XS).child(
        div()
            .flex()
            .items_center()
            .gap(theme::SPACE_S)
            .child(text(name, cx).text_size(theme::SMALL))
            .children(value.map(|(value, colour)| {
                text(value, cx)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_right()
                    .text_size(theme::SMALL)
                    .text_color(colour)
            })),
    )
}

impl Render for QuickAudio {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let front = self.front.read(cx);
        let trouble = test_trouble(front).map(|trouble| (trouble, c.warn));
        let gain = Level::MicrophoneGain.in_words(front);
        let gain = match front.core.config.agc {
            true => format!("automatic, {gain}"),
            false => gain,
        };
        let volume = Level::SpeakerVolume.in_words(front);
        div()
            .flex()
            .flex_col()
            .gap(theme::SPACE_M)
            .child(
                line("Microphone test", trouble, cx).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::SPACE_S)
                        .child(test_button(&self.front, cx).small())
                        .child(level_meter(&self.front, cx)),
                ),
            )
            .child(
                line("Microphone gain", Some((gain, c.text_dim)), cx)
                    .child(Level::MicrophoneGain.bar(&self.gain, front)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_S)
                    .min_h(theme::CONTROL_COMPACT)
                    .child(
                        text("Automatic gain control", cx)
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::SMALL),
                    )
                    .child(automatic_gain(&self.front, cx)),
            )
            .child(
                line("Noise suppression", None, cx)
                    .child(div().flex().child(noise_choice(&self.front, cx))),
            )
            .child(
                line("Speaker volume", Some((volume, c.text_dim)), cx)
                    .child(Level::SpeakerVolume.bar(&self.volume, front)),
            )
    }
}
