use gpui_kit::{
    component::{
        button::{Button, ButtonVariants},
        input::Textarea,
        Disableable,
    },
    div,
    prelude::*,
    px, AnyElement, Context, Focusable, KeyDownEvent, Pixels, Window,
};
use whisperia_proto::control::{ChatText, MAX_CHAT_CHARS};

use super::{ChatPane, COLUMN};
use crate::gui::{
    assets::Icon,
    theme::{self, Themed},
    widgets::{icon, text, tip, Field},
    words::counted,
};

const SAID_FROM: usize = 40;
const SEND: Pixels = px(28.0);
const SEND_INSET: Pixels = px(4.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fits {
    Nothing,
    Easily,
    Nearly(usize),
    Not(usize),
}

pub(super) fn fits(typed: &str) -> Fits {
    let written = ChatText::chars_written(typed);
    match written {
        0 => Fits::Nothing,
        written if written > MAX_CHAT_CHARS => Fits::Not(written - MAX_CHAT_CHARS),
        written if MAX_CHAT_CHARS - written <= SAID_FROM => Fits::Nearly(MAX_CHAT_CHARS - written),
        _ => Fits::Easily,
    }
}

pub(super) fn can_be_sent(typed: &str) -> bool {
    matches!(fits(typed), Fits::Easily | Fits::Nearly(_))
}

fn in_words(fits: Fits) -> Option<String> {
    match fits {
        Fits::Nothing | Fits::Easily => None,
        Fits::Nearly(left) => Some(counted(left, "character left", "characters left")),
        Fits::Not(over) => Some(counted(over, "character too many", "characters too many")),
    }
}

impl ChatPane {
    pub(super) fn field(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let c = *cx.c();
        let typed = self.field.read(cx).value();
        let fits = fits(&typed);
        let too_long = matches!(fits, Fits::Not(_));
        let sendable = can_be_sent(&typed);
        let focused = self.field.focus_handle(cx).is_focused(window);
        let said = in_words(fits).map(|said| {
            text(said, cx)
                .text_size(theme::TINY)
                .text_color(if too_long { c.bad } else { c.text_faint })
                .text_right()
        });
        div()
            .flex()
            .flex_none()
            .justify_center()
            .px(theme::SPACE_L)
            .pt(theme::SPACE_XS)
            .pb(theme::SPACE_L)
            .child(
                div()
                    .w_full()
                    .max_w(COLUMN)
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_XS)
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(theme::SPACE_XS)
                            .pr(SEND_INSET)
                            .rounded(theme::RADIUS)
                            .field_look(focused, too_long, cx)
                            .on_key_down(cx.listener(|pane, event: &KeyDownEvent, window, cx| {
                                if event.keystroke.key == "escape" {
                                    window.focus(&pane.focus, cx);
                                    cx.stop_propagation();
                                }
                            }))
                            .child(
                                div().flex_1().min_w_0().child(
                                    Textarea::new(&self.field)
                                        .aria_label("Message")
                                        .bordered(false)
                                        .bg(gpui_kit::transparent_black()),
                                ),
                            )
                            .child(
                                div().pb(SEND_INSET).child(
                                    tip("Send").at_the_end().over(
                                        "send-tip",
                                        Button::new("send")
                                            .when(sendable, |send| send.primary())
                                            .when(!sendable, |send| send.ghost())
                                            .accessibility_label("Send")
                                            .disabled(!sendable)
                                            .size(SEND)
                                            .rounded_full()
                                            .child(icon(
                                                Icon::Send,
                                                theme::ICON_SMALL,
                                                if sendable { c.on_accent } else { c.text_faint },
                                            ))
                                            .on_click(cx.listener(|pane, _, window, cx| {
                                                pane.send(window, cx)
                                            })),
                                    ),
                                ),
                            ),
                    )
                    .children(said),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_fits_until_it_is_longer_than_the_server_takes() {
        assert_eq!(fits("  \n "), Fits::Nothing);
        assert_eq!(fits("hi"), Fits::Easily);
        assert_eq!(fits(&"a".repeat(MAX_CHAT_CHARS - 41)), Fits::Easily);
        assert_eq!(fits(&"a".repeat(MAX_CHAT_CHARS - 40)), Fits::Nearly(40));
        assert_eq!(fits(&"a".repeat(MAX_CHAT_CHARS)), Fits::Nearly(0));
        assert_eq!(fits(&"a".repeat(MAX_CHAT_CHARS + 1)), Fits::Not(1));
    }

    #[test]
    fn only_spaces_around_a_message_do_not_count() {
        let padded = format!("  {}\n\n", "a".repeat(MAX_CHAT_CHARS));
        assert_eq!(fits(&padded), Fits::Nearly(0));
    }

    #[test]
    fn nothing_and_too_much_cannot_be_sent() {
        assert!(!can_be_sent(""));
        assert!(!can_be_sent(" \n"));
        assert!(can_be_sent("hi"));
        assert!(can_be_sent(&"a".repeat(MAX_CHAT_CHARS)));
        assert!(!can_be_sent(&"a".repeat(MAX_CHAT_CHARS + 1)));
    }

    #[test]
    fn the_last_characters_are_counted_in_words() {
        assert_eq!(in_words(Fits::Easily), None);
        assert_eq!(
            in_words(Fits::Nearly(40)).as_deref(),
            Some("40 characters left")
        );
        assert_eq!(
            in_words(Fits::Nearly(1)).as_deref(),
            Some("1 character left")
        );
        assert_eq!(
            in_words(Fits::Not(12)).as_deref(),
            Some("12 characters too many")
        );
    }
}
