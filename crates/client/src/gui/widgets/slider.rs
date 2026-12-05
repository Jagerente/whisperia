use std::{ops::RangeInclusive, rc::Rc};

use gpui_kit::{
    accesskit::ActionData,
    base::{
        slider::{SliderEvent, SliderState},
        SliderIndicator, SliderThumb, SliderTrack, TestSupportExt,
    },
    div,
    prelude::*,
    px, relative, AccessibleAction, App, Context, Entity, FocusHandle, Focusable, Hsla,
    KeyDownEvent, MouseButton, Pixels, Role, SharedString, Subscription, Window,
};

use super::ring;
use crate::gui::theme::{self, Themed};

const KNOB_ACROSS: f32 = 16.0;
const KNOB: Pixels = px(KNOB_ACROSS);
pub(crate) const TRACK_INSET: Pixels = px(KNOB_ACROSS / 2.0);
const TRACK: Pixels = px(4.0);
const MARK: (Pixels, Pixels) = (px(2.0), px(10.0));
const NARROWEST: Pixels = px(48.0);
const STEP: f32 = 1.0;

type Moved = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type Settled = Rc<dyn Fn(&mut Window, &mut App)>;

pub(crate) struct Slider {
    state: Entity<SliderState>,
    focus: FocusHandle,
    moved: Moved,
    settled: Settled,
    _dragged: Subscription,
}

impl Slider {
    pub(crate) fn new(
        range: RangeInclusive<f32>,
        moved: impl Fn(f32, &mut Window, &mut App) + 'static,
        settled: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let state = cx.new(|_| {
            SliderState::new()
                .min(*range.start())
                .max(*range.end())
                .step(STEP)
        });
        let dragged = cx.subscribe_in(
            &state,
            window,
            |slider, _, event: &SliderEvent, window, cx| match event {
                SliderEvent::Change(value) => (slider.moved)(value.end(), window, cx),
                SliderEvent::Release(_) => (slider.settled)(window, cx),
            },
        );
        Self {
            state,
            focus: cx.focus_handle().tab_stop(true),
            moved: Rc::new(moved),
            settled: Rc::new(settled),
            _dragged: dragged,
        }
    }
}

impl Focusable for Slider {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Inks {
    fill: Hsla,
    track: Hsla,
    mark: Hsla,
}

#[derive(IntoElement)]
pub(crate) struct SliderBar {
    slider: Entity<Slider>,
    label: SharedString,
    value: f32,
    mark: Option<f32>,
    settable: bool,
    on_stage: bool,
}

pub(crate) fn slider(
    slider: &Entity<Slider>,
    label: impl Into<SharedString>,
    value: f32,
) -> SliderBar {
    SliderBar {
        slider: slider.clone(),
        label: label.into(),
        value,
        mark: None,
        settable: true,
        on_stage: false,
    }
}

impl SliderBar {
    pub(crate) fn mark(mut self, at: f32) -> Self {
        self.mark = Some(at);
        self
    }

    pub(crate) fn settable(mut self, settable: bool) -> Self {
        self.settable = settable;
        self
    }

    pub(crate) fn on_stage(mut self) -> Self {
        self.on_stage = true;
        self
    }
}

fn on_a_step(wanted: f32, least: f32, most: f32) -> Option<f32> {
    wanted
        .is_finite()
        .then(|| (least + ((wanted - least) / STEP).round() * STEP).clamp(least, most))
}

fn asked_for(asked: Option<&ActionData>) -> Option<f32> {
    match asked? {
        ActionData::NumericValue(wanted) => Some(*wanted as f32),
        ActionData::Value(wanted) => wanted.parse().ok(),
        _ => None,
    }
}

struct Setting {
    from: f32,
    least: f32,
    most: f32,
    moved: Moved,
    settled: Settled,
}

impl Setting {
    fn to(&self, wanted: f32, window: &mut Window, cx: &mut App) {
        match on_a_step(wanted, self.least, self.most) {
            Some(to) if to != self.from => {
                (self.moved)(to, window, cx);
                (self.settled)(window, cx);
            }
            _ => {}
        }
    }

    fn by(&self, steps: f32, window: &mut Window, cx: &mut App) {
        self.to(self.from + steps * STEP, window, cx);
    }
}

impl RenderOnce for SliderBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.c();
        let inks = match self.on_stage {
            true => Inks {
                fill: c.on_stage,
                track: c.stage_button_lit,
                mark: c.on_stage_faint,
            },
            false => Inks {
                fill: c.accent,
                track: c.raised_hover,
                mark: c.text_faint,
            },
        };
        let held = self.slider.read(cx);
        let (state, focus) = (held.state.clone(), held.focus.clone());
        let (least, most) = {
            let state = state.read(cx);
            (state.min_value(), state.max_value())
        };
        let setting = Rc::new(Setting {
            from: self.value,
            least,
            most,
            moved: held.moved.clone(),
            settled: held.settled.clone(),
        });
        let (with_keys, up, down, at_once) =
            (setting.clone(), setting.clone(), setting.clone(), setting);
        let along = |value: f32| ((value - least) / (most - least)).clamp(0.0, 1.0);
        let settable = self.settable;
        let ringed = settable && focus.is_focused(window) && window.last_input_was_keyboard();
        let pressed = focus.clone();
        let knob = SliderThumb::new(&state)
            .disabled(!settable)
            .absolute()
            .top((TRACK - KNOB) / 2.0)
            .left(relative(along(self.value)))
            .ml(-TRACK_INSET)
            .size(KNOB)
            .rounded_full()
            .bg(c.knob)
            .map(|knob| match ringed {
                true => ring(knob, cx),
                false => knob.shadow_sm(),
            });
        let mark = self.mark.map(|mark| {
            div()
                .absolute()
                .left(relative(along(mark)))
                .ml(-MARK.0 / 2.0)
                .top((TRACK - MARK.1) / 2.0)
                .w(MARK.0)
                .h(MARK.1)
                .rounded_full()
                .bg(inks.mark)
        });
        let bar = SliderIndicator::new(&state)
            .relative()
            .w_full()
            .h(TRACK)
            .rounded_full()
            .bg(inks.track)
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(relative(along(self.value)))
                    .rounded_full()
                    .bg(inks.fill),
            )
            .children(mark)
            .child(knob);
        div()
            .id(("slider", self.slider.entity_id()))
            .role(if settable { Role::Slider } else { Role::Meter })
            .aria_label(self.label)
            .aria_numeric_value(f64::from(self.value))
            .aria_min_numeric_value(f64::from(least))
            .aria_max_numeric_value(f64::from(most))
            .aria_numeric_value_step(f64::from(STEP))
            .aria_value((self.value + 0.0).to_string())
            .test_support()
            .w_full()
            .min_w(NARROWEST)
            .h(theme::CONTROL_COMPACT)
            .when(!settable, |slider| slider.opacity(theme::DISABLED))
            .when(settable, |slider| {
                slider
                    .track_focus(&focus)
                    .capture_any_mouse_down(move |_, window, cx| pressed.focus(window, cx))
                    .on_mouse_up(
                        MouseButton::Left,
                        window.listener_for(&state, |state, _, _, cx| state.handle_release(cx)),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        window.listener_for(&state, |state, _, _, cx| state.handle_release(cx)),
                    )
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let steps = match event.keystroke.key.as_str() {
                            "right" | "up" => 1.0,
                            "left" | "down" => -1.0,
                            _ => return,
                        };
                        with_keys.by(steps, window, cx);
                        cx.stop_propagation();
                    })
                    .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                        up.by(1.0, window, cx)
                    })
                    .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                        down.by(-1.0, window, cx)
                    })
                    .on_a11y_action(AccessibleAction::SetValue, move |asked, window, cx| {
                        if let Some(wanted) = asked_for(asked) {
                            at_once.to(wanted, window, cx);
                        }
                    })
            })
            .child(
                SliderTrack::new(&state)
                    .disabled(!settable)
                    .size_full()
                    .flex()
                    .items_center()
                    .px(TRACK_INSET)
                    .child(bar),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wanted_value_lands_on_a_step_inside_the_range() {
        assert_eq!(on_a_step(4.0, -30.0, 20.0), Some(4.0));
        assert_eq!(on_a_step(3.4, -30.0, 20.0), Some(3.0));
        assert_eq!(on_a_step(99.0, -30.0, 20.0), Some(20.0));
        assert_eq!(on_a_step(-99.0, -30.0, 20.0), Some(-30.0));
        assert_eq!(on_a_step(f32::NAN, -30.0, 20.0), None);
        assert_eq!(on_a_step(f32::INFINITY, -30.0, 20.0), None);
    }

    #[test]
    fn a_value_is_asked_for_as_a_number_or_in_writing() {
        assert_eq!(asked_for(Some(&ActionData::NumericValue(7.0))), Some(7.0));
        assert_eq!(asked_for(Some(&ActionData::Value("-6".into()))), Some(-6.0));
        assert_eq!(asked_for(Some(&ActionData::Value("loud".into()))), None);
        assert_eq!(asked_for(None), None);
    }
}
