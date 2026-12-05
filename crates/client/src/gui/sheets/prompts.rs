use gpui_kit::{
    component::{
        button::{Button, ButtonVariants},
        input::{InputContentType, InputEvent, InputState},
        Disableable,
    },
    div,
    prelude::*,
    AnyElement, Context, Entity, FocusHandle, SharedString, Subscription, Window,
};
use whisperia_proto::control::MAX_PASSWORD_CHARS;

use crate::{
    app::Prompt,
    gui::{
        theme::{self, Themed},
        widgets::{caption, field, sheet, text},
        words::version_in_words,
        Act, Front,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asked {
    Nothing,
    Trust,
    Password { wrong: bool },
    OtherVersion,
}

impl Asked {
    fn of(front: &Front) -> Self {
        match &front.core.prompt {
            None => Asked::Nothing,
            Some(Prompt::Trust { .. }) => Asked::Trust,
            Some(Prompt::Password { wrong, .. }) => Asked::Password { wrong: *wrong },
            Some(Prompt::OtherVersion { .. }) => Asked::OtherVersion,
        }
    }
}

struct Typed {
    password: Entity<InputState>,
    _heard: Subscription,
}

impl Typed {
    fn new(window: &mut Window, cx: &mut Context<PromptSheet>) -> Self {
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .validate(|typed, _| typed.chars().count() <= MAX_PASSWORD_CHARS)
        });
        let heard = cx.subscribe(&password, |sheet, _, event: &InputEvent, cx| match event {
            InputEvent::PressEnter { .. } => sheet.answer(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            password,
            _heard: heard,
        }
    }
}

pub(crate) struct PromptSheet {
    front: Entity<Front>,
    focus: FocusHandle,
    asked: Asked,
    typed: Option<Typed>,
    _asked: Subscription,
}

impl PromptSheet {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let asked = cx.observe_in(&front, window, |sheet, _, window, cx| {
            sheet.follow(window, cx);
        });
        let mut sheet = Self {
            front,
            focus: cx.focus_handle(),
            asked: Asked::Nothing,
            typed: None,
            _asked: asked,
        };
        sheet.follow(window, cx);
        sheet
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let asked = Asked::of(self.front.read(cx));
        if asked == self.asked {
            return;
        }
        self.asked = asked;
        self.typed = match asked {
            Asked::Password { .. } => Some(Typed::new(window, cx)),
            Asked::Nothing | Asked::Trust | Asked::OtherVersion => None,
        };
        match (&self.typed, asked) {
            (Some(typed), _) => typed
                .password
                .update(cx, |password, cx| password.focus(window, cx)),
            (None, Asked::Trust | Asked::OtherVersion) => window.focus(&self.focus, cx),
            (None, Asked::Nothing | Asked::Password { .. }) => {}
        }
        cx.notify();
    }

    fn password(&self, cx: &Context<Self>) -> SharedString {
        self.typed
            .as_ref()
            .map(|typed| typed.password.read(cx).value())
            .unwrap_or_default()
    }

    fn answer(&mut self, cx: &mut Context<Self>) {
        let password = self.password(cx);
        if !password.is_empty() {
            self.front
                .act(cx, |front| front.core.answer_password(Some(&password)));
        }
    }

    fn trust(&self, server: &str, fingerprint: String, cx: &Context<Self>) -> AnyElement {
        let c = *cx.c();
        let trusting = self.front.clone();
        let refusing = self.front.clone();
        let on_enter = self.front.clone();
        sheet("This server looks different", &self.focus)
            .on_confirm(move |_, cx| on_enter.act(cx, |front| front.core.answer_trust(false)))
            .child(caption(
                format!(
                    "\"{server}\" shows a different certificate from last time. That is expected if the server was installed anew or its data folder was deleted. If not, somebody else may be answering at this address."
                ),
                cx,
            ))
            .child(
                div()
                    .h(theme::CONTROL)
                    .px(theme::SPACE_M)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_SMALL)
                    .bg(c.raised)
                    .child(
                        text(fingerprint, cx)
                            .text_size(theme::SMALL)
                            .font_family(theme::MONO)
                            .truncate(),
                    ),
            )
            .child(caption(
                "The server prints its certificate fingerprint when it starts: it should begin with these characters.",
                cx,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(theme::SPACE_S)
                    .child(
                        Button::new("trust")
                            .label("Trust the new certificate")
                            .on_click(move |_, _, cx| {
                                trusting.act(cx, |front| front.core.answer_trust(true));
                            }),
                    )
                    .child(
                        Button::new("refuse")
                            .primary()
                            .label("Do not connect")
                            .on_click(move |_, _, cx| {
                                refusing.act(cx, |front| front.core.answer_trust(false));
                            }),
                    ),
            )
            .into_any_element()
    }

    fn server_password(
        &self,
        server: &str,
        wrong: bool,
        typed: &Typed,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = *cx.c();
        let on_close = self.front.clone();
        let cancelling = self.front.clone();
        let said = match wrong {
            true => format!("That was not the password of \"{server}\". Try again."),
            false => format!("\"{server}\" asks for a password."),
        };
        sheet("Password", &self.focus)
            .on_close(move |_, cx| on_close.act(cx, |front| front.core.answer_password(None)))
            .child(caption(said, cx).when(wrong, |said| said.text_color(c.bad)))
            .child(
                field(&typed.password, wrong, window, cx)
                    .aria_label("Password")
                    .content_type(InputContentType::Password),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(theme::SPACE_S)
                    .child(Button::new("cancel").ghost().label("Cancel").on_click(
                        move |_, _, cx| {
                            cancelling.act(cx, |front| front.core.answer_password(None));
                        },
                    ))
                    .child(
                        Button::new("connect")
                            .primary()
                            .label("Connect")
                            .accessibility_label("Connect with this password")
                            .disabled(self.password(cx).is_empty())
                            .on_click(cx.listener(|sheet, _, _, cx| sheet.answer(cx))),
                    ),
            )
            .into_any_element()
    }

    fn other_version(&self, says: String, cx: &Context<Self>) -> AnyElement {
        let on_close = self.front.clone();
        let on_enter = self.front.clone();
        let closing = self.front.clone();
        sheet("Other version", &self.focus)
            .on_close(move |_, cx| on_close.act(cx, |front| front.core.close_version_prompt()))
            .on_confirm(move |_, cx| on_enter.act(cx, |front| front.core.close_version_prompt()))
            .child(caption(says, cx))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .child(
                        Button::new("ok")
                            .primary()
                            .label("OK")
                            .on_click(move |_, _, cx| {
                                closing.act(cx, |front| front.core.close_version_prompt());
                            }),
                    ),
            )
            .into_any_element()
    }
}

impl Render for PromptSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match (&self.front.read(cx).core.prompt, &self.typed) {
            (
                Some(Prompt::Trust {
                    target,
                    fingerprint,
                }),
                _,
            ) => self.trust(&target.label, fingerprint.short(), cx),
            (Some(Prompt::Password { target, wrong }), Some(typed)) => {
                self.server_password(&target.label, *wrong, typed, window, cx)
            }
            (Some(Prompt::OtherVersion { server, theirs }), _) => {
                self.other_version(version_in_words(server, *theirs), cx)
            }
            (Some(Prompt::Password { .. }), None) | (None, _) => div().into_any_element(),
        }
    }
}
