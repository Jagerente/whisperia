use gpui_kit::{
    base::{Button as Pressable, TestSupportExt},
    component::{
        button::{Button, ButtonVariants},
        input::{InputEvent, InputState},
        Disableable, Sizable,
    },
    div,
    prelude::*,
    AnyElement, App, Context, Entity, FontWeight, Role, SharedString, Subscription, Window,
};

use crate::{
    app::{Entry, Stage, Status},
    gui::{
        assets::Icon,
        theme::{self, Themed},
        widgets::{avatar, caption, field, heading, icon, text, tip},
        words::{self, counted},
        Act, Front, SettingsPart,
    },
};

const COLUMN: gpui_kit::Pixels = gpui_kit::px(440.0);
const LINE: gpui_kit::Pixels = gpui_kit::px(56.0);
const LINES_SHOWN: f32 = 5.0;
const DOT: gpui_kit::Pixels = gpui_kit::px(10.0);

pub(crate) struct ServersPage {
    front: Entity<Front>,
    address: Entity<InputState>,
    _typed: Subscription,
}

impl ServersPage {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let core = &front.read(cx).core;
        let to_correct = match &core.stage {
            Stage::Offline { address } => address.clone().unwrap_or_default(),
            _ => String::new(),
        };
        let address = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("192.168.1.52 or host-pc:47820")
                .default_value(to_correct)
        });
        let typed = cx.subscribe(&address, |page, _, event: &InputEvent, cx| match event {
            InputEvent::PressEnter { .. } => page.connect(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            front,
            address,
            _typed: typed,
        }
    }

    pub(crate) fn take_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.front.read(cx).core.entries().is_empty() {
            self.address
                .update(cx, |address, cx| address.focus(window, cx));
        }
    }

    fn typed(&self, cx: &App) -> SharedString {
        self.address.read(cx).value()
    }

    fn connect(&mut self, cx: &mut Context<Self>) {
        let typed = self.typed(cx);
        if !typed.trim().is_empty() {
            self.front
                .act(cx, |front| front.core.connect_address(&typed));
        }
    }

    fn found(&self, entries: &[Entry], cx: &mut Context<Self>) -> AnyElement {
        let c = *cx.c();
        if entries.is_empty() {
            let trouble = self.front.read(cx).core.discovery_error.clone();
            let (title, said) = match trouble {
                None => (
                    "Looking for servers on this network...",
                    "Start whisperia-server on one PC of this network, or type its address below."
                        .to_owned(),
                ),
                Some(trouble) => ("Automatic search is not available", trouble),
            };
            return div()
                .flex()
                .flex_col()
                .gap(theme::SPACE_XS)
                .p(theme::SPACE_L)
                .rounded(theme::RADIUS)
                .bg(c.card)
                .child(heading(title, cx))
                .child(caption(said, cx))
                .into_any_element();
        }
        let pitch = LINE + theme::SPACE_S;
        div()
            .id("servers")
            .role(Role::List)
            .aria_label("Servers")
            .test_support()
            .flex()
            .flex_col()
            .gap(theme::SPACE_S)
            .max_h(pitch * LINES_SHOWN - theme::SPACE_S)
            .overflow_y_scroll()
            .children(
                entries
                    .iter()
                    .enumerate()
                    .map(|(at, entry)| self.line(at, entry, cx)),
            )
            .into_any_element()
    }

    fn line(&self, at: usize, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let c = *cx.c();
        let name = entry.name.as_str().to_owned();
        let up = matches!(entry.status, Status::Up(_));
        let occupancy = match entry.status {
            Status::Up(Some(occupancy)) if occupancy.people > 0 => Some(occupancy),
            _ => None,
        };
        let says = words::status_in_words(entry.status);
        let dot = div()
            .id("standing")
            .role(Role::Label)
            .aria_label(if up { says } else { "" })
            .test_support()
            .size(DOT)
            .flex_none()
            .rounded_full()
            .map(|dot| match entry.status {
                Status::Up(_) => dot.bg(c.good),
                Status::OtherVersion(_) => dot.bg(c.warn),
                Status::Checking => dot.bg(c.text_faint).opacity(0.5),
                Status::Silent => dot.border_1().border_color(c.text_dim),
            });
        let connecting = self.front.clone();
        let wanted = entry.clone();
        let forgetting = self.front.clone();
        let recent = entry.recent.clone();
        let count = |value: usize, shape: Icon, words: String| {
            div()
                .flex()
                .items_center()
                .gap(theme::SPACE_XS)
                .child(
                    div()
                        .id(SharedString::from(words.clone()))
                        .role(Role::Label)
                        .aria_label(words)
                        .test_support()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(value.to_string()),
                )
                .child(icon(shape, theme::ICON_SMALL, c.text_dim))
        };
        div()
            .relative()
            .flex_none()
            .child(
                Pressable::new(("server", at))
                    .accessibility_label(format!("Connect to {name}"))
                    .h(LINE)
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_M)
                    .pl(theme::SPACE_L)
                    .pr(theme::SPACE_S + theme::CONTROL_COMPACT + theme::SPACE_S)
                    .rounded(theme::RADIUS)
                    .bg(c.card)
                    .hover(|line| line.bg(c.card_hover))
                    .on_click(move |_, _, cx| {
                        connecting.act(cx, |front| front.core.connect_entry(&wanted));
                    })
                    .child(dot)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(theme::SPACE_XXS)
                            .child(
                                heading(name.clone(), cx)
                                    .truncate()
                                    .when(!up, |name| name.text_color(c.text_dim)),
                            )
                            .child(caption(entry.address(), cx).truncate()),
                    )
                    .when(!up, |line| line.child(caption(says, cx)))
                    .when_some(occupancy, |line, occupancy| {
                        line.child(
                            div()
                                .flex()
                                .gap(theme::SPACE_M)
                                .child(count(
                                    occupancy.rooms,
                                    Icon::Door,
                                    counted(occupancy.rooms, "room", "rooms"),
                                ))
                                .child(count(
                                    occupancy.people,
                                    Icon::Person,
                                    counted(occupancy.people, "person", "people"),
                                )),
                        )
                    }),
            )
            .child(
                div()
                    .absolute()
                    .right(theme::SPACE_S)
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .map(|corner| match recent {
                        Some(recent) => corner.child(
                            tip("Forget").at_the_end().over(
                                ("forget-tip", at),
                                Button::new(("forget", at))
                                    .ghost()
                                    .small()
                                    .accessibility_label(format!("Forget {name}"))
                                    .child(icon(Icon::Close, theme::ICON_SMALL, c.text_dim))
                                    .on_click(move |_, _, cx| {
                                        cx.stop_propagation();
                                        forgetting
                                            .act(cx, |front| front.core.forget_recent(&recent));
                                    }),
                            ),
                        ),
                        None => corner.child(
                            div()
                                .w(theme::CONTROL_COMPACT)
                                .flex()
                                .justify_center()
                                .child(icon(Icon::Next, theme::ICON_SMALL, c.text_dim)),
                        ),
                    }),
            )
            .into_any_element()
    }
}

pub(crate) fn profile_chip(front: &Entity<Front>, cx: &App) -> impl IntoElement {
    let c = *cx.c();
    let me = {
        let config = &front.read(cx).core.config;
        words::face(config.name.as_str(), config.avatar)
    };
    let profile = front.clone();
    Pressable::new("profile")
        .accessibility_label("Change your name and face")
        .min_w_0()
        .gap(theme::SPACE_S)
        .pr(theme::SPACE_S)
        .rounded(theme::RADIUS)
        .hover(|chip| chip.bg(c.raised))
        .on_click(move |_, _, cx| {
            profile.act(cx, |front| front.open_settings(SettingsPart::Profile));
        })
        .child(avatar(&me, theme::CARD_AVATAR, false, cx))
        .child(heading(me.name.clone(), cx).min_w_0().truncate())
        .child(icon(Icon::Edit, theme::ICON_MARK, c.text_dim))
}

fn column(
    front: &Entity<Front>,
    cx: &App,
    children: impl IntoIterator<Item = AnyElement>,
) -> impl IntoElement {
    let c = *cx.c();
    let settings = front.clone();
    div()
        .size_full()
        .flex()
        .justify_center()
        .items_center()
        .px(theme::SPACE_XL)
        .py(theme::CHROME)
        .child(
            div()
                .w(COLUMN)
                .max_w_full()
                .flex()
                .flex_col()
                .gap(theme::SPACE_L)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::SPACE_M)
                        .child(icon(Icon::Logo, gpui_kit::px(40.0), c.accent))
                        .child(
                            text("Whisperia", cx)
                                .text_size(theme::BRAND)
                                .font_weight(FontWeight::BOLD),
                        ),
                )
                .children(children)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(theme::SPACE_S)
                        .child(profile_chip(front, cx))
                        .child(
                            tip("Settings").at_the_end().over(
                                "settings-tip",
                                Button::new("settings")
                                    .ghost()
                                    .accessibility_label("Settings")
                                    .child(icon(Icon::Settings, theme::ICON, c.text_dim))
                                    .on_click(move |_, _, cx| {
                                        settings.act(cx, |front| {
                                            front.open_settings(SettingsPart::General)
                                        })
                                    }),
                            ),
                        ),
                ),
        )
}

impl Render for ServersPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let typed = self.typed(cx);
        let entries = self.front.read(cx).core.entries();
        let refused = self
            .front
            .read(cx)
            .core
            .refused
            .as_ref()
            .filter(|refused| !typed.is_empty() && refused.address == typed.as_ref())
            .map(|refused| words::sentence(&refused.why.to_string()));
        let found = self.found(&entries, cx);
        let by_address = div()
            .flex()
            .flex_col()
            .gap(theme::SPACE_S)
            .child(heading("By address", cx))
            .child(
                div()
                    .flex()
                    .gap(theme::SPACE_S)
                    .child(
                        div().flex_1().child(
                            field(&self.address, refused.is_some(), window, cx)
                                .aria_label("Server address"),
                        ),
                    )
                    .child(
                        Button::new("connect")
                            .primary()
                            .label("Connect")
                            .disabled(typed.is_empty())
                            .on_click(cx.listener(|page, _, _, cx| page.connect(cx))),
                    ),
            )
            .children(refused.map(|why| text(why, cx).text_size(theme::SMALL).text_color(c.bad)));
        column(
            &self.front,
            cx,
            [
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_S)
                    .child(heading("Servers", cx))
                    .child(found)
                    .into_any_element(),
                by_address.into_any_element(),
            ],
        )
    }
}
