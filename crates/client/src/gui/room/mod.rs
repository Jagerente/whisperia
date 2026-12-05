pub(crate) mod chat;
mod host;
pub(crate) mod people;
pub(crate) mod sidebar;
pub(crate) mod stage;
pub(crate) mod tools;

use gpui_kit::{div, prelude::*, px, Context, Entity, Pixels, Point, Window};
use whisperia_proto::PeerId;

use self::{chat::ChatPane, sidebar::Sidebar, stage::Stage};
use super::{
    theme::{self, Themed},
    Front,
};
use crate::app::InRoom;

const CHAT_FITS_FROM: Pixels = px(900.0);
const CHAT_BESIDE_THE_STAGE: Pixels = px(320.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Card {
    pub line: u64,
    pub at: Point<Pixels>,
}

pub(crate) struct RoomView {
    pub stage_wanted: bool,
    pub chat_wanted: bool,
    pub chat_seen: u64,
    pub card: Option<Card>,
    pub open_person: Option<PeerId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Layout {
    pub only_pictures: bool,
    pub on_stage: bool,
    pub chat_fits: bool,
    pub chat_shown: bool,
    pub anything_shared: bool,
}

pub(crate) fn anything_shared(room: &InRoom) -> bool {
    room.watched().is_some()
        || room.share.is_some()
        || !room.ending.is_empty()
        || room.peers.iter().any(|peer| peer.share.is_some())
}

impl RoomView {
    pub(crate) fn layout(&self, front: &Front, window: &Window) -> Layout {
        let room = front.core.room();
        let watching = room.is_some_and(|room| room.watched().is_some());
        let anything_shared = room.is_some_and(anything_shared);
        let on_stage = anything_shared && (self.stage_wanted || watching);
        let only_pictures = front.ui.full_screen && watching;
        let chat_fits = window.viewport_size().width >= CHAT_FITS_FROM;
        Layout {
            only_pictures,
            on_stage,
            chat_fits,
            chat_shown: !on_stage || (self.chat_wanted && !only_pictures && chat_fits),
            anything_shared,
        }
    }

    pub(crate) fn unread(&self, front: &Front, window: &Window) -> u64 {
        match (self.layout(front, window).chat_shown, front.core.room()) {
            (false, Some(room)) => room.chat.heard().saturating_sub(self.chat_seen),
            _ => 0,
        }
    }
}

pub(crate) struct RoomPage {
    front: Entity<Front>,
    view: Entity<RoomView>,
    sidebar: Entity<Sidebar>,
    stage: Entity<Stage>,
    chat: Entity<ChatPane>,
}

impl RoomPage {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let heard = front
            .read(cx)
            .core
            .room()
            .map_or(0, |room| room.chat.heard());
        let view = cx.new(|_| RoomView {
            stage_wanted: true,
            chat_wanted: true,
            chat_seen: heard,
            card: None,
            open_person: None,
        });
        cx.observe(&view, |_, _, cx| cx.notify()).detach();
        let sidebar = cx.new(|cx| Sidebar::new(front.clone(), view.clone(), window, cx));
        let stage = cx.new(|cx| Stage::new(front.clone(), view.clone(), window, cx));
        let chat = cx.new(|cx| ChatPane::new(front.clone(), view.clone(), window, cx));
        Self {
            front,
            view,
            sidebar,
            stage,
            chat,
        }
    }

    fn see_the_chat(&mut self, layout: Layout, cx: &mut Context<Self>) {
        let heard = self
            .front
            .read(cx)
            .core
            .room()
            .map_or(0, |room| room.chat.heard());
        if layout.chat_shown && self.view.read(cx).chat_seen != heard {
            self.view.update(cx, |view, _| view.chat_seen = heard);
        }
    }
}

impl Render for RoomPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let layout = self.view.read(cx).layout(self.front.read(cx), window);
        self.see_the_chat(layout, cx);
        let card = self.view.read(cx).card;
        let settings_open = self.front.read(cx).ui.settings.is_some();
        let beside = layout.on_stage && layout.chat_shown;
        let under_the_chrome = match layout.only_pictures {
            true => px(0.0),
            false => theme::CHROME,
        };
        div()
            .size_full()
            .relative()
            .flex()
            .when(!layout.only_pictures, |page| {
                page.child(
                    div()
                        .w(theme::SIDEBAR)
                        .h_full()
                        .flex_none()
                        .pt(under_the_chrome)
                        .bg(c.surface)
                        .child(self.sidebar.clone()),
                )
            })
            .when(layout.on_stage, |page| {
                page.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .pt(under_the_chrome)
                        .child(self.stage.clone()),
                )
            })
            .when(layout.chat_shown, |page| {
                page.child(
                    div()
                        .h_full()
                        .min_w_0()
                        .pt(under_the_chrome)
                        .map(|pane| match beside {
                            true => pane.w(CHAT_BESIDE_THE_STAGE).flex_none().bg(c.surface),
                            false => pane.flex_1(),
                        })
                        .child(
                            div()
                                .relative()
                                .size_full()
                                .child(self.chat.clone())
                                .when(layout.anything_shared && !layout.on_stage, |pane| {
                                    pane.child(stage::show_what_is_shared(&self.view, cx))
                                }),
                        ),
                )
            })
            .when_some(
                card.filter(|_| !layout.only_pictures && !settings_open),
                |page, card| {
                    page.child(people::person_card(
                        &self.front,
                        &self.view,
                        card,
                        window,
                        cx,
                    ))
                },
            )
    }
}
