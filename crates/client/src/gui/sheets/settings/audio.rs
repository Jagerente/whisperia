use gpui_kit::{
    base::Button as Pressable, component::popover::Popover, div, prelude::*, AccessibleAction, App,
    Context, Div, Entity, FontWeight, Pixels, Role, SharedString, Subscription, Window,
};

use super::parts::setting;
use crate::gui::{
    assets::Icon,
    audio::{
        automatic_gain, level_meter, noise_choice, noise_credit, test_button, test_trouble, Level,
    },
    theme::{self, Themed},
    widgets::{caption, heading, icon, ring, text, Slider},
    words::{self, SYSTEM_DEFAULT},
    Act, Front,
};

const PICKER: Pixels = gpui_kit::px(280.0);
const CHOICE: Pixels = gpui_kit::px(28.0);
const CHOICES_SHOWN: f32 = 6.0;
const NAME: Pixels = gpui_kit::px(64.0);
const AT_THE_END: Pixels = gpui_kit::px(64.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Device {
    Microphone,
    Speakers,
}

impl Device {
    fn title(self) -> &'static str {
        match self {
            Device::Microphone => "Microphone",
            Device::Speakers => "Speakers",
        }
    }

    fn offered(self, front: &Front) -> (Vec<String>, usize) {
        let config = &front.core.config;
        let (devices, wanted) = match self {
            Device::Microphone => (&front.ui.devices.inputs, &config.input_device),
            Device::Speakers => (&front.ui.devices.outputs, &config.output_device),
        };
        let chosen = words::device_line(devices, wanted);
        let offered = std::iter::once(SYSTEM_DEFAULT.to_owned())
            .chain(devices.iter().cloned())
            .collect();
        (offered, chosen)
    }

    fn pick(self, front: &mut Front, line: usize) {
        let config = &front.core.config;
        let (input, output) = match self {
            Device::Microphone => (
                words::device_at(&front.ui.devices.inputs, line),
                config.output_device.clone(),
            ),
            Device::Speakers => (
                config.input_device.clone(),
                words::device_at(&front.ui.devices.outputs, line),
            ),
        };
        front.core.apply_devices(input, output);
    }
}

fn picker(
    front: &Entity<Front>,
    device: Device,
    open: bool,
    unfold: impl Fn(bool, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let c = *cx.c();
    let (offered, chosen) = device.offered(front.read(cx));
    let shown = offered.get(chosen).cloned().unwrap_or_default();
    let front = front.clone();
    let (by_itself, expand, collapse) = (unfold.clone(), unfold.clone(), unfold);
    Popover::new(device.title())
        .p(theme::SPACE_XS)
        .w(PICKER)
        .rounded(theme::RADIUS)
        .bg(c.menu)
        .open(open)
        .on_open_change(move |open, _, cx| by_itself(*open, cx))
        .trigger(
            Pressable::new(("picker", device as usize))
                .role(Role::ComboBox)
                .accessibility_label(device.title())
                .aria_value(shown.clone())
                .aria_expanded(open)
                .on_a11y_action(AccessibleAction::Expand, move |_, _, cx| expand(true, cx))
                .on_a11y_action(AccessibleAction::Collapse, move |_, _, cx| {
                    collapse(false, cx)
                })
                .styles(|styles| styles.selected(|picker| picker.bg(c.raised_hover)))
                .w(PICKER)
                .h(theme::CONTROL)
                .justify_start()
                .gap(theme::SPACE_S)
                .pl(theme::SPACE_M)
                .pr(theme::SPACE_S)
                .rounded(theme::RADIUS_SMALL)
                .focus_visible(|picker| ring(picker, cx))
                .bg(c.raised)
                .hover(|picker| picker.bg(c.raised_hover))
                .child(div().flex_1().min_w_0().truncate().child(shown))
                .child(icon(Icon::Down, theme::ICON_SMALL, c.text_dim)),
        )
        .content(move |_, _, cx| {
            let (offered, chosen) = device.offered(front.read(cx));
            let list = cx.entity();
            div()
                .id("choices")
                .role(Role::ListBox)
                .aria_label(device.title())
                .flex()
                .flex_col()
                .max_h(CHOICE * CHOICES_SHOWN)
                .overflow_y_scroll()
                .children(offered.into_iter().enumerate().map(|(line, choice)| {
                    let on = line == chosen;
                    let (front, list) = (front.clone(), list.clone());
                    Pressable::new(("choice", line))
                        .role(Role::ListBoxOption)
                        .accessibility_label(choice.clone())
                        .aria_selected(on)
                        .w_full()
                        .h(CHOICE)
                        .flex_none()
                        .justify_start()
                        .gap(theme::SPACE_S)
                        .px(theme::SPACE_S)
                        .rounded(theme::RADIUS_TINY)
                        .focus_visible(|choice| ring(choice.bg(c.menu_hover), cx))
                        .hover(|choice| choice.bg(c.menu_hover))
                        .when(on, |choice| choice.font_weight(FontWeight::SEMIBOLD))
                        .on_click(move |_, window, cx| {
                            front.act(cx, |front| device.pick(front, line));
                            list.update(cx, |list, cx| list.dismiss(window, cx));
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(SharedString::from(choice)),
                        )
                        .when(on, |choice| {
                            choice.child(icon(Icon::Check, theme::ICON_SMALL, c.accent))
                        })
                }))
        })
}

fn line(
    name: &'static str,
    control: impl IntoElement,
    at_the_end: impl IntoElement,
    cx: &App,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme::SPACE_M)
        .min_h(theme::ROW)
        .child(text(name, cx).w(NAME).flex_none())
        .child(div().flex_1().min_w_0().flex().child(control))
        .child(
            div()
                .w(AT_THE_END)
                .flex_none()
                .flex()
                .justify_end()
                .child(at_the_end),
        )
}

fn reading(said: String, cx: &App) -> impl IntoElement {
    text(said, cx)
        .text_size(theme::SMALL)
        .text_color(cx.c().text_dim)
}

pub(super) struct AudioTab {
    front: Entity<Front>,
    gain: Entity<Slider>,
    volume: Entity<Slider>,
    choosing: Option<Device>,
    _left: Subscription,
}

impl AudioTab {
    pub(super) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let gain = Level::MicrophoneGain.slider(&front, window, cx);
        let volume = Level::SpeakerVolume.slider(&front, window, cx);
        front.update(cx, |front, _| front.ui.meters_shown = true);
        let left = cx.on_release(|tab, cx| {
            tab.front
                .update(cx, |front, _| front.ui.meters_shown = false);
        });
        Self {
            front,
            gain,
            volume,
            choosing: None,
            _left: left,
        }
    }

    fn unfold(&mut self, device: Device, open: bool, cx: &mut Context<Self>) {
        match open {
            true => self.choosing = Some(device),
            false if self.choosing == Some(device) => self.choosing = None,
            false => {}
        }
        cx.notify();
    }

    fn device_heading(&self, device: Device, cx: &Context<Self>) -> Div {
        let tab = cx.weak_entity();
        let unfold = move |open: bool, cx: &mut App| {
            let _ = tab.update(cx, |tab, cx| tab.unfold(device, open, cx));
        };
        div()
            .flex()
            .items_center()
            .gap(theme::SPACE_M)
            .child(heading(device.title(), cx).flex_1().min_w_0().truncate())
            .child(picker(
                &self.front,
                device,
                self.choosing == Some(device),
                unfold,
                cx,
            ))
    }
}

impl Render for AudioTab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let front = self.front.read(cx);
        let trouble = test_trouble(front);
        let gain = Level::MicrophoneGain.in_words(front);
        let volume = Level::SpeakerVolume.in_words(front);
        div()
            .flex()
            .flex_col()
            .gap(theme::SPACE_XL)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_XS)
                    .child(self.device_heading(Device::Microphone, cx))
                    .child(line(
                        "Level",
                        level_meter(&self.front, cx),
                        test_button(&self.front, cx),
                        cx,
                    ))
                    .children(trouble.map(|trouble| caption(trouble, cx).text_color(c.warn)))
                    .child(
                        setting("Automatic gain control")
                            .remark(
                                "Keeps your voice at one level by setting the gain itself.",
                                c.text_dim,
                            )
                            .control(automatic_gain(&self.front, cx)),
                    )
                    .child(line(
                        "Gain",
                        Level::MicrophoneGain.bar(&self.gain, front),
                        reading(gain, cx),
                        cx,
                    ))
                    .child(setting("Noise suppression").control(noise_choice(&self.front, cx)))
                    .child(div().h(theme::ICON).flex().items_center().map(
                        |said| match noise_credit(&self.front, cx) {
                            Some(credit) => said.child(credit),
                            None => said.child(caption("Your voice is sent as it is.", cx)),
                        },
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_XS)
                    .child(self.device_heading(Device::Speakers, cx))
                    .child(line(
                        "Volume",
                        Level::SpeakerVolume.bar(&self.volume, front),
                        reading(volume, cx),
                        cx,
                    )),
            )
    }
}
