mod cards;
mod screen;

use std::time::Duration;

use gpui_kit::{
    base::TestSupportExt,
    component::button::{Button, ButtonCustomVariant, ButtonVariants},
    div,
    prelude::*,
    px, AnyElement, App, AsyncApp, Context, Entity, FontWeight, Hsla, MouseButton, MouseMoveEvent,
    Pixels, Point, Role, SharedString, Task, WeakEntity, Window,
};

use self::{cards::Tile, screen::Watched};
use super::RoomView;
use crate::{
    app::Stage as Connection,
    config::GAIN_RANGE_DB,
    gui::{
        assets::Icon,
        theme::{self, Themed},
        widgets::{icon, tip, Slider},
        words::{counted, face},
        Act, Front,
    },
    screen::policy,
};

const REST: Duration = Duration::from_secs(2);
const ROUND: Pixels = px(34.0);
const SHELF: Pixels = px(80.0);
const BADGE: Pixels = px(18.0);
const BADGE_OUT: Pixels = px(5.0);
const UNREAD_AT_MOST: u64 = 99;

#[derive(Default)]
struct Controls {
    shown: bool,
    pointed_at: bool,
    pointer: Option<Point<Pixels>>,
    stirred: bool,
    rest: Option<Task<()>>,
}

pub(crate) struct Stage {
    front: Entity<Front>,
    view: Entity<RoomView>,
    volume: Entity<Slider>,
    controls: Controls,
}

struct Shown {
    watched: Option<Watched>,
    tiles: Vec<Tile>,
}

fn shown(front: &Front) -> Shown {
    let nothing = Shown {
        watched: None,
        tiles: Vec::new(),
    };
    let Connection::Online(online) = &front.core.stage else {
        return nothing;
    };
    let Some(room) = &online.room else {
        return nothing;
    };
    let config = &front.core.config;
    let watched = room.watched().and_then(|sharer| {
        let peer = room.peer(sharer)?;
        Some(Watched {
            sharer,
            face: face(peer.name.as_str(), peer.avatar),
            sound: peer.share.is_some_and(|share| share.sound),
            minimized: peer.share.is_some_and(|share| share.minimized),
            volume: config.person_screen_volume_heard(&peer.name),
        })
    });
    let mut tiles = Vec::new();
    for peer in &room.peers {
        let Some(share) = peer.share else {
            continue;
        };
        if room.is_watching(peer.id) {
            continue;
        }
        tiles.push(Tile::Offered {
            sharer: peer.id,
            face: face(peer.name.as_str(), peer.avatar),
            minimized: share.minimized,
        });
    }
    for ending in &room.ending {
        tiles.push(Tile::Ended {
            face: face(ending.name.as_str(), ending.avatar),
        });
    }
    if let Some(share) = &room.share {
        let stream = share.handle.stream();
        tiles.push(Tile::Mine {
            label: share.label.clone(),
            sent: format!("{}, {} fps", policy::screen_detail(stream.size), stream.fps),
            minimized: share.info.minimized,
        });
    }
    Shown { watched, tiles }
}

fn columns_for(tiles: usize) -> usize {
    match tiles {
        0 | 1 => 1,
        2..=4 => 2,
        _ => 3,
    }
}

fn plate(button: Button, fill: Hsla, cx: &App) -> Button {
    let c = cx.c();
    button.custom(
        ButtonCustomVariant::new(cx)
            .color(fill)
            .foreground(c.on_stage)
            .hover(c.stage_button_lit)
            .active(c.stage_button_lit),
    )
}

fn round(
    id: &'static str,
    says: impl Into<SharedString>,
    shape: Icon,
    fill: Hsla,
    cx: &App,
) -> Button {
    plate(Button::new(id), fill, cx)
        .size(ROUND)
        .p_0()
        .rounded_full()
        .accessibility_label(says)
        .child(icon(shape, theme::ICON, cx.c().on_stage))
}

pub(crate) fn show_what_is_shared(view: &Entity<RoomView>, cx: &App) -> impl IntoElement {
    let c = cx.c();
    let view = view.clone();
    div()
        .absolute()
        .top(theme::SPACE_L)
        .right(theme::SPACE_L)
        .child(
            Button::new("show-shared")
                .accessibility_label("Show what is shared")
                .h(theme::CONTROL_SMALL)
                .px(theme::SPACE_M)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::SPACE_S)
                        .child(icon(Icon::Screen, theme::ICON_SMALL, c.text))
                        .child("Show what is shared"),
                )
                .on_click(move |_, _, cx| {
                    view.update(cx, |view, cx| {
                        view.stage_wanted = true;
                        cx.notify();
                    });
                }),
        )
}

impl Stage {
    pub(crate) fn new(
        front: Entity<Front>,
        view: Entity<RoomView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (turning, settling) = (front.clone(), front.clone());
        let volume = cx.new(|cx| {
            Slider::new(
                GAIN_RANGE_DB,
                move |db, _, cx| {
                    turning.act(cx, |front| {
                        if let Some(sharer) = front.core.room().and_then(|room| room.watched()) {
                            front.core.set_screen_volume(sharer, db);
                        }
                    })
                },
                move |_, cx| settling.act(cx, |front| front.core.save_config()),
                window,
                cx,
            )
        });
        Self {
            front,
            view,
            volume,
            controls: Controls::default(),
        }
    }

    fn pointer_moved(&mut self, to: Point<Pixels>, cx: &mut Context<Self>) {
        if self.controls.pointer == Some(to) {
            return;
        }
        self.controls.pointer = Some(to);
        self.controls.stirred = true;
        if !self.controls.shown {
            self.controls.shown = true;
            cx.notify();
        }
        if self.controls.rest.is_none() {
            self.controls.rest = Some(Self::rest(cx));
        }
    }

    fn rest(cx: &mut Context<Self>) -> Task<()> {
        let rested = cx.background_executor().timer(REST);
        cx.spawn(async move |stage: WeakEntity<Self>, cx: &mut AsyncApp| {
            rested.await;
            let _ = stage.update(cx, |stage, cx| stage.rested(cx));
        })
    }

    fn rested(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.controls.stirred) {
            self.controls.rest = Some(Self::rest(cx));
            return;
        }
        self.controls.rest = None;
        if self.controls.shown && !self.controls.pointed_at {
            self.controls.shown = false;
            cx.notify();
        }
    }

    fn pointer_left(&mut self, cx: &mut Context<Self>) {
        let shown = self.controls.shown;
        self.controls = Controls::default();
        if shown {
            cx.notify();
        }
    }

    fn corner(
        &self,
        watching: bool,
        chat_fits: bool,
        unread: u64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = *cx.c();
        let at_rest = watching && !self.controls.shown;
        let chat_wanted = self.view.read(cx).chat_wanted;
        let front = self.front.clone();
        let hiding = self.view.clone();
        let turning = self.view.clone();
        let hide = round(
            "hide-shared",
            "Hide what is shared",
            Icon::Screen,
            c.stage_plate,
            cx,
        )
        .on_click(move |_, _, cx| {
            front.act(cx, |front| front.core.stop_watching());
            hiding.update(cx, |view, cx| {
                view.stage_wanted = false;
                cx.notify();
            });
        });
        let hide = tip("Hide what is shared")
            .below()
            .at_the_end()
            .over("hide-shared-tip", hide);
        let chat = chat_fits.then(|| {
            let says = match chat_wanted {
                true => "Hide the chat",
                false => "Show the chat",
            };
            let badge = (unread > 0).then(|| {
                let figure = match unread > UNREAD_AT_MOST {
                    true => format!("{UNREAD_AT_MOST}+"),
                    false => unread.to_string(),
                };
                div()
                    .id("unread")
                    .role(Role::Label)
                    .aria_label(counted(
                        unread as usize,
                        "unread message",
                        "unread messages",
                    ))
                    .test_support()
                    .absolute()
                    .top(-BADGE_OUT)
                    .right(-BADGE_OUT)
                    .min_w(BADGE)
                    .h(BADGE)
                    .px(theme::SPACE_XS)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(c.accent)
                    .text_color(c.on_accent)
                    .text_size(theme::TINY)
                    .font_weight(FontWeight::BOLD)
                    .child(figure)
            });
            div()
                .relative()
                .when(at_rest && unread == 0, |chat| chat.opacity(0.0))
                .child(tip(says).below().at_the_end().over(
                    "chat-beside-tip",
                    round("chat-beside", says, Icon::Chat, c.stage_plate, cx).on_click(
                        move |_, _, cx| {
                            turning.update(cx, |view, cx| {
                                view.chat_wanted = !view.chat_wanted;
                                cx.notify();
                            });
                        },
                    ),
                ))
                .children(badge)
        });
        div()
            .id("stage-corner")
            .absolute()
            .top(theme::SPACE_M)
            .right(theme::SPACE_M)
            .flex()
            .gap(theme::SPACE_S)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_hover(cx.listener(|stage, over: &bool, _, _| stage.controls.pointed_at = *over))
            .child(div().when(at_rest, |hide| hide.opacity(0.0)).child(hide))
            .children(chat)
            .into_any_element()
    }

    fn offers(&self, tiles: &[Tile], cx: &App) -> AnyElement {
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .children(tiles.chunks(columns_for(tiles.len())).map(|row| {
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .children(row.iter().map(|tile| {
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .p(theme::SPACE_M)
                            .child(cards::large(&self.front, tile, cx))
                    }))
            }))
            .into_any_element()
    }

    fn shelf(&self, tiles: &[Tile], cx: &App) -> AnyElement {
        div()
            .id("shelf")
            .h(SHELF)
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .gap(theme::SPACE_M)
            .px(theme::SPACE_M)
            .overflow_x_scroll()
            .children(
                tiles
                    .iter()
                    .enumerate()
                    .map(|(at, tile)| cards::small(&self.front, at, tile, cx)),
            )
            .into_any_element()
    }
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let front = self.front.read(cx);
        let layout = self.view.read(cx).layout(front, window);
        let unread = self.view.read(cx).unread(front, window);
        let Shown { watched, tiles } = shown(front);
        let alone = layout.only_pictures;
        let watching = watched.is_some();
        if !watching {
            self.controls = Controls::default();
        }
        let main = match &watched {
            Some(watched) => self.screen(watched, alone, cx),
            None => self.offers(&tiles, cx),
        };
        let shelf = (watching && !tiles.is_empty() && !alone).then(|| self.shelf(&tiles, cx));
        let corner = (!alone).then(|| self.corner(watching, layout.chat_fits, unread, cx));
        div()
            .id("stage")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c.stage)
            .when(watching, |stage| {
                stage
                    .on_mouse_move(cx.listener(|stage, moved: &MouseMoveEvent, _, cx| {
                        stage.pointer_moved(moved.position, cx);
                    }))
                    .on_hover(cx.listener(|stage, over: &bool, _, cx| {
                        if !over {
                            stage.pointer_left(cx);
                        }
                    }))
            })
            .child(main)
            .children(shelf)
            .children(corner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_stand_side_by_side_from_two_on() {
        assert_eq!(
            [0, 1, 2, 3, 4, 5, 6, 9].map(columns_for),
            [1, 1, 2, 2, 2, 3, 3, 3]
        );
    }
}
