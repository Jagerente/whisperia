use std::sync::atomic::Ordering;

use gpui_kit::{
    anchored,
    base::{Button as Pressable, TestSupportExt},
    component::{
        button::{Button, ButtonVariants},
        Sizable,
    },
    deferred, div, point,
    prelude::*,
    px, relative, AnyElement, App, ClickEvent, Div, Entity, FontWeight, Hsla, KeyDownEvent, Pixels,
    Role, Window,
};
use whisperia_proto::PeerId;

use super::{Card, RoomView};
use crate::{
    app::{Line, Stage},
    config::GAIN_RANGE_DB,
    gui::{
        assets::Icon,
        audio::UNITY_DB,
        theme::{self, Themed},
        widgets::{
            avatar, caption, heading, icon, lit, ring, sign, slider, text, tip, Borrowed, Slider,
        },
        words::{self, Face},
        Act, Core, Front, SettingsPart,
    },
};

const AVATAR: Pixels = px(34.0);
const HEAD: Pixels = px(46.0);
const LIVE_WIDTH: Pixels = px(40.0);
const LIVE_HEIGHT: Pixels = px(20.0);
const VOLUME_CAPTION: Pixels = px(78.0);
const READING: Pixels = px(46.0);
const LINE: Pixels = px(18.0);
const SHORTEST_SLIDER: Pixels = px(48.0);
const POINTED_AT: f32 = 0.82;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Person {
    pub id: PeerId,
    pub me: bool,
    pub face: Face,
    pub host: bool,
    pub talking: bool,
    pub muted: bool,
    pub deafened: bool,
    pub showing: bool,
    pub watched: bool,
    pub watches_me: bool,
    pub screen_has_sound: bool,
    pub volume: f32,
    pub screen_volume: f32,
}

pub(crate) fn people(core: &Core) -> Vec<Person> {
    let Stage::Online(online) = &core.stage else {
        return Vec::new();
    };
    let Some(room) = &online.room else {
        return Vec::new();
    };
    let config = &core.config;
    let telemetry = core.engine.telemetry();
    let heard = telemetry.peers();
    let testing = core.is_testing_microphone();
    let silenced = online.muted || online.deafened || testing;
    let me = Person {
        id: room.me,
        me: true,
        face: words::face(online.name.as_str(), config.avatar),
        host: room.is_host(),
        talking: telemetry.mic_talking.load(Ordering::Relaxed) && !silenced,
        muted: silenced,
        deafened: online.deafened || testing,
        showing: room.share.is_some(),
        watched: false,
        watches_me: false,
        screen_has_sound: false,
        volume: 0.0,
        screen_volume: 0.0,
    };
    let others = room.peers.iter().map(|peer| Person {
        id: peer.id,
        me: false,
        face: words::face(peer.name.as_str(), peer.avatar),
        host: peer.id == room.host,
        talking: heard
            .iter()
            .any(|heard| heard.id == peer.id && heard.talking),
        muted: peer.state.muted,
        deafened: peer.state.deafened,
        showing: peer.share.is_some(),
        watched: room.is_watching(peer.id),
        watches_me: room
            .share
            .as_ref()
            .is_some_and(|share| share.viewers.contains(&peer.id)),
        screen_has_sound: peer.share.is_some_and(|share| share.sound),
        volume: config.person_volume(peer.name.as_str()),
        screen_volume: config.person_screen_volume_heard(peer.name.as_str()),
    });
    std::iter::once(me).chain(others).collect()
}

fn live_mark(cx: &App) -> Div {
    let c = cx.c();
    div()
        .w(LIVE_WIDTH)
        .h(LIVE_HEIGHT)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_TINY)
        .bg(c.bad_fill)
        .child(
            text("LIVE", cx)
                .text_size(theme::TINY)
                .text_color(c.on_accent)
                .font_weight(FontWeight::BOLD)
                .line_height(LIVE_HEIGHT),
        )
}

fn watch(front: &Entity<Front>, view: &Entity<RoomView>, sharer: PeerId, cx: &mut App) {
    view.update(cx, |view, cx| {
        view.stage_wanted = true;
        view.card = None;
        cx.notify();
    });
    front.act(cx, |front| front.core.toggle_watch(sharer));
}

pub(crate) fn person_row(
    front: &Entity<Front>,
    view: &Entity<RoomView>,
    person: &Person,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let controls = open.then(|| person_controls(front, person, window, cx));
    let c = *cx.c();
    let name = person.face.name.clone();
    let id = u32::from(person.id);
    let offered = person.showing && !person.me && !person.watched;
    let quieter = !person.me && person.volume != 0.0 && !open;
    let named = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .justify_center()
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::SPACE_S)
                .child(
                    text(name.clone(), cx)
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(LINE)
                        .truncate(),
                )
                .when(person.host, |named| {
                    named.child(sign(
                        Icon::Crown,
                        theme::ICON_MARK,
                        c.gold,
                        format!("{name} is the host"),
                    ))
                })
                .when(person.me, |named| {
                    named.child(
                        text("you", cx)
                            .text_size(theme::SMALL)
                            .text_color(c.text_faint)
                            .line_height(LINE)
                            .flex_none(),
                    )
                }),
        )
        .when(quieter, |named| {
            named.child(
                text(words::loudness(person.volume), cx)
                    .text_size(theme::TINY)
                    .text_color(c.text_dim)
                    .line_height(theme::ICON_MARK),
            )
        });
    let marks = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::SPACE_XS)
        .when(person.watches_me, |marks| {
            marks.child(sign(
                Icon::Eye,
                theme::ICON_SMALL,
                c.bad,
                format!("{name} watches your screen"),
            ))
        })
        .when(person.deafened, |marks| {
            marks.child(sign(
                Icon::SoundOff,
                theme::ICON_SMALL,
                c.bad,
                format!("{name} is deafened"),
            ))
        })
        .when(person.muted, |marks| {
            marks.child(sign(
                Icon::MicOff,
                theme::ICON_SMALL,
                c.bad,
                format!("{name} is muted"),
            ))
        })
        .when(person.showing && !offered, |marks| {
            marks.child(live_mark(cx))
        })
        .when(offered, |marks| marks.child(div().w(LIVE_WIDTH)))
        .map(|marks| match person.me {
            true => marks.child(div().w(theme::ICON_MARK)),
            false => marks.child(icon(
                if open { Icon::Down } else { Icon::Next },
                theme::ICON_MARK,
                c.text_faint,
            )),
        });
    let line = div()
        .h(HEAD)
        .w_full()
        .flex()
        .items_center()
        .gap(theme::SPACE_S)
        .px(theme::SPACE_S)
        .child(avatar(&person.face, AVATAR, person.talking, cx))
        .child(named)
        .child(marks);
    let head: AnyElement = match person.me {
        true => div()
            .id("me")
            .role(Role::Label)
            .aria_label(format!("{name} (you)"))
            .test_support()
            .child(line)
            .into_any_element(),
        false => {
            let view = view.clone();
            let person = person.id;
            Pressable::new(("person", id))
                .accessibility_label(name.clone())
                .w_full()
                .justify_start()
                .rounded(theme::RADIUS)
                .when(!open, |head| head.hover(|head| head.bg(c.raised)))
                .focus_visible(|head| lit(head, cx))
                .on_click(move |_, _, cx| {
                    view.update(cx, |view, cx| {
                        view.open_person = match view.open_person == Some(person) {
                            true => None,
                            false => Some(person),
                        };
                        cx.notify();
                    });
                })
                .child(line)
                .into_any_element()
        }
    };
    let offer = offered.then(|| {
        let front = front.clone();
        let view = view.clone();
        let sharer = person.id;
        div()
            .absolute()
            .top_0()
            .right(theme::SPACE_S + theme::ICON_MARK + theme::SPACE_XS)
            .h(HEAD)
            .flex()
            .items_center()
            .child(
                tip("Watch")
                    .at_the_end()
                    .over(
                        ("watch-tip", id),
                        Pressable::new(("watch", id))
                            .accessibility_label(format!("Watch {name}'s screen"))
                            .rounded(theme::RADIUS_TINY)
                            .hover(|mark| mark.opacity(POINTED_AT))
                            .active(|mark| mark.opacity(theme::PRESSED))
                            .focus_visible(|mark| ring(mark, cx))
                            .on_click(move |_, _, cx| watch(&front, &view, sharer, cx))
                            .child(live_mark(cx)),
                    )
                    .occlude(),
            )
    });
    div()
        .relative()
        .flex_none()
        .rounded(theme::RADIUS)
        .when(open, |row| row.bg(c.window))
        .child(head)
        .children(offer)
        .children(controls.map(|controls| controls.px(theme::SPACE_M).pb(theme::SPACE_M)))
        .into_any_element()
}

struct Turned {
    key: (&'static str, u32),
    said: &'static str,
    label: String,
    db: f32,
}

fn volume_line(
    front: &Entity<Front>,
    turned: Turned,
    set: impl Fn(&mut Core, f32) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let moving = front.clone();
    let settling = front.clone();
    let db = turned.db;
    let volume = window.use_keyed_state(turned.key, cx, |window, cx| {
        Slider::new(
            GAIN_RANGE_DB,
            move |db, _, cx| moving.act(cx, |front| set(&mut front.core, db)),
            move |_, cx| settling.act(cx, |front| front.core.save_config()),
            window,
            cx,
        )
    });
    div()
        .flex()
        .items_center()
        .gap(theme::SPACE_S)
        .child(
            caption(turned.said, cx)
                .w(VOLUME_CAPTION)
                .flex_none()
                .truncate(),
        )
        .child(
            div()
                .flex_1()
                .min_w(SHORTEST_SLIDER)
                .child(slider(&volume, turned.label, db).mark(UNITY_DB)),
        )
        .child(
            caption(words::loudness(db), cx)
                .w(READING)
                .flex_none()
                .text_right(),
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asking {
    Nothing,
    Crown,
    Kick,
}

fn person_controls(
    front: &Entity<Front>,
    person: &Person,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let name = person.face.name.clone();
    let id = person.id;
    let key = u32::from(id);
    let asking = window.use_keyed_state(("asking", key), cx, |_, _| Asking::Nothing);
    let asked = *asking.read(cx);
    let ask = |what: Asking| {
        let asking = asking.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            asking.update(cx, |asking, cx| {
                *asking = what;
                cx.notify();
            });
        }
    };
    let voice = volume_line(
        front,
        Turned {
            key: ("voice", key),
            said: "Voice",
            label: format!("Volume of {name}"),
            db: person.volume,
        },
        move |core, db| core.set_person_volume(id, db),
        window,
        cx,
    );
    let screen = (person.watched && person.screen_has_sound).then(|| {
        volume_line(
            front,
            Turned {
                key: ("screen", key),
                said: "Their screen",
                label: format!("Volume of {name}'s screen"),
                db: person.screen_volume,
            },
            move |core, db| core.set_screen_volume(id, db),
            window,
            cx,
        )
    });
    let hosting = front
        .read(cx)
        .core
        .room()
        .is_some_and(|room| room.is_host());
    let host = hosting.then(|| match asked {
        Asking::Nothing => div()
            .flex()
            .gap(theme::SPACE_S)
            .pt(theme::SPACE_XXS)
            .child(
                Button::new(("crown", key))
                    .small()
                    .label("Make host")
                    .accessibility_label(format!("Make {name} the host"))
                    .on_click(ask(Asking::Crown)),
            )
            .child(
                Button::new(("kick", key))
                    .small()
                    .label("Kick")
                    .accessibility_label(format!("Kick {name} from the room"))
                    .on_click(ask(Asking::Kick)),
            ),
        Asking::Crown | Asking::Kick => {
            let kicking = asked == Asking::Kick;
            let front = front.clone();
            let answered = asking.clone();
            let (question, keep, go, going) = match kicking {
                true => (
                    format!("Kick {name}? They can come back unless the room asks for a password."),
                    format!("Keep {name} in the room"),
                    "Kick",
                    format!("Kick {name}"),
                ),
                false => (
                    format!("Make {name} the host? Only they can hand it back."),
                    "Keep the crown".to_owned(),
                    "Make host",
                    format!("Hand the crown to {name}"),
                ),
            };
            div()
                .flex()
                .flex_col()
                .gap(theme::SPACE_S)
                .pt(theme::SPACE_XXS)
                .child(caption(question, cx))
                .child(
                    div()
                        .flex()
                        .gap(theme::SPACE_S)
                        .child(
                            Button::new(("keep", key))
                                .small()
                                .ghost()
                                .label("Cancel")
                                .accessibility_label(keep)
                                .on_click(ask(Asking::Nothing)),
                        )
                        .child(
                            Button::new(("go", key))
                                .small()
                                .map(|go| match kicking {
                                    true => go.danger(),
                                    false => go.primary(),
                                })
                                .label(go)
                                .accessibility_label(going)
                                .on_click(move |_, _, cx| {
                                    front.act(cx, |front| match kicking {
                                        true => front.core.kick(id),
                                        false => front.core.make_host(id),
                                    });
                                    answered.update(cx, |asking, cx| {
                                        *asking = Asking::Nothing;
                                        cx.notify();
                                    });
                                }),
                        ),
                )
        }
    });
    div()
        .flex()
        .flex_col()
        .gap(theme::SPACE_S)
        .child(voice)
        .children(screen)
        .children(host)
}

struct Standing {
    talking: bool,
    host: bool,
    showing: bool,
    says: &'static str,
    colour: Hsla,
}

fn card_head(face: &Face, standing: Standing, cx: &App) -> Div {
    let c = cx.c();
    div()
        .flex()
        .items_center()
        .gap(theme::SPACE_S)
        .child(avatar(face, theme::CARD_AVATAR, standing.talking, cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(theme::SPACE_XXS)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::SPACE_S)
                        .child(heading(face.name.clone(), cx).truncate())
                        .when(standing.host, |named| {
                            named.child(sign(
                                Icon::Crown,
                                theme::ICON_MARK,
                                c.gold,
                                "Host".to_owned(),
                            ))
                        })
                        .child(div().flex_1())
                        .when(standing.showing, |named| named.child(live_mark(cx))),
                )
                .child(
                    text(standing.says, cx)
                        .text_size(theme::TINY)
                        .text_color(standing.colour),
                ),
        )
}

fn put_away(view: &Entity<RoomView>, card: Card, cx: &mut App) {
    view.update(cx, |view, cx| {
        if view.card == Some(card) {
            view.card = None;
            cx.notify();
        }
    });
}

pub(crate) fn person_card(
    front: &Entity<Front>,
    view: &Entity<RoomView>,
    card: Card,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let c = *cx.c();
    let core = &front.read(cx).core;
    let said = core.room().and_then(|room| {
        room.chat
            .lines()
            .iter()
            .find(|line| line.number == card.line)
            .and_then(|line| match &line.what {
                Line::Said(said) => Some(said.clone()),
                Line::Note { .. } => None,
            })
    });
    let Some(said) = said else {
        return div().into_any_element();
    };
    let person = said
        .from
        .and_then(|sender| people(core).into_iter().find(|person| person.id == sender));
    let sender = person.as_ref().map(|person| person.id);
    if sender.is_some() && view.read(cx).open_person == sender {
        view.update(cx, |view, cx| {
            view.open_person = None;
            cx.notify();
        });
    }
    let keys = window
        .use_keyed_state(("person-card", card.line), cx, |window, cx| {
            Borrowed::take(window, cx)
        })
        .read(cx)
        .clone();
    let focus = keys.focus.clone();
    let closing = {
        let view = view.clone();
        move |window: &mut Window, cx: &mut App| {
            put_away(&view, card, cx);
            keys.give_back(window, cx);
        }
    };
    let body: Div = match &person {
        Some(person) => {
            let (says, colour) = if person.deafened {
                ("Deafened", c.bad)
            } else if person.muted {
                ("Muted", c.bad)
            } else if person.talking {
                ("Talking", c.good)
            } else {
                ("In the room", c.text_dim)
            };
            let head = card_head(
                &person.face,
                Standing {
                    talking: person.talking,
                    host: person.host,
                    showing: person.showing,
                    says,
                    colour,
                },
                cx,
            );
            let name = person.face.name.clone();
            let act = if person.me {
                let front = front.clone();
                let closing = closing.clone();
                Some(
                    Button::new("edit-profile")
                        .small()
                        .label("Edit profile")
                        .on_click(move |_, window, cx| {
                            closing(window, cx);
                            front.act(cx, |front| front.open_settings(SettingsPart::Profile));
                        }),
                )
            } else if person.showing && !person.watched {
                let front = front.clone();
                let view = view.clone();
                let sharer = person.id;
                Some(
                    Button::new("watch-screen")
                        .small()
                        .label("Watch screen")
                        .accessibility_label(format!("Watch the screen of {name}"))
                        .on_click(move |_, _, cx| watch(&front, &view, sharer, cx)),
                )
            } else {
                None
            };
            div()
                .flex()
                .flex_col()
                .gap(theme::SPACE_S)
                .child(head)
                .children(act.map(|act| div().flex().child(act)))
                .when(!person.me, |body| {
                    body.child(person_controls(front, person, window, cx))
                })
        }
        None => card_head(
            &words::face(said.who.as_str(), said.avatar),
            Standing {
                talking: false,
                host: false,
                showing: false,
                says: "Not in the room any more",
                colour: c.text_dim,
            },
            cx,
        ),
    };
    let on_escape = closing.clone();
    let outside = closing;
    deferred(
        anchored()
            .position(card.at + point(theme::SPACE_S, px(0.0)))
            .snap_to_window_with_margin(theme::SPACE_M)
            .child(
                div()
                    .id("person-card")
                    .track_focus(&focus)
                    .occlude()
                    .w(theme::POPOVER)
                    .p(theme::SPACE_M)
                    .rounded(theme::RADIUS_LARGE)
                    .bg(c.menu)
                    .shadow_lg()
                    .line_height(relative(1.3))
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key.as_str() == "escape" {
                            on_escape(window, cx);
                            cx.stop_propagation();
                        }
                    })
                    .on_mouse_down_out(move |_, window, cx| outside(window, cx))
                    .child(body),
            ),
    )
    .into_any_element()
}
