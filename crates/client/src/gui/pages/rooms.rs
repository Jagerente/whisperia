use gpui_kit::{
    base::{Button as Pressable, TestSupportExt},
    component::{
        button::{Button, ButtonVariants},
        input::{InputContentType, InputEvent, InputState},
        scroll::ScrollableElement,
        Disableable,
    },
    div,
    prelude::*,
    px, AnyElement, App, ClickEvent, Context, Entity, FocusHandle, Focusable, FontWeight,
    KeyDownEvent, Pixels, Role, SharedString, Subscription, Window,
};
use whisperia_proto::control::{
    RoomName, RoomPerson, RoomSummary, MAX_NAME_CHARS, MAX_PASSWORD_CHARS,
};

use super::{
    room_size::{room_size, seats_in_words, size_slider},
    servers::profile_chip,
};
use crate::{
    app::{Online, Refusal, Stage},
    gui::{
        assets::Icon,
        room::tools::{tool, Lit, Tool},
        theme::{self, Themed},
        widgets::{
            avatar, caption, field, heading, icon, lead, page_title, sign, text, tip, Slider,
        },
        words::{self, Looking, Seats},
        Act, Front, SettingsPart,
    },
};

const LINE: Pixels = px(44.0);
const FORM: Pixels = px(280.0);
const GUESTS_ACROSS: Pixels = px(600.0);
const GUEST_CELL: Pixels = px(100.0);
const GUEST_LINE: Pixels = px(98.0);
const GUEST_FACE: Pixels = px(64.0);
const CROWN_PLATE: Pixels = px(22.0);
const FULL_NOW: &str = "Full right now. Try again when somebody leaves.";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Shown {
    Nothing,
    Room { name: RoomName, locked: bool },
    NewRoom,
}

impl Shown {
    fn of(front: &Front) -> Self {
        let Stage::Online(online) = &front.core.stage else {
            return Shown::Nothing;
        };
        let looked = match &front.ui.looking {
            Looking::Room(name) => online.rooms.iter().find(|room| room.name == *name),
            Looking::Undecided | Looking::NewRoom => None,
        };
        match looked {
            Some(room) => Shown::Room {
                name: room.name.clone(),
                locked: room.locked,
            },
            None => Shown::NewRoom,
        }
    }
}

struct Typed {
    field: Entity<InputState>,
    _heard: Subscription,
}

impl Typed {
    fn new(field: Entity<InputState>, cx: &mut Context<RoomsPage>) -> Self {
        let heard = cx.subscribe(&field, |page, _, event: &InputEvent, cx| match event {
            InputEvent::PressEnter { .. } => page.confirm(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            field,
            _heard: heard,
        }
    }

    fn password(
        placeholder: &'static str,
        window: &mut Window,
        cx: &mut Context<RoomsPage>,
    ) -> Self {
        let field = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .masked(true)
                .validate(|typed, _| typed.chars().count() <= MAX_PASSWORD_CHARS)
        });
        Self::new(field, cx)
    }

    fn value(&self, cx: &App) -> SharedString {
        self.field.read(cx).value()
    }
}

struct NewRoom {
    name: Typed,
    password: Typed,
    size: Entity<Slider>,
    seats: Seats,
}

impl NewRoom {
    fn new(window: &mut Window, cx: &mut Context<RoomsPage>) -> Self {
        let name = cx.new(|cx| {
            let mut name = InputState::new(window, cx)
                .placeholder("Room name")
                .default_value("General")
                .validate(|typed, _| typed.chars().count() <= MAX_NAME_CHARS);
            name.select_all(window, cx);
            name
        });
        let page = cx.weak_entity();
        let size = cx.new(|cx| {
            size_slider(
                move |seats, _, cx| {
                    let _ = page.update(cx, |page, cx| page.sized(seats, cx));
                },
                |_, _| {},
                window,
                cx,
            )
        });
        Self {
            name: Typed::new(name, cx),
            password: Typed::password("No password", window, cx),
            size,
            seats: Seats::of(None),
        }
    }
}

enum View {
    Nothing,
    Room {
        name: RoomName,
        password: Option<Typed>,
    },
    NewRoom(NewRoom),
}

impl View {
    fn shown(&self) -> Shown {
        match self {
            View::Nothing => Shown::Nothing,
            View::Room { name, password } => Shown::Room {
                name: name.clone(),
                locked: password.is_some(),
            },
            View::NewRoom(_) => Shown::NewRoom,
        }
    }
}

pub(crate) struct RoomsPage {
    front: Entity<Front>,
    focus: FocusHandle,
    view: View,
    _looking: Subscription,
}

impl RoomsPage {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let looking = cx.observe_in(&front, window, |page, _, window, cx| {
            page.follow(window, cx);
        });
        let mut page = Self {
            front,
            focus: cx.focus_handle(),
            view: View::Nothing,
            _looking: looking,
        };
        page.follow(window, cx);
        page
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = Shown::of(self.front.read(cx));
        if wanted == self.view.shown() {
            return;
        }
        let held = self.focus.contains_focused(window, cx);
        self.view = match wanted {
            Shown::Nothing => View::Nothing,
            Shown::Room { name, locked } => View::Room {
                name,
                password: locked.then(|| Typed::password("Password", window, cx)),
            },
            Shown::NewRoom => View::NewRoom(NewRoom::new(window, cx)),
        };
        if held {
            self.take_focus(window, cx);
        }
        cx.notify();
    }

    pub(crate) fn take_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed_first = match &self.view {
            View::Room {
                password: Some(password),
                ..
            } => Some(&password.field),
            View::NewRoom(new_room) => Some(&new_room.name.field),
            View::Room { password: None, .. } | View::Nothing => None,
        };
        match typed_first {
            Some(field) => field.update(cx, |field, cx| field.focus(window, cx)),
            None => window.focus(&self.focus, cx),
        }
    }

    fn look(&mut self, looking: Looking, window: &mut Window, cx: &mut Context<Self>) {
        self.front.act(cx, |front| front.ui.looking = looking);
        self.follow(window, cx);
        self.take_focus(window, cx);
    }

    fn sized(&mut self, seats: Seats, cx: &mut Context<Self>) {
        if let View::NewRoom(new_room) = &mut self.view {
            new_room.seats = seats;
            cx.notify();
        }
    }

    fn enter_is_for_the_page(&self, window: &Window, cx: &App) -> bool {
        let on_the_size = matches!(
            &self.view,
            View::NewRoom(new_room) if new_room.size.focus_handle(cx).is_focused(window)
        );
        self.focus.is_focused(window) || on_the_size
    }

    fn confirm(&mut self, cx: &mut Context<Self>) {
        match &self.view {
            View::Nothing => {}
            View::Room { name, password } => {
                let name = name.clone();
                let typed = password.as_ref().map(|password| password.value(cx));
                let ready = match &self.front.read(cx).core.stage {
                    Stage::Online(online) => online
                        .rooms
                        .iter()
                        .find(|room| room.name == name)
                        .is_some_and(|room| way_in(room, online, typed.as_deref()).ready),
                    _ => false,
                };
                if ready {
                    self.front.act(cx, |front| {
                        front.core.enter_room(name.as_str(), typed.as_deref());
                    });
                }
            }
            View::NewRoom(new_room) => {
                let name = new_room.name.value(cx);
                let password = new_room.password.value(cx);
                let limit = new_room.seats.limit();
                let joining = matches!(
                    &self.front.read(cx).core.stage,
                    Stage::Online(online) if online.joining.is_some()
                );
                if !joining {
                    self.front.act(cx, |front| {
                        front.core.open_room(&name, Some(&password), limit);
                    });
                }
            }
        }
    }

    fn sidebar(&self, online: &Online, cx: &Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let looked = self.view.shown();
        let settings = self.front.clone();
        let leaving = self.front.clone();
        let plain = |id: &'static str, label: &'static str, shape: Icon| Tool {
            id,
            label,
            tip: tip(label),
            shape,
            lit: Lit::No,
            leaves: false,
            troubled: false,
        };
        div()
            .w(theme::SIDEBAR)
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .bg(c.surface)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(theme::SPACE_XXS)
                    .pt(theme::CHROME + theme::SPACE_XS)
                    .pb(theme::SPACE_XL)
                    .px(theme::SPACE_S + theme::SPACE_M)
                    .child(
                        text(online.welcome.server_name.as_str().to_owned(), cx)
                            .text_size(theme::SIDE_TITLE)
                            .font_weight(FontWeight::BOLD)
                            .truncate(),
                    )
                    .child(caption(online.welcome.addr.to_string(), cx).truncate()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(theme::SPACE_XS)
                    .px(theme::SPACE_S + theme::SPACE_M)
                    .pb(theme::SPACE_S)
                    .child(heading("Rooms", cx))
                    .when(online.rooms.is_empty(), |rooms| {
                        rooms.child(caption("Nobody is in a room yet.", cx))
                    }),
            )
            .child(
                div()
                    .id("rooms")
                    .role(Role::ListBox)
                    .aria_label("Rooms")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_XXS)
                    .px(theme::SPACE_S)
                    .pb(theme::SPACE_S)
                    .overflow_y_scrollbar()
                    .children(online.rooms.iter().enumerate().map(|(at, room)| {
                        let chosen =
                            matches!(&looked, Shown::Room { name, .. } if *name == room.name);
                        self.line(at, room, chosen, cx)
                    }))
                    .child(self.new_room_line(looked == Shown::NewRoom, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(theme::SPACE_XS)
                    .p(theme::SPACE_M)
                    .child(profile_chip(&self.front, cx))
                    .child(div().flex_1())
                    .child(tool(
                        plain("settings", "Settings", Icon::Settings),
                        move |_, cx| {
                            settings.act(cx, |front| front.open_settings(SettingsPart::General));
                        },
                        cx,
                    ))
                    .child(tool(
                        Tool {
                            leaves: true,
                            ..plain("disconnect", "Disconnect", Icon::Leave)
                        },
                        move |_, cx| leaving.act(cx, |front| front.core.disconnect()),
                        cx,
                    )),
            )
    }

    fn line(&self, at: usize, room: &RoomSummary, chosen: bool, cx: &Context<Self>) -> AnyElement {
        let c = *cx.c();
        let name = room.name.clone();
        let said = SharedString::new(room.name.as_str());
        let full = room.is_full();
        let people = words::people_in_words(room.people.len(), room.limit);
        let mark = match room.locked {
            true => sign(
                Icon::Lock,
                theme::ICON_SMALL,
                c.bad,
                format!("{said} asks for a password"),
            )
            .into_any_element(),
            false => {
                let colour = if full { c.bad } else { c.text_dim };
                div()
                    .id(("tally", at))
                    .role(Role::Label)
                    .aria_label(if full {
                        format!("Full, {people}")
                    } else {
                        people
                    })
                    .test_support()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_XS)
                    .text_size(theme::SMALL)
                    .text_color(colour)
                    .when(full, |tally| tally.font_weight(FontWeight::SEMIBOLD))
                    .child(words::tally(room))
                    .child(icon(Icon::Person, theme::ICON_MARK, colour))
                    .into_any_element()
            }
        };
        line(("room", at), format!("Room {said}"), chosen, cx)
            .on_click(cx.listener(move |page, event: &ClickEvent, window, cx| {
                page.look(Looking::Room(name.clone()), window, cx);
                if event.click_count() > 1 {
                    page.confirm(cx);
                }
            }))
            .child(line_name(said, chosen))
            .child(mark)
            .into_any_element()
    }

    fn new_room_line(&self, chosen: bool, cx: &Context<Self>) -> AnyElement {
        let c = *cx.c();
        line("new-room", "New room", chosen, cx)
            .on_click(cx.listener(|page, _, window, cx| {
                page.look(Looking::NewRoom, window, cx);
            }))
            .child(icon(Icon::Plus, theme::ICON_SMALL, c.text_dim))
            .child(line_name("New room".into(), chosen))
            .into_any_element()
    }

    fn preview(
        &self,
        room: &RoomSummary,
        online: &Online,
        password: Option<&Typed>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = *cx.c();
        let name = room.name.as_str().to_owned();
        let typed = password.map(|password| password.value(cx));
        let way_in = way_in(room, online, typed.as_deref());
        let wrong = way_in.refused == Some(Refusal::WrongPassword);
        let people = words::people_in_words(room.people.len(), room.limit);
        let (said, alarming) = match (room.is_full(), way_in.refused, room.locked) {
            (true, _, _) => (format!("Full: {people}"), true),
            (false, Some(Refusal::Full), _) => (FULL_NOW.to_owned(), true),
            (false, Some(Refusal::WrongPassword), _) => {
                ("That was not the password.".to_owned(), true)
            }
            (false, _, true) => ("Asks for a password".to_owned(), false),
            (false, _, false) => (people, false),
        };
        let word = match (way_in.entering, room.is_full()) {
            (true, _) => "Entering...",
            (false, true) => "Full",
            (false, false) => "Enter",
        };
        let middle = match password {
            Some(password) => marked(
                icon(Icon::Lock, theme::ICON, c.bad),
                field(&password.field, wrong, window, cx)
                    .aria_label(format!("Password of {name}"))
                    .content_type(InputContentType::Password),
            )
            .into_any_element(),
            None => div()
                .id("guests")
                .w_full()
                .max_w(GUESTS_ACROSS)
                .h_auto()
                .min_h(GUEST_LINE)
                .flex()
                .flex_wrap()
                .justify_center()
                .overflow_y_scrollbar()
                .children(room.people.iter().map(|person| guest(person, cx)))
                .into_any_element(),
        };
        beside_the_list()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .max_w_full()
                    .gap(theme::SPACE_XS)
                    .child(page_title(name.clone(), cx).truncate())
                    .child(lead(said, cx).when(alarming, |said| said.text_color(c.bad))),
            )
            .child(middle)
            .child(
                main_button("enter", word, cx)
                    .accessibility_label(format!("Enter {name}"))
                    .disabled(!way_in.ready)
                    .on_click(cx.listener(|page, _, _, cx| page.confirm(cx))),
            )
            .into_any_element()
    }

    fn new_room(
        &self,
        new_room: &NewRoom,
        online: &Online,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = *cx.c();
        let opening = online.joining.is_some();
        let asks = !new_room.password.value(cx).is_empty();
        let lock = match asks {
            true => sign(
                Icon::Lock,
                theme::ICON,
                c.bad,
                "The new room asks for a password",
            ),
            false => sign(
                Icon::Unlock,
                theme::ICON,
                c.text_dim,
                "The new room has no password",
            ),
        };
        let seats = new_room.seats;
        beside_the_list()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(theme::SPACE_XS)
                    .child(page_title("New room", cx))
                    .child(lead("It is there for as long as somebody is in it.", cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(theme::SPACE_M)
                    .child(marked(
                        icon(Icon::Door, theme::ICON, c.text_dim),
                        field(&new_room.name.field, false, window, cx)
                            .aria_label("Name of the new room"),
                    ))
                    .child(marked(
                        lock,
                        field(&new_room.password.field, false, window, cx)
                            .aria_label("Password of the new room")
                            .content_type(InputContentType::NewPassword),
                    ))
                    .child(marked(
                        icon(Icon::Person, theme::ICON, c.text_dim),
                        room_size(
                            "Size of the new room",
                            &new_room.size,
                            seats,
                            text(seats_in_words(seats), cx),
                        )
                        .flex_1(),
                    )),
            )
            .child(
                main_button("open", if opening { "Opening..." } else { "Open" }, cx)
                    .accessibility_label("Open")
                    .disabled(opening || new_room.name.value(cx).is_empty())
                    .on_click(cx.listener(|page, _, _, cx| page.confirm(cx))),
            )
            .into_any_element()
    }
}

struct WayIn {
    refused: Option<Refusal>,
    entering: bool,
    ready: bool,
}

fn way_in(room: &RoomSummary, online: &Online, typed: Option<&str>) -> WayIn {
    let refused = online
        .locked_out
        .as_ref()
        .filter(|out| out.room == room.name)
        .map(|out| out.why);
    let entering = online
        .joining
        .as_ref()
        .is_some_and(|joining| joining.room == room.name);
    let password_typed = !room.locked || typed.is_some_and(|typed| !typed.is_empty());
    WayIn {
        refused,
        entering,
        ready: online.joining.is_none() && !room.is_full() && password_typed,
    }
}

fn line(
    id: impl Into<gpui_kit::ElementId>,
    label: impl Into<SharedString>,
    chosen: bool,
    cx: &App,
) -> Pressable {
    let c = *cx.c();
    Pressable::new(id)
        .role(Role::ListBoxOption)
        .accessibility_label(label)
        .aria_selected(chosen)
        .h(LINE)
        .w_full()
        .flex_none()
        .justify_start()
        .gap(theme::SPACE_S)
        .px(theme::SPACE_M)
        .rounded(theme::RADIUS)
        .when(chosen, |line| line.bg(c.raised))
        .hover(|line| line.bg(c.raised))
}

fn line_name(name: SharedString, chosen: bool) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .font_weight(if chosen {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .child(name)
}

fn beside_the_list() -> gpui_kit::Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(theme::SPACE_XL)
        .p(theme::SPACE_XXL)
}

fn marked(mark: impl IntoElement, control: impl IntoElement) -> impl IntoElement {
    let beside = || div().w(theme::ICON).flex_none();
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(theme::SPACE_S)
        .child(beside().child(mark))
        .child(div().w(FORM).flex_none().flex().child(control))
        .child(beside())
}

fn main_button(id: &'static str, word: &'static str, cx: &App) -> Button {
    Button::new(id)
        .primary()
        .h(theme::CONTROL_LARGE)
        .w(FORM)
        .flex_none()
        .child(text(word, cx).text_color(cx.c().on_accent))
}

fn guest(person: &RoomPerson, cx: &App) -> impl IntoElement {
    let c = *cx.c();
    let face = words::face(person.name.as_str(), person.avatar);
    div()
        .relative()
        .w(GUEST_CELL)
        .h(GUEST_LINE)
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .gap(theme::SPACE_XS)
        .child(avatar(&face, GUEST_FACE, false, cx))
        .child(
            text(face.name.clone(), cx)
                .text_size(theme::SMALL)
                .w_full()
                .px(theme::SPACE_XS)
                .text_center()
                .truncate(),
        )
        .when(person.host, |card| {
            card.child(
                div()
                    .absolute()
                    .top(-theme::SPACE_XXS)
                    .left(GUEST_CELL / 2.0 + theme::SPACE_L)
                    .size(CROWN_PLATE)
                    .rounded_full()
                    .bg(c.window)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(sign(
                        Icon::Crown,
                        theme::ICON_SMALL,
                        c.gold,
                        format!("{} is the host", face.name),
                    )),
            )
        })
}

impl Render for RoomsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let front = self.front.clone();
        let Stage::Online(online) = &front.read(cx).core.stage else {
            return div().into_any_element();
        };
        let beside = match &self.view {
            View::Nothing => div().into_any_element(),
            View::Room { name, password } => {
                match online.rooms.iter().find(|room| room.name == *name) {
                    Some(room) => self.preview(room, online, password.as_ref(), window, cx),
                    None => div().into_any_element(),
                }
            }
            View::NewRoom(new_room) => self.new_room(new_room, online, window, cx),
        };
        div()
            .id("rooms-page")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .on_key_down(cx.listener(|page, event: &KeyDownEvent, window, cx| {
                let enter = event.keystroke.key == "enter" && !event.keystroke.modifiers.modified();
                if enter && page.enter_is_for_the_page(window, cx) {
                    page.confirm(cx);
                    cx.stop_propagation();
                }
            }))
            .child(self.sidebar(online, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .pt(theme::CHROME)
                    .child(beside),
            )
            .into_any_element()
    }
}
