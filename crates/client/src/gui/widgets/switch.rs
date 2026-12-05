use std::rc::Rc;

use gpui_kit::{
    base::{spring, Switch as BaseSwitch, SwitchThumb, SwitchTrack},
    component::ActiveTheme,
    prelude::*,
    px, App, ElementId, Pixels, SharedString, Window,
};

use super::ring;
use crate::gui::theme::{self, Themed};

const TRACK_WIDTH: Pixels = px(36.0);
const TRACK_HEIGHT: Pixels = px(20.0);
const KNOB: Pixels = px(16.0);
const KNOB_INSET: Pixels = px(2.0);

type Changed = Rc<dyn Fn(bool, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct Switch {
    id: ElementId,
    on: bool,
    label: SharedString,
    disabled: bool,
    changed: Option<Changed>,
}

pub(crate) fn switch(id: impl Into<ElementId>, on: bool, label: impl Into<SharedString>) -> Switch {
    Switch {
        id: id.into(),
        on,
        label: label.into(),
        disabled: false,
        changed: None,
    }
}

impl Switch {
    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn on_change(mut self, changed: impl Fn(bool, &mut App) + 'static) -> Self {
        self.changed = Some(Rc::new(changed));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.c();
        let travel = TRACK_WIDTH - KNOB - KNOB_INSET * 2.0;
        let along = spring(
            (self.id.clone(), "knob"),
            if self.on { travel } else { px(0.0) },
            cx.theme().motion_tokens().spring_move,
            window,
            cx,
        );
        let track = if self.on { c.accent } else { c.edge };
        BaseSwitch::new(self.id.clone())
            .checked(self.on)
            .disabled(self.disabled)
            .accessibility_label(self.label)
            .when_some(self.changed, |switch, changed| {
                switch.on_change(move |next, _, _, cx| changed(next, cx))
            })
            .flex_none()
            .flex()
            .rounded_full()
            .focus_visible(|switch| ring(switch, cx))
            .child(
                SwitchTrack::new((self.id, "track"))
                    .checked(self.on)
                    .disabled(self.disabled)
                    .w(TRACK_WIDTH)
                    .h(TRACK_HEIGHT)
                    .flex()
                    .items_center()
                    .p(KNOB_INSET)
                    .rounded_full()
                    .bg(match self.disabled {
                        true => track.opacity(theme::DISABLED),
                        false => track,
                    })
                    .child(
                        SwitchThumb::new(self.on)
                            .disabled(self.disabled)
                            .size(KNOB)
                            .rounded_full()
                            .left(along)
                            .bg(c.knob),
                    ),
            )
    }
}
