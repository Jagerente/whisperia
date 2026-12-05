use gpui_kit::{
    component::{
        button::{Button, ButtonVariants},
        input::{InputEvent, InputState},
        Sizable,
    },
    div,
    prelude::*,
    Context, Entity, Focusable, FontWeight, KeyDownEvent, Subscription, Window,
};

use crate::gui::{
    assets::Icon,
    pages::room_size::{room_size, seats_in_words, size_slider},
    theme::{self, Themed},
    widgets::{caption, field, quiet_button, sign, text, Borrowed, Slider, QUIET_INSET},
    words::Seats,
    Act, Front,
};

pub(crate) struct RoomPanel {
    front: Entity<Front>,
    keys: Borrowed,
    password: Entity<InputState>,
    size: Entity<Slider>,
    dragged: Option<Seats>,
    lock_shown: Option<bool>,
    _typed: Subscription,
}

impl RoomPanel {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let typed = cx.subscribe_in(
            &password,
            window,
            |panel, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => panel.set_password(window, cx),
                InputEvent::Change => cx.notify(),
                InputEvent::Blur => panel.forget_typed(window, cx),
                InputEvent::Focus => {}
            },
        );
        let moved = cx.weak_entity();
        let settled = cx.weak_entity();
        let size = cx.new(|cx| {
            size_slider(
                move |seats, window, cx| {
                    let _ = moved.update(cx, |panel, cx| panel.sized(seats, window, cx));
                },
                move |_, cx| {
                    let _ = settled.update(cx, |panel, cx| panel.size_settled(cx));
                },
                window,
                cx,
            )
        });
        Self {
            front,
            keys: Borrowed::take(window, cx),
            password,
            size,
            dragged: None,
            lock_shown: None,
            _typed: typed,
        }
    }

    fn seats(front: &Entity<Front>, cx: &Context<Self>) -> Seats {
        Seats::of(
            front
                .read(cx)
                .core
                .room()
                .and_then(|room| room.shown_limit()),
        )
    }

    pub(crate) fn let_go(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.keys.give_back(window, cx);
    }

    fn typed(&self, cx: &Context<Self>) -> bool {
        !self.password.read(cx).value().is_empty()
    }

    fn forget_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.password
            .update(cx, |password, cx| password.set_value("", window, cx));
        cx.notify();
    }

    fn drop_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.forget_typed(window, cx);
        if self.password.focus_handle(cx).is_focused(window) {
            window.focus(&self.keys.focus, cx);
        }
    }

    fn set_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.password.read(cx).value();
        if !typed.is_empty() {
            self.front.act(cx, |front| {
                front.core.set_room_password(Some(typed.as_ref()))
            });
        }
        self.drop_password(window, cx);
    }

    fn remove_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.drop_password(window, cx);
        self.front
            .act(cx, |front| front.core.set_room_password(None));
    }

    fn sized(&mut self, seats: Seats, window: &mut Window, cx: &mut Context<Self>) {
        self.dragged = Some(seats);
        self.drop_password(window, cx);
    }

    fn size_settled(&mut self, cx: &mut Context<Self>) {
        if let Some(seats) = self.dragged.take() {
            self.front
                .act(cx, |front| front.core.set_room_limit(seats.limit()));
        }
        cx.notify();
    }
}

impl Render for RoomPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let locked = self
            .front
            .read(cx)
            .core
            .room()
            .is_some_and(|room| room.locked);
        if self.lock_shown != Some(locked) {
            self.lock_shown = Some(locked);
            let invites = if locked {
                "New password"
            } else {
                "No password"
            };
            self.password.update(cx, |password, cx| {
                password.set_placeholder(invites, window, cx)
            });
        }
        let seats = self.dragged.unwrap_or_else(|| Self::seats(&self.front, cx));
        let typed = self.typed(cx);
        let lock = match locked {
            true => sign(
                Icon::Lock,
                theme::ICON_SMALL,
                c.bad,
                "The room asks for a password",
            ),
            false => sign(
                Icon::Unlock,
                theme::ICON_SMALL,
                c.text_dim,
                "The room has no password",
            ),
        };
        let field = field(&self.password, false, window, cx)
            .aria_label("Room password")
            .when(typed, |field| {
                field.suffix(
                    Button::new("set-password")
                        .primary()
                        .xsmall()
                        .label("Enter")
                        .on_click(cx.listener(|panel, _, window, cx| {
                            panel.set_password(window, cx);
                        })),
                )
            });
        let size = room_size(
            "Room size",
            &self.size,
            seats,
            caption(seats_in_words(seats), cx).text_color(c.text),
        );
        div()
            .id("room-settings")
            .track_focus(&self.keys.focus)
            .flex()
            .flex_col()
            .gap(theme::SPACE_M)
            .p(theme::SPACE_M)
            .rounded(theme::RADIUS)
            .bg(c.window)
            .on_key_down(cx.listener(|panel, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key.as_str() == "escape" && panel.typed(cx) {
                    panel.forget_typed(window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_S)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(theme::SPACE_S)
                            .child(lock)
                            .child(text("Password", cx).text_size(theme::SMALL).flex_1())
                            .when(locked, |row| {
                                row.child(
                                    quiet_button("remove-password", c.raised_hover, cx)
                                        .accessibility_label("Remove the password")
                                        .mr(-QUIET_INSET)
                                        .my(-theme::SPACE_XS)
                                        .on_click(cx.listener(|panel, _, window, cx| {
                                            panel.remove_password(window, cx);
                                        }))
                                        .child(
                                            caption("Remove", cx).font_weight(FontWeight::MEDIUM),
                                        ),
                                )
                            }),
                    )
                    .child(field),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_XS)
                    .child(text("Room size", cx).text_size(theme::SMALL))
                    .child(size),
            )
    }
}
