use gpui_kit::{
    accesskit::Toggled,
    base::Button as Pressable,
    component::{
        input::{Input, InputEvent, InputState},
        Sizable,
    },
    div,
    prelude::*,
    App, Context, Entity, FocusHandle, Focusable, FontWeight, KeyDownEvent, Pixels, Role,
    SharedString, Subscription, Window,
};
use whisperia_proto::control::{Avatar, Name, MAX_NAME_CHARS};

use super::parts::section;
use crate::gui::{
    theme::{self, Themed},
    widgets::{avatar, caption, field, lit, text},
    words::{self, Face},
    Act, Front,
};

const NAME_LABEL: &str = "Your name";
const PORTRAIT: Pixels = gpui_kit::px(76.0);
const ACROSS: usize = 10;
const LARGEST_CELL: Pixels = gpui_kit::px(52.0);
const CHOSEN_RING: Pixels = gpui_kit::px(2.0);
const POINTED_TINT: f32 = 0.08;
const EMPTY: &str = "Type a name: it cannot be empty.";

pub(crate) fn name_field(
    front: &Entity<Front>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let saved = front.read(cx).core.config.name.as_str().to_owned();
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(NAME_LABEL)
            .default_value(saved)
            .validate(|typed, _| typed.chars().count() <= MAX_NAME_CHARS)
    })
}

pub(crate) fn name_input(
    name: &Entity<InputState>,
    wrong: bool,
    window: &Window,
    cx: &App,
) -> Input {
    field(name, wrong, window, cx).aria_label(NAME_LABEL)
}

pub(crate) fn typed_name(name: &Entity<InputState>, cx: &App) -> Option<Name> {
    Name::new(&name.read(cx).value()).ok()
}

pub(crate) fn face_of(shown: &str, front: &Entity<Front>, cx: &App) -> Face {
    words::face(shown, front.read(cx).core.config.avatar)
}

pub(crate) fn face_picker(
    front: &Entity<Front>,
    face: &Face,
    across: usize,
    cell: Pixels,
    cx: &App,
) -> impl IntoElement {
    let c = *cx.c();
    let worn = front.read(cx).core.config.avatar;
    let faces = div()
        .id("faces")
        .role(Role::RadioGroup)
        .aria_label("Face")
        .flex()
        .flex_wrap()
        .w(cell * across as f32);
    faces.children(Avatar::ALL.into_iter().enumerate().map(|(at, animal)| {
        let chosen = animal == worn;
        let front = front.clone();
        let shown = Face {
            animal: words::glyph(animal),
            ..face.clone()
        };
        let pointed = SharedString::from(format!("face-{at}"));
        Pressable::new(("face", at))
            .role(Role::RadioButton)
            .accessibility_label(words::animal_label(animal))
            .aria_toggled(if chosen {
                Toggled::True
            } else {
                Toggled::False
            })
            .group(pointed.clone())
            .relative()
            .size(cell)
            .flex_none()
            .rounded_full()
            .focus_visible(|cell| lit(cell, cx))
            .on_click(move |_, _, cx| front.act(cx, |front| front.core.set_avatar(animal)))
            .child(avatar(&shown, cell, false, cx))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .border(CHOSEN_RING)
                    .map(|mark| match chosen {
                        true => mark.border_color(c.accent),
                        false => mark
                            .border_color(gpui_kit::transparent_black())
                            .group_hover(pointed, |mark| mark.bg(c.text.opacity(POINTED_TINT))),
                    }),
            )
    }))
}

pub(super) struct Profile {
    front: Entity<Front>,
    name: Entity<InputState>,
    refused_empty: bool,
    rest: FocusHandle,
    _typed: Subscription,
    _left: Subscription,
}

impl Profile {
    pub(super) fn new(
        front: Entity<Front>,
        rest: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = name_field(&front, window, cx);
        let typed = cx.subscribe_in(
            &name,
            window,
            |profile, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => profile.accept(window, cx),
                InputEvent::Change => {
                    if typed_name(&profile.name, cx).is_some() {
                        profile.refused_empty = false;
                    }
                    cx.notify();
                }
                InputEvent::Blur => profile.left(window, cx),
                InputEvent::Focus => cx.notify(),
            },
        );
        let left = cx.on_release(|profile, cx| {
            if let Some(name) = profile.unsaved(cx) {
                profile.front.act(cx, |front| front.core.set_name(name));
            }
        });
        Self {
            front,
            name,
            refused_empty: false,
            rest,
            _typed: typed,
            _left: left,
        }
    }

    fn saved(&self, cx: &App) -> Name {
        self.front.read(cx).core.config.name.clone()
    }

    fn unsaved(&self, cx: &App) -> Option<Name> {
        typed_name(&self.name, cx).filter(|typed| *typed != self.saved(cx))
    }

    fn is_changed(&self, cx: &App) -> bool {
        self.name.read(cx).value().as_ref() != self.saved(cx).as_str()
    }

    fn show_saved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let saved = self.saved(cx).as_str().to_owned();
        self.refused_empty = false;
        self.name
            .update(cx, |name, cx| name.set_value(saved, window, cx));
        cx.notify();
    }

    fn store(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(name) = typed_name(&self.name, cx) else {
            return false;
        };
        self.front.act(cx, |front| front.core.set_name(name));
        self.show_saved(window, cx);
        true
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.store(window, cx) {
            window.focus(&self.rest, cx);
        } else {
            self.refused_empty = true;
            cx.notify();
        }
    }

    fn left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.store(window, cx) {
            self.show_saved(window, cx);
        }
    }

    fn back_out(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.is_changed(cx) && !self.refused_empty {
            return false;
        }
        self.show_saved(window, cx);
        window.focus(&self.rest, cx);
        true
    }
}

impl Render for Profile {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let saved = self.saved(cx);
        let shown = typed_name(&self.name, cx).unwrap_or(saved);
        let face = face_of(shown.as_str(), &self.front, cx);
        let no_animal = self.front.read(cx).core.config.avatar == Avatar::None;
        let writing = self.name.focus_handle(cx).is_focused(window);
        let to_save = writing && self.unsaved(cx).is_some();
        let cell = (pane_width(window) / ACROSS as f32).min(LARGEST_CELL);
        let enter = Pressable::new("accept-name")
            .focusable(false)
            .accessibility_label("Enter")
            .h(theme::CONTROL_COMPACT)
            .px(theme::SPACE_S)
            .rounded(theme::RADIUS_TINY)
            .bg(c.accent)
            .hover(|cap| cap.bg(c.accent_hover))
            .text_size(theme::TINY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c.on_accent)
            .on_click(cx.listener(|profile, _, window, cx| profile.accept(window, cx)))
            .child("Enter");
        div()
            .flex()
            .flex_col()
            .gap(theme::SPACE_XL)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_L)
                    .child(avatar(&face, PORTRAIT, false, cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(theme::SPACE_XS)
                            .on_key_down(cx.listener(
                                |profile, event: &KeyDownEvent, window, cx| {
                                    if event.keystroke.key == "escape"
                                        && profile.back_out(window, cx)
                                    {
                                        cx.stop_propagation();
                                    }
                                },
                            ))
                            .child(
                                name_input(&self.name, self.refused_empty, window, cx)
                                    .large()
                                    .text_size(theme::TITLE)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .when(to_save, |field| field.suffix(enter)),
                            )
                            .child(match self.refused_empty {
                                true => text(EMPTY, cx).text_size(theme::SMALL).text_color(c.bad),
                                false => caption("This is what the others see.", cx),
                            }),
                    ),
            )
            .child(
                section("Face", cx)
                    .child(face_picker(&self.front, &face, ACROSS, cell, cx))
                    .child(
                        div().h(theme::SPACE_L).children(
                            no_animal.then(|| caption("The first letter of your name", cx)),
                        ),
                    ),
            )
    }
}

fn pane_width(window: &Window) -> Pixels {
    let card = (window.viewport_size().width - theme::SPACE_L * 2.0).min(theme::SHEET_WIDE);
    card - theme::SPACE_XL * 2.0 - super::beside_the_pane()
}
