mod embed;
mod field;
pub(crate) mod lines;
mod reading;
mod row;
mod written;

use std::{collections::HashMap, time::Duration};

use gpui_kit::{
    base::{Button as Pressable, TestSupportExt, TextSelection},
    component::{
        input::{Copy, InputEvent, TextareaState},
        scroll::ScrollableElement,
    },
    div, list,
    prelude::*,
    px, AnyElement, AsyncApp, Context, Entity, FocusHandle, FontWeight, ListAlignment, ListState,
    Pixels, Role, Subscription, Task, WeakEntity, Window,
};

use whisperia_proto::control::RoomName;

use self::{embed::Pictures, field::can_be_sent, lines::Marks, reading::Reading};
use super::RoomView;
use crate::{
    app::{ChatLine, InRoom, Line},
    gui::{
        assets::Icon,
        theme::{self, Themed},
        widgets::{caption, icon},
        words::counted,
        Act, Core, Front,
    },
};

const COLUMN: Pixels = px(760.0);
const LINE: Pixels = px(20.0);
const MEASURED_AHEAD: Pixels = px(400.0);
const NEAR_THE_END: Pixels = theme::SPACE_XL;
const MOST_LINES_TYPED: usize = 6;
const COPIED_MARK: Duration = Duration::from_millis(1500);
const NEWS: Pixels = px(30.0);

pub(crate) struct ChatPane {
    front: Entity<Front>,
    view: Entity<RoomView>,
    list: ListState,
    marks: Marks,
    previews: HashMap<u64, usize>,
    reading: Reading,
    room: Option<RoomName>,
    pictures: Pictures,
    on_the_side: bool,
    field: Entity<TextareaState>,
    focus: FocusHandle,
    copied: Option<u64>,
    copied_mark: Option<Task<()>>,
    _heard: [Subscription; 3],
}

fn placeholder(room: Option<&RoomName>) -> String {
    match room {
        Some(room) => format!("Message {room}"),
        None => "Message".to_owned(),
    }
}

fn previews_shown(core: &Core, room: &InRoom, line: &ChatLine) -> usize {
    match &line.what {
        Line::Said(said) => said
            .message
            .links()
            .filter(|url| room.chat.shows_preview(line.number, url))
            .filter(|url| core.preview_of(url).is_some())
            .count(),
        Line::Note { .. } => 0,
    }
}

impl ChatPane {
    pub(crate) fn new(
        front: Entity<Front>,
        view: Entity<RoomView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (reading, room, draft) = match front.read(cx).core.room() {
            Some(room) => (
                Reading::all_of(room.chat.lines()),
                Some(room.name.clone()),
                room.chat.draft().to_owned(),
            ),
            None => (Reading::default(), None, String::new()),
        };
        let field = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, MOST_LINES_TYPED)
                .submit_on_enter(true)
                .placeholder(placeholder(room.as_ref()))
                .default_value(draft)
        });
        let typed =
            cx.subscribe_in(
                &field,
                window,
                |pane, _, event: &InputEvent, window, cx| match event {
                    InputEvent::PressEnter { shift: false, .. } => pane.send(window, cx),
                    InputEvent::Change => {
                        let typed = pane.field.read(cx).value();
                        pane.front
                            .update(cx, |front, _| front.core.keep_chat_draft(&typed));
                        cx.notify();
                    }
                    _ => {}
                },
            );
        let heard = cx.observe_in(&front, window, |pane, _, window, cx| {
            let shown = pane.is_shown(window, cx);
            pane.hear(shown, window, cx);
        });
        let let_go = cx.on_release(|pane, cx| {
            for picture in pane.pictures.let_go() {
                cx.drop_image(picture, None);
            }
        });
        let mut pane = Self {
            front,
            view,
            list: ListState::new(0, ListAlignment::Bottom, MEASURED_AHEAD),
            marks: Marks::default(),
            previews: HashMap::new(),
            reading,
            room,
            pictures: Pictures::default(),
            on_the_side: false,
            field,
            focus: cx.focus_handle(),
            copied: None,
            copied_mark: None,
            _heard: [typed, heard, let_go],
        };
        pane.hear(true, window, cx);
        pane
    }

    fn is_shown(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.view
            .read(cx)
            .layout(self.front.read(cx), window)
            .chat_shown
    }

    fn at_the_end(&self) -> bool {
        let count = self.list.item_count();
        if self.list.logical_scroll_top().item_ix >= count {
            return true;
        }
        let last = count
            .checked_sub(1)
            .and_then(|last| self.list.bounds_for_item(last));
        last.is_some_and(|last| {
            last.bottom() - self.list.viewport_bounds().bottom() <= NEAR_THE_END
        })
    }

    fn measure_again(&self, number: Option<u64>) {
        if let Some(at) = number.and_then(|number| self.marks.index_of(number)) {
            self.list.remeasure_items(at..at + 1);
        }
    }

    fn read(&mut self, with: impl FnOnce(&mut Reading)) {
        let before = self.reading.divider();
        with(&mut self.reading);
        let after = self.reading.divider();
        if before != after {
            self.measure_again(before);
            self.measure_again(after);
        }
    }

    fn hear(&mut self, looking: bool, window: &mut Window, cx: &mut Context<Self>) {
        let front = self.front.clone();
        let core = &front.read(cx).core;
        let Some(room) = core.room() else {
            return;
        };
        let lines = room.chat.lines();
        let another = (self.room.as_ref() != Some(&room.name))
            .then(|| (room.name.clone(), room.chat.draft().to_owned()));
        if another.is_some() {
            self.marks = Marks::default();
        }
        let following = looking && self.at_the_end();
        let known = self.marks.len();
        let change = self.marks.follow(lines);
        if change.anew || another.is_some() {
            self.list.reset(lines.len());
            self.previews.clear();
            self.reading = Reading::all_of(lines);
        } else {
            self.list.splice(0..change.removed, 0);
            let kept = known - change.removed;
            self.list.splice(kept..kept, change.added);
            if change.first_changed {
                self.list.remeasure_items(0..1);
            }
        }
        if change.removed > 0 {
            let marks = &self.marks;
            self.previews
                .retain(|number, _| marks.index_of(*number).is_some());
        }
        for at in self.marks.with_links() {
            let Some(line) = lines.get(at) else {
                continue;
            };
            let shown = previews_shown(core, room, line);
            if self.previews.insert(line.number, shown) != Some(shown) {
                self.list.remeasure_items(at..at + 1);
            }
        }
        self.read(|reading| reading.heard(lines, following));
        if following && change.added > 0 {
            self.list.scroll_to_end();
        }
        if !looking {
            for picture in self.pictures.let_go() {
                cx.drop_image(picture, Some(window));
            }
        }
        if let Some((room, draft)) = another {
            let asks = placeholder(Some(&room));
            self.room = Some(room);
            self.field.update(cx, |field, cx| {
                field.set_placeholder(asks, window, cx);
                field.set_value(draft, window, cx);
            });
        }
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.field.read(cx).value();
        if !can_be_sent(&typed) {
            return;
        }
        self.front.act(cx, |front| front.core.send_chat(&typed));
        self.field.update(cx, |field, cx| {
            field.set_value("", window, cx);
            field.focus(window, cx);
        });
        self.hear(true, window, cx);
        let front = self.front.clone();
        if let Some(room) = front.read(cx).core.room() {
            self.read(|reading| reading.sent(room.chat.lines()));
        }
        self.list.scroll_to_end();
        cx.notify();
    }

    fn show_the_newest(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.list.scroll_to_end();
        self.hear(true, window, cx);
        cx.notify();
    }

    fn copy(&mut self, number: u64, cx: &mut Context<Self>) {
        let front = self.front.clone();
        let said = front.read(cx).core.room().and_then(|room| {
            let line = room.chat.lines().get(self.marks.index_of(number)?)?;
            Some(line.text().to_owned())
        });
        let Some(said) = said else {
            return;
        };
        self.front.act(cx, |front| front.core.copy(&said));
        self.copied = Some(number);
        self.copied_mark = Some(cx.spawn(
            async move |pane: WeakEntity<Self>, cx: &mut AsyncApp| {
                cx.background_executor().timer(COPIED_MARK).await;
                let _ = pane.update(cx, |pane, cx| {
                    pane.copied = None;
                    cx.notify();
                });
            },
        ));
        cx.notify();
    }

    fn copy_selected(&mut self, _: &Copy, window: &mut Window, cx: &mut Context<Self>) {
        let selected = TextSelection::selected_text(window, cx);
        if selected.trim().is_empty() {
            cx.propagate();
            return;
        }
        self.front.act(cx, |front| front.core.copy(&selected));
    }

    fn news(&self, unread: usize, cx: &Context<Self>) -> AnyElement {
        let c = *cx.c();
        let button = match unread {
            0 => Pressable::new("newest")
                .accessibility_label("Newest messages")
                .size(NEWS)
                .justify_center()
                .bg(c.menu)
                .hover(|button| button.bg(c.menu_hover))
                .child(icon(Icon::Down, theme::ICON_SMALL, c.text_dim)),
            unread => Pressable::new("news")
                .accessibility_label(counted(unread, "new message", "new messages"))
                .h(NEWS)
                .gap(theme::SPACE_XS)
                .px(theme::SPACE_M)
                .bg(c.accent)
                .hover(|button| button.bg(c.accent_hover))
                .text_size(theme::SMALL)
                .text_color(c.on_accent)
                .font_weight(FontWeight::SEMIBOLD)
                .child(counted(unread, "new message", "new messages"))
                .child(icon(Icon::Down, theme::ICON_MARK, c.on_accent)),
        };
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(theme::SPACE_S)
            .flex()
            .justify_center()
            .child(
                button
                    .focusable(false)
                    .flex()
                    .items_center()
                    .rounded_full()
                    .shadow_md()
                    .cursor_pointer()
                    .on_click(cx.listener(|pane, _, window, cx| pane.show_the_newest(window, cx))),
            )
            .into_any_element()
    }
}

impl Render for ChatPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.hear(true, window, cx);
        for picture in self.pictures.let_go_of_the_unseen() {
            cx.drop_image(picture, Some(window));
        }
        let c = *cx.c();
        let front = self.front.read(cx);
        self.on_the_side = self.view.read(cx).layout(front, window).on_stage;
        let lines = front.core.room().map_or(&[][..], |room| room.chat.lines());
        let empty = lines.is_empty();
        let unread = self.reading.unread(lines);
        let away = !self.at_the_end();
        let messages = div()
            .id("messages")
            .role(Role::Log)
            .aria_label("Messages")
            .test_support()
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::copy_selected))
            .relative()
            .flex_1()
            .min_h_0()
            .pb(theme::SPACE_S)
            .child(list(self.list.clone(), cx.processor(Self::row)).size_full())
            .vertical_scrollbar(&self.list)
            .when(empty, |messages| {
                messages.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_end()
                        .gap(theme::SPACE_S)
                        .pb(theme::SPACE_XL)
                        .child(icon(Icon::Chat, px(28.0), c.text_faint))
                        .child(caption("Messages to the room appear here.", cx)),
                )
            })
            .when(away, |messages| messages.child(self.news(unread, cx)));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(messages)
            .child(self.field(window, cx))
    }
}
