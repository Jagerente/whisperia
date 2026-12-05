use chrono::Local;
use gpui_kit::{
    base::{Button as Pressable, TestTextExt},
    component::{
        button::{Button, ButtonVariants},
        Sizable,
    },
    div,
    prelude::*,
    AnyElement, ClickEvent, Context, FontWeight, Hsla, Pixels, SharedString, Window,
};

use super::{
    embed::{embed, Embed},
    lines::{day_in_words, sender_of, time_of, Sender, Standing},
    written::Written,
    ChatPane, COLUMN, LINE,
};
use crate::{
    app::{About, ChatLine, InRoom, Line, Said},
    gui::{
        assets::Icon,
        room::Card,
        theme::{self, Colours, Themed},
        widgets::{avatar, heading, icon, note, text, tip},
        words, Act,
    },
};

const BETWEEN_GROUPS: Pixels = theme::SPACE_L;
const WITHIN_A_GROUP: Pixels = theme::SPACE_XS;
const BEFORE_A_NOTE: Pixels = theme::SPACE_M;
const GONE: f32 = 0.45;
const SELECTED: f32 = 0.3;

fn shape_of(about: About) -> Icon {
    match about {
        About::Joined => Icon::PersonPlus,
        About::Left => Icon::Leave,
        About::Kicked => Icon::Close,
        About::Host => Icon::Crown,
        About::Locked => Icon::Lock,
        About::Unlocked => Icon::Unlock,
        About::Size => Icon::Person,
        About::Sharing => Icon::Screen,
        About::StoppedSharing => Icon::ScreenOff,
        About::Renamed => Icon::Edit,
    }
}

fn tint_of(about: About, c: &Colours) -> Hsla {
    match about {
        About::Joined | About::Sharing => c.good,
        About::Kicked => c.bad,
        About::Host => c.gold,
        _ => c.text_faint,
    }
}

fn divider(
    said: impl Into<SharedString>,
    colour: Hsla,
    weight: FontWeight,
    cx: &Context<ChatPane>,
) -> AnyElement {
    let rule = || div().flex_1().h(gpui_kit::px(1.0)).bg(colour.opacity(0.5));
    div()
        .flex()
        .items_center()
        .gap(theme::SPACE_M)
        .pt(BETWEEN_GROUPS)
        .child(rule())
        .child(
            text(said, cx)
                .text_size(theme::TINY)
                .text_color(colour)
                .font_weight(weight),
        )
        .child(rule())
        .into_any_element()
}

impl ChatPane {
    pub(super) fn row(&mut self, at: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let c = *cx.c();
        let front = self.front.clone();
        let core = &front.read(cx).core;
        let found = core.room().and_then(|room| {
            let line = room.chat.lines().get(at)?;
            Some((room, line, self.marks.at(at)?))
        });
        let Some((room, line, mark)) = found else {
            return div().into_any_element();
        };
        let day = mark.new_day.then(|| {
            let day = day_in_words(line.at.date_naive(), Local::now().date_naive());
            divider(day, c.text_faint, FontWeight::NORMAL, cx)
        });
        let news = (self.reading.divider() == Some(line.number))
            .then(|| divider("New", c.accent, FontWeight::SEMIBOLD, cx));
        let body = match (&line.what, mark.standing) {
            (Line::Said(said), Standing::Later { .. }) if news.is_some() => {
                self.said(room, line, said, Standing::Head, cx)
            }
            (Line::Said(said), standing) => self.said(room, line, said, standing, cx),
            (Line::Note { about, text: told }, standing) => {
                let after_a_note = standing == Standing::Note { after_a_note: true };
                div()
                    .flex()
                    .gap(theme::SPACE_M)
                    .pt(if after_a_note {
                        WITHIN_A_GROUP
                    } else {
                        BEFORE_A_NOTE
                    })
                    .child(
                        div()
                            .w(theme::CHAT_AVATAR)
                            .h(LINE)
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon(
                                shape_of(*about),
                                theme::ICON_MARK,
                                tint_of(*about, &c),
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x(theme::SPACE_S)
                            .line_height(LINE)
                            .child(
                                text(told.clone(), cx)
                                    .text_size(theme::SMALL)
                                    .text_color(c.text_dim),
                            )
                            .child(note(time_of(line.at), cx).flex_none()),
                    )
                    .into_any_element()
            }
        };
        div()
            .id(("line", line.number as usize))
            .w_full()
            .flex()
            .justify_center()
            .px(theme::SPACE_L)
            .child(
                div()
                    .w_full()
                    .max_w(COLUMN)
                    .flex()
                    .flex_col()
                    .children(day)
                    .children(news)
                    .child(body),
            )
            .into_any_element()
    }

    fn said(
        &mut self,
        room: &InRoom,
        line: &ChatLine,
        said: &Said,
        standing: Standing,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = *cx.c();
        let number = line.number;
        let time = time_of(line.at);
        let head = standing == Standing::Head;
        let group = SharedString::from(format!("line-{number}"));
        let face = words::face(said.who.as_str(), said.avatar);
        let here = |id| room.peers.iter().any(|peer| peer.id == id);
        let gone = sender_of(said, here) == Sender::Gone;
        let show_sender = || {
            let view = self.view.clone();
            move |event: &ClickEvent, _: &mut Window, cx: &mut gpui_kit::App| {
                let at = event.position();
                view.update(cx, |view, cx| {
                    view.card = Some(Card { line: number, at });
                    cx.notify();
                });
            }
        };
        let gutter = div().w(theme::CHAT_AVATAR).flex_none();
        let gutter = match standing {
            Standing::Head => gutter.child(
                Pressable::new("sender")
                    .accessibility_label(format!("{}, {time}", face.name))
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|picture| picture.bg(c.raised_hover))
                    .on_click(show_sender())
                    .child(
                        avatar(&face, theme::CHAT_AVATAR, false, cx)
                            .when(gone, |picture| picture.opacity(GONE)),
                    ),
            ),
            Standing::Later { stamped: true } => {
                gutter.child(note(time.clone(), cx).line_height(LINE).text_center())
            }
            _ => gutter,
        };
        let name = head.then(|| {
            div()
                .flex()
                .items_baseline()
                .gap(theme::SPACE_S)
                .child(
                    heading(face.name.clone(), cx)
                        .id("name")
                        .min_w_0()
                        .truncate()
                        .cursor_pointer()
                        .hover(|name| name.text_color(c.link))
                        .on_click(show_sender()),
                )
                .child(note(time, cx).flex_none())
        });
        let opening = self.front.clone();
        let written = Written::new(
            "said",
            &said.message,
            number,
            c.link,
            c.accent.opacity(SELECTED),
            move |url, _, cx| {
                let address = url.as_str().to_owned();
                opening.act(cx, |front| front.core.open_link(&address));
            },
        )
        .test_text(SharedString::new(said.message.text()));
        let mut embeds: Vec<AnyElement> = Vec::new();
        let mut shown = Vec::new();
        for (place, url) in said.message.links().enumerate() {
            if shown.contains(&url) || !room.chat.shows_preview(number, url) {
                continue;
            }
            let Some(preview) = self.front.read(cx).core.preview_of(url) else {
                continue;
            };
            shown.push(url);
            let image = self.pictures.of(url, preview);
            embeds.push(embed(
                Embed {
                    line: number,
                    place,
                    url,
                    preview,
                    image,
                    on_the_side: self.on_the_side,
                },
                &self.front,
                cx,
            ));
        }
        let copied = self.copied == Some(number);
        let between = if head { BETWEEN_GROUPS } else { WITHIN_A_GROUP };
        let plate = c.menu;
        div()
            .group(group.clone())
            .relative()
            .flex()
            .gap(theme::SPACE_M)
            .pt(between)
            .child(gutter)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_XXS)
                    .children(name)
                    .child(div().w_full().line_height(LINE).child(written))
                    .children(
                        embeds
                            .into_iter()
                            .map(|embed| div().pt(theme::SPACE_XS).child(embed)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top(between)
                    .right_0()
                    .rounded(theme::RADIUS_SMALL)
                    .bg(plate)
                    .shadow_sm()
                    .when(!copied, |plate| {
                        plate
                            .opacity(0.0)
                            .group_hover(group, |plate| plate.opacity(1.0))
                    })
                    .child(
                        tip(if copied { "Copied" } else { "Copy" })
                            .at_the_end()
                            .over(
                                "copy-tip",
                                Button::new("copy")
                                    .ghost()
                                    .xsmall()
                                    .accessibility_label(format!(
                                        "Copy the message: {}",
                                        said.message.text()
                                    ))
                                    .child(if copied {
                                        icon(Icon::Check, theme::ICON_MARK, c.good)
                                    } else {
                                        icon(Icon::Copy, theme::ICON_MARK, c.text_dim)
                                    })
                                    .on_click(
                                        cx.listener(move |pane, _, _, cx| pane.copy(number, cx)),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
}
