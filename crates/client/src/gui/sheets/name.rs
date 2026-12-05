use gpui_kit::{
    component::{
        button::{Button, ButtonVariants},
        input::{InputEvent, InputState},
        Disableable,
    },
    div,
    prelude::*,
    App, Context, Entity, FocusHandle, Pixels, Subscription, Window,
};

use super::settings::profile::{face_of, face_picker, name_field, name_input, typed_name};
use crate::gui::{
    theme,
    widgets::{avatar, caption, heading, sheet},
    Act, Front,
};

const PORTRAIT: Pixels = gpui_kit::px(48.0);
const FACES: (usize, Pixels) = (6, gpui_kit::px(58.0));
const FACES_IN_A_LOW_WINDOW: (usize, Pixels) = (10, gpui_kit::px(35.0));
const LOW_WINDOW: Pixels = gpui_kit::px(600.0);

pub(crate) struct NameSheet {
    front: Entity<Front>,
    focus: FocusHandle,
    name: Entity<InputState>,
    _typed: Subscription,
}

impl NameSheet {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let name = name_field(&front, window, cx);
        name.update(cx, |name, cx| {
            name.focus(window, cx);
            name.select_all(window, cx);
        });
        let typed = cx.subscribe(&name, |sheet, _, event: &InputEvent, cx| match event {
            InputEvent::PressEnter { .. } => save(&sheet.front, &sheet.name, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            front,
            focus,
            name,
            _typed: typed,
        }
    }
}

fn save(front: &Entity<Front>, name: &Entity<InputState>, cx: &mut App) {
    if let Some(name) = typed_name(name, cx) {
        front.act(cx, |front| {
            front.core.set_name(name);
            front.ui.name_asked = true;
        });
    }
}

impl Render for NameSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let typed = typed_name(&self.name, cx);
        let shown = typed.as_ref().map_or("", |name| name.as_str());
        let face = face_of(shown, &self.front, cx);
        let (across, cell) = if window.viewport_size().height < LOW_WINDOW {
            FACES_IN_A_LOW_WINDOW
        } else {
            FACES
        };
        let on_button = (self.front.clone(), self.name.clone());
        sheet("Set up your profile", &self.focus)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_M)
                    .child(avatar(&face, PORTRAIT, false, cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .gap(theme::SPACE_XXS)
                            .child(heading(face.name.clone(), cx).truncate())
                            .child(caption("This is what the others see.", cx)),
                    ),
            )
            .child(name_input(&self.name, false, window, cx))
            .child(div().flex().justify_center().child(face_picker(
                &self.front,
                &face,
                across,
                cell,
                cx,
            )))
            .child(
                div().flex().justify_end().child(
                    Button::new("save-name")
                        .primary()
                        .label("Save")
                        .disabled(typed.is_none())
                        .on_click(move |_, _, cx| save(&on_button.0, &on_button.1, cx)),
                ),
            )
    }
}
