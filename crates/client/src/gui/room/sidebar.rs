use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    base::{Button as Pressable, TestSupportExt},
    component::{button::Button, scroll::ScrollableElement, ElementExt, Sizable},
    deferred, div,
    prelude::*,
    px, AnyElement, Bounds, Context, Entity, FontWeight, KeyDownEvent, MouseDownEvent, Pixels,
    Role, ScrollHandle, SharedString, Window,
};

use super::{
    host::RoomPanel,
    people::{people, person_row, Person},
    tools::{quality_colour, signal, tool, Lit, Tool},
    RoomView,
};
use crate::{
    app::{link::Quality, Stage},
    gui::{
        assets::Icon,
        audio::QuickAudio,
        theme::{self, Themed},
        widgets::{caption, heading, icon, lit, quiet_button, text, tip, Borrowed, QUIET_INSET},
        words::{self, Trouble, TroubleWith},
        Act, Front, SettingsPart,
    },
};

const ROOM_SETTINGS: Pixels = px(32.0);
const SIGNAL: Pixels = px(15.0);
const TROUBLE_ICON: Pixels = px(20.0);
const TROUBLE_TINT: f32 = 0.14;

struct Tuning {
    body: Entity<QuickAudio>,
    keys: Borrowed,
    aside: bool,
}

pub(crate) struct Sidebar {
    front: Entity<Front>,
    view: Entity<RoomView>,
    people: ScrollHandle,
    unfolded: Option<usize>,
    tuning: Option<Tuning>,
    room_settings: Option<Entity<RoomPanel>>,
    foot: Rc<Cell<Bounds<Pixels>>>,
}

struct Shown {
    room: SharedString,
    server: SharedString,
    hosting: bool,
    silent: bool,
    deaf: bool,
    sharing: bool,
    quality: Quality,
    delay: Option<f32>,
    troubles: Vec<Trouble>,
    people: Vec<Person>,
    mute_keys: String,
    deafen_keys: String,
    share_keys: String,
    settings_open: bool,
}

impl Sidebar {
    pub(crate) fn new(
        front: Entity<Front>,
        view: Entity<RoomView>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_release(|sidebar, cx| {
            if sidebar.tuning.is_some() {
                sidebar.front.act(cx, hear_no_more);
            }
        })
        .detach();
        Self {
            front,
            view,
            people: ScrollHandle::new(),
            unfolded: None,
            tuning: None,
            room_settings: None,
            foot: Rc::default(),
        }
    }

    fn shown(&self, cx: &Context<Self>) -> Option<Shown> {
        let front = self.front.read(cx);
        let core = &front.core;
        let Stage::Online(online) = &core.stage else {
            return None;
        };
        let room = online.room.as_ref()?;
        let testing = core.is_testing_microphone();
        let keys = |keys| match core.hears_hotkeys() {
            true => words::keys_in_words(keys),
            false => String::new(),
        };
        let hotkeys = &core.config.hotkeys;
        Some(Shown {
            room: SharedString::new(room.name.as_str()),
            server: SharedString::new(online.welcome.server_name.as_str()),
            hosting: room.is_host(),
            silent: online.muted || online.deafened || testing,
            deaf: online.deafened || testing,
            sharing: room.share.is_some(),
            quality: online.link.quality(),
            delay: online.link.latest().map(|look| look.rtt_ms),
            troubles: core.audio_troubles().map(words::trouble_in_words).collect(),
            people: people(core),
            mute_keys: keys(hotkeys.mute),
            deafen_keys: keys(hotkeys.deafen),
            share_keys: keys(hotkeys.share),
            settings_open: front.ui.settings.is_some(),
        })
    }

    fn tune(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tuning.is_some() {
            return self.stop_tuning(window, cx);
        }
        let front = self.front.clone();
        self.tuning = Some(Tuning {
            keys: Borrowed::take(window, cx),
            body: cx.new(|cx| QuickAudio::new(front, window, cx)),
            aside: false,
        });
        self.front.act(cx, |front| front.ui.meters_shown = true);
        cx.notify();
    }

    fn stop_tuning(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tuning) = self.tuning.take() else {
            return;
        };
        self.front.act(cx, hear_no_more);
        tuning.keys.give_back(window, cx);
        cx.notify();
    }

    fn set_up_the_room(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.room_settings.take() {
            Some(panel) => panel.update(cx, |panel, cx| panel.let_go(window, cx)),
            None => {
                let front = self.front.clone();
                self.room_settings = Some(cx.new(|cx| RoomPanel::new(front, window, cx)));
            }
        }
        cx.notify();
    }

    fn put_something_away(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.tuning.is_some() {
            self.stop_tuning(window, cx);
            return true;
        }
        if self.room_settings.is_some() {
            self.set_up_the_room(window, cx);
            return true;
        }
        self.view.update(cx, |view, cx| {
            cx.notify();
            view.open_person.take().is_some()
        })
    }

    fn open_settings(&mut self, part: SettingsPart, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_tuning(window, cx);
        self.front.act(cx, |front| front.open_settings(part));
    }

    fn connection(&self, shown: &Shown, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = *cx.c();
        let delay = shown.delay?;
        let says = match shown.quality {
            Quality::Good => c.text_dim,
            quality => quality_colour(quality, cx),
        };
        let button = Pressable::new("connection")
            .accessibility_label("Connection details")
            .flex_none()
            .h(theme::CONTROL_COMPACT)
            .px(theme::SPACE_S)
            .gap(theme::SPACE_S)
            .rounded(theme::RADIUS_SMALL)
            .hover(|pill| pill.bg(c.raised))
            .active(|pill| pill.opacity(theme::PRESSED))
            .focus_visible(|pill| lit(pill, cx))
            .on_click(cx.listener(|sidebar, _, window, cx| {
                sidebar.stop_tuning(window, cx);
                sidebar.front.act(cx, |front| front.ui.numbers_open = true);
            }))
            .child(
                div()
                    .id("signal")
                    .role(Role::Label)
                    .aria_label(format!("{} connection", shown.quality.word()))
                    .test_support()
                    .child(signal(shown.quality, SIGNAL, cx)),
            )
            .child(
                text(words::delay_in_words(delay), cx)
                    .text_size(theme::SMALL)
                    .text_color(says)
                    .font_weight(FontWeight::SEMIBOLD),
            );
        Some(
            tip("Connection")
                .over("connection-tip", button)
                .into_any_element(),
        )
    }

    fn title(&self, shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let c = *cx.c();
        let open = self.room_settings.is_some();
        let named = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(theme::SPACE_XXS)
            .child(
                text(shown.room.clone(), cx)
                    .text_size(theme::SIDE_TITLE)
                    .font_weight(FontWeight::BOLD)
                    .truncate(),
            )
            .child(caption(shown.server.clone(), cx).truncate());
        let settings = shown.hosting.then(|| {
            let button = Pressable::new("room-settings-button")
                .accessibility_label("Room settings")
                .size(ROOM_SETTINGS)
                .rounded_full()
                .map(|button| match open {
                    true => button.bg(c.raised_hover),
                    false => button.hover(|button| button.bg(c.raised_hover)),
                })
                .active(|button| button.opacity(theme::PRESSED))
                .focus_visible(|button| lit(button, cx))
                .on_click(cx.listener(|sidebar, _, window, cx| {
                    sidebar.set_up_the_room(window, cx);
                }))
                .child(icon(
                    Icon::More,
                    theme::ICON,
                    if open { c.text } else { c.text_dim },
                ));
            tip("Room settings")
                .below()
                .at_the_end()
                .over("room-settings-tip", button)
        });
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(theme::SPACE_S)
            .pt(theme::SPACE_XS)
            .pb(theme::SPACE_M)
            .pl(theme::SPACE_S + theme::SPACE_M)
            .pr(theme::SPACE_M)
            .child(named)
            .children(settings)
            .into_any_element()
    }

    fn trouble(&self, at: usize, trouble: &Trouble, cx: &mut Context<Self>) -> AnyElement {
        let c = *cx.c();
        let shape = match trouble.device {
            TroubleWith::Microphone => Icon::MicOff,
            TroubleWith::Speakers => Icon::SoundOff,
            TroubleWith::Program => Icon::VolumeOff,
        };
        let way_out = (!trouble.button.is_empty()).then(|| {
            div().flex().pt(theme::SPACE_S).child(
                Button::new(("trouble", at))
                    .small()
                    .label(trouble.button)
                    .accessibility_label(trouble.button_label)
                    .on_click(cx.listener(|sidebar, _, window, cx| {
                        sidebar.open_settings(SettingsPart::Audio, window, cx);
                    })),
            )
        });
        div()
            .flex_none()
            .flex()
            .gap(theme::SPACE_M)
            .p(theme::SPACE_M)
            .rounded(theme::RADIUS)
            .bg(c.warn.opacity(TROUBLE_TINT))
            .child(icon(shape, TROUBLE_ICON, c.warn))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_XXS)
                    .child(heading(trouble.title.clone(), cx))
                    .child(caption(trouble.caption.clone(), cx))
                    .children(way_out),
            )
            .into_any_element()
    }

    fn quick_audio(&self, tuning: &Tuning, cx: &mut Context<Self>) -> AnyElement {
        let c = *cx.c();
        let foot = self.foot.clone();
        let card = div()
            .id("quick-audio")
            .track_focus(&tuning.keys.focus)
            .occlude()
            .w_full()
            .max_h_full()
            .flex()
            .flex_col()
            .gap(theme::SPACE_M)
            .p(theme::SPACE_L)
            .rounded(theme::RADIUS_LARGE)
            .bg(c.menu)
            .shadow_lg()
            .on_mouse_down_out(
                cx.listener(move |sidebar, event: &MouseDownEvent, window, cx| {
                    if !foot.get().contains(&event.position) {
                        sidebar.stop_tuning(window, cx);
                    }
                }),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(heading("Audio", cx))
                    .child(
                        quiet_button("all-audio-settings", c.menu_hover, cx)
                            .accessibility_label("All audio settings")
                            .mr(-QUIET_INSET)
                            .on_click(cx.listener(|sidebar, _, window, cx| {
                                sidebar.open_settings(SettingsPart::Audio, window, cx);
                            }))
                            .child(caption("All settings", cx).font_weight(FontWeight::MEDIUM))
                            .child(icon(Icon::Next, theme::ICON_MARK, c.text_dim)),
                    ),
            )
            .child(
                div()
                    .id("quick-audio-body")
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(tuning.body.clone()),
            );
        deferred(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .justify_end()
                .px(theme::SPACE_M)
                .pt(theme::SPACE_M)
                .pb(theme::SPACE_S)
                .child(card),
        )
        .into_any_element()
    }

    fn foot(&self, shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let c = *cx.c();
        let tuning = self.tuning.is_some();
        let bounds = self.foot.clone();
        let troubled = |device: TroubleWith| {
            shown
                .troubles
                .iter()
                .any(|trouble| trouble.device == device)
        };
        let connection = self.connection(shown, cx);
        let audio = {
            let button = Pressable::new("quick-audio-button")
                .accessibility_label("Quick audio settings")
                .size(theme::CONTROL_COMPACT)
                .rounded(theme::RADIUS_SMALL)
                .map(|button| match tuning {
                    true => button.bg(c.raised_hover),
                    false => button.hover(|button| button.bg(c.raised_hover)),
                })
                .active(|button| button.opacity(theme::PRESSED))
                .focus_visible(|button| lit(button, cx))
                .on_click(cx.listener(|sidebar, _, window, cx| sidebar.tune(window, cx)))
                .child(icon(
                    Icon::Sliders,
                    theme::ICON,
                    if tuning { c.text } else { c.text_dim },
                ));
            tip("Audio").over("quick-audio-tip", button)
        };
        let front = self.front.clone();
        let mute = tool(
            Tool {
                id: "mute",
                label: match shown.silent {
                    true => "Unmute microphone",
                    false => "Mute microphone",
                },
                tip: tip(if shown.silent { "Unmute" } else { "Mute" })
                    .keys(shown.mute_keys.clone())
                    .at_the_start(),
                shape: match shown.silent {
                    true => Icon::MicOff,
                    false => Icon::Mic,
                },
                lit: if shown.silent { Lit::Closed } else { Lit::No },
                leaves: false,
                troubled: troubled(TroubleWith::Microphone),
            },
            move |_, cx| front.act(cx, |front| front.core.toggle_mute()),
            cx,
        );
        let front = self.front.clone();
        let deafen = tool(
            Tool {
                id: "deafen",
                label: if shown.deaf { "Undeafen" } else { "Deafen" },
                tip: tip(if shown.deaf { "Undeafen" } else { "Deafen" })
                    .keys(shown.deafen_keys.clone()),
                shape: match shown.deaf {
                    true => Icon::SoundOff,
                    false => Icon::Sound,
                },
                lit: if shown.deaf { Lit::Closed } else { Lit::No },
                leaves: false,
                troubled: troubled(TroubleWith::Speakers),
            },
            move |_, cx| front.act(cx, |front| front.core.toggle_deafen()),
            cx,
        );
        let front = self.front.clone();
        let share = tool(
            Tool {
                id: "share",
                label: match shown.sharing {
                    true => "Stop sharing my screen",
                    false => "Share my screen",
                },
                tip: tip(match shown.sharing {
                    true => "Stop sharing",
                    false => "Share screen",
                })
                .keys(shown.share_keys.clone()),
                shape: match shown.sharing {
                    true => Icon::ScreenOff,
                    false => Icon::Screen,
                },
                lit: if shown.sharing { Lit::On } else { Lit::No },
                leaves: false,
                troubled: false,
            },
            move |_, cx| front.act(cx, |front| front.core.toggle_share()),
            cx,
        );
        let sidebar = cx.weak_entity();
        let settings = tool(
            Tool {
                id: "settings",
                label: "Settings",
                tip: tip("Settings"),
                shape: Icon::Settings,
                lit: Lit::No,
                leaves: false,
                troubled: false,
            },
            move |window, cx| {
                let _ = sidebar.update(cx, |sidebar, cx| {
                    sidebar.open_settings(SettingsPart::General, window, cx);
                });
            },
            cx,
        );
        let front = self.front.clone();
        let leave = tool(
            Tool {
                id: "leave",
                label: "Leave the room",
                tip: tip("Leave"),
                shape: Icon::Leave,
                lit: Lit::No,
                leaves: true,
                troubled: false,
            },
            move |_, cx| {
                front.act(cx, |front| {
                    front.ui.full_screen = false;
                    front.core.leave_room();
                });
            },
            cx,
        );
        div()
            .relative()
            .flex_none()
            .flex()
            .flex_col()
            .gap(theme::SPACE_S)
            .p(theme::SPACE_M)
            .on_prepaint(move |placed, _, _| bounds.set(placed))
            .child(
                div()
                    .h(theme::CONTROL_COMPACT)
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(theme::SPACE_XS)
                    .child(div().children(connection))
                    .child(audio),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .gap(theme::SPACE_XXS)
                            .p(theme::SPACE_XXS)
                            .rounded(theme::RADIUS + theme::SPACE_XXS)
                            .bg(c.raised)
                            .child(mute)
                            .child(deafen)
                            .child(share),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(theme::SPACE_XXS)
                            .child(settings)
                            .child(leave),
                    ),
            )
            .into_any_element()
    }
}

fn hear_no_more(front: &mut Front) {
    front.ui.meters_shown = false;
    front.core.stop_mic_test();
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(shown) = self.shown(cx) else {
            return div().into_any_element();
        };
        if !shown.hosting {
            self.room_settings = None;
        }
        if let Some(tuning) = &mut self.tuning {
            if tuning.aside && !shown.settings_open {
                window.focus(&tuning.keys.focus, cx);
            }
            tuning.aside = shown.settings_open;
        }
        let open = self.view.read(cx).open_person;
        let unfolded = shown
            .people
            .iter()
            .position(|person| !person.me && open == Some(person.id));
        if unfolded != self.unfolded {
            self.unfolded = unfolded;
            if let Some(line) = unfolded {
                self.people.scroll_to_item(line);
            }
        }
        let title = self.title(&shown, cx);
        let rows: Vec<AnyElement> = shown
            .people
            .iter()
            .map(|person| {
                let open = !person.me && open == Some(person.id);
                person_row(&self.front, &self.view, person, open, window, cx)
            })
            .collect();
        let troubles: Vec<AnyElement> = shown
            .troubles
            .iter()
            .enumerate()
            .map(|(at, trouble)| self.trouble(at, trouble, cx))
            .collect();
        let panel = self
            .tuning
            .as_ref()
            .filter(|_| !shown.settings_open)
            .map(|tuning| self.quick_audio(tuning, cx));
        let foot = self.foot(&shown, cx);
        let room_settings = self.room_settings.clone().map(|panel| {
            div()
                .flex_none()
                .px(theme::SPACE_S)
                .pb(theme::SPACE_S)
                .child(panel)
        });
        let list = div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("people")
                    .role(Role::List)
                    .aria_label("People in the room")
                    .test_support()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_XXS)
                    .px(theme::SPACE_S)
                    .pb(theme::SPACE_S)
                    .track_scroll(&self.people)
                    .overflow_y_scroll()
                    .children(rows),
            )
            .vertical_scrollbar(&self.people);
        div()
            .id("sidebar")
            .size_full()
            .flex()
            .flex_col()
            .on_key_down(cx.listener(|sidebar, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key.as_str() == "escape"
                    && sidebar.put_something_away(window, cx)
                {
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(title)
                    .children(room_settings)
                    .child(list)
                    .when(!troubles.is_empty(), |upper| {
                        upper.child(
                            div()
                                .flex_none()
                                .flex()
                                .flex_col()
                                .gap(theme::SPACE_S)
                                .px(theme::SPACE_M)
                                .pb(theme::SPACE_M)
                                .children(troubles),
                        )
                    })
                    .children(panel),
            )
            .child(foot)
            .into_any_element()
    }
}
