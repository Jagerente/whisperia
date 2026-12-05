use gpui_kit::{
    base::TestSupportExt, deferred, div, prelude::*, AnyElement, App, Context, Entity, FocusHandle,
    KeyDownEvent, MouseButton, Role, SharedString, Window, WindowControlArea,
};

use super::{
    assets::Icon,
    pages::{connecting::connecting_page, rooms::RoomsPage, servers::ServersPage},
    room::RoomPage,
    sheets::{
        name::NameSheet, numbers::NumbersSheet, prompts::PromptSheet, settings::SettingsSheet,
        share::ShareSheet,
    },
    theme::{self, Themed},
    widgets::icon,
    Act, Front,
};
use crate::app::Stage;

const ABOVE_THE_SHEETS: usize = 2;

fn window_button(
    label: &'static str,
    shape: Icon,
    area: WindowControlArea,
    closes: bool,
    cx: &App,
) -> impl IntoElement {
    let c = *cx.c();
    let group = SharedString::new_static(label);
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .test_support()
        .group(group.clone())
        .w(theme::CHROME_BUTTON)
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .window_control_area(area)
        .hover(|button| button.bg(if closes { c.bad_fill } else { c.raised_hover }))
        .child(
            icon(shape, theme::ICON_CHROME, c.text_dim).group_hover(group, |drawn| {
                drawn.text_color(if closes { c.on_accent } else { c.text })
            }),
        )
}

fn chrome(window: &Window, cx: &App) -> impl IntoElement {
    let (label, shape) = match window.is_maximized() {
        true => ("Restore the window", Icon::WindowRestore),
        false => ("Maximize the window", Icon::WindowMaximize),
    };
    deferred(
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(theme::CHROME)
            .flex()
            .child(
                div()
                    .id("move-the-window")
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(window_button(
                "Minimize the window",
                Icon::WindowMinimize,
                WindowControlArea::Min,
                false,
                cx,
            ))
            .child(window_button(
                label,
                shape,
                WindowControlArea::Max,
                false,
                cx,
            ))
            .child(window_button(
                "Close the window",
                Icon::WindowClose,
                WindowControlArea::Close,
                true,
                cx,
            )),
    )
    .with_priority(ABOVE_THE_SHEETS)
}

enum Page {
    Servers(Entity<ServersPage>),
    Connecting,
    Rooms(Entity<RoomsPage>),
    Room(Entity<RoomPage>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    Servers,
    Connecting,
    Rooms,
    Room,
}

enum Sheet {
    Nothing,
    Prompt(Entity<PromptSheet>),
    Name(Entity<NameSheet>),
    Settings(Entity<SettingsSheet>),
    Share(Entity<ShareSheet>),
    Numbers(Entity<NumbersSheet>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Uppermost {
    Page,
    Prompt,
    Name,
    Settings,
    Share,
    Numbers,
}

pub(crate) struct Shell {
    front: Entity<Front>,
    page: Page,
    sheet: Sheet,
    focus: FocusHandle,
}

impl Shell {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_in(&front, window, |shell, _, window, cx| {
            shell.follow(window, cx);
            cx.notify();
        })
        .detach();
        cx.observe_window_appearance(window, |shell, window, cx| {
            let dark = super::is_dark(window.appearance());
            shell
                .front
                .update(cx, |front, cx| front.system_is_dark(dark, cx));
        })
        .detach();
        let closing = front.clone();
        window.on_window_should_close(cx, move |_, cx| {
            closing.act(cx, Front::window_closed);
            true
        });
        let focus = cx.focus_handle();
        cx.on_focus_lost(window, |shell, window, cx| window.focus(&shell.focus, cx))
            .detach();
        let page = Self::page_for(&front, window, cx);
        let sheet = Self::sheet_for(&front, window, cx);
        let shell = Self {
            front,
            page,
            sheet,
            focus,
        };
        if matches!(shell.sheet, Sheet::Nothing) {
            shell.focus_the_page(window, cx);
        }
        shell.title(window, cx);
        shell
    }

    fn wanted(front: &Front) -> Shown {
        match &front.core.stage {
            Stage::Offline { .. } => Shown::Servers,
            Stage::Connecting(_) => Shown::Connecting,
            Stage::Online(online) if online.room.is_some() => Shown::Room,
            Stage::Online(_) => Shown::Rooms,
        }
    }

    fn shown(&self) -> Shown {
        match self.page {
            Page::Servers(_) => Shown::Servers,
            Page::Connecting => Shown::Connecting,
            Page::Rooms(_) => Shown::Rooms,
            Page::Room(_) => Shown::Room,
        }
    }

    fn page_for(front: &Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Page {
        match Self::wanted(front.read(cx)) {
            Shown::Servers => {
                Page::Servers(cx.new(|cx| ServersPage::new(front.clone(), window, cx)))
            }
            Shown::Connecting => Page::Connecting,
            Shown::Rooms => Page::Rooms(cx.new(|cx| RoomsPage::new(front.clone(), window, cx))),
            Shown::Room => Page::Room(cx.new(|cx| RoomPage::new(front.clone(), window, cx))),
        }
    }

    fn uppermost(front: &Front) -> Uppermost {
        let core = &front.core;
        if core.prompt.is_some() {
            Uppermost::Prompt
        } else if !core.config.name_confirmed && !front.ui.name_asked {
            Uppermost::Name
        } else if front.ui.settings.is_some() {
            Uppermost::Settings
        } else {
            match core.room() {
                Some(room) if room.choosing.is_some() => Uppermost::Share,
                Some(_) if front.ui.numbers_open => Uppermost::Numbers,
                _ => Uppermost::Page,
            }
        }
    }

    fn above(&self) -> Uppermost {
        match self.sheet {
            Sheet::Nothing => Uppermost::Page,
            Sheet::Prompt(_) => Uppermost::Prompt,
            Sheet::Name(_) => Uppermost::Name,
            Sheet::Settings(_) => Uppermost::Settings,
            Sheet::Share(_) => Uppermost::Share,
            Sheet::Numbers(_) => Uppermost::Numbers,
        }
    }

    fn sheet_for(front: &Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Sheet {
        let front = front.clone();
        match Self::uppermost(front.read(cx)) {
            Uppermost::Page => Sheet::Nothing,
            Uppermost::Prompt => Sheet::Prompt(cx.new(|cx| PromptSheet::new(front, window, cx))),
            Uppermost::Name => Sheet::Name(cx.new(|cx| NameSheet::new(front, window, cx))),
            Uppermost::Settings => {
                Sheet::Settings(cx.new(|cx| SettingsSheet::new(front, window, cx)))
            }
            Uppermost::Share => Sheet::Share(cx.new(|cx| ShareSheet::new(front, window, cx))),
            Uppermost::Numbers => Sheet::Numbers(cx.new(|cx| NumbersSheet::new(front, window, cx))),
        }
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let front = self.front.read(cx);
        let full_screen = front.ui.full_screen;
        let page_changed = Self::wanted(front) != self.shown();
        let sheet_changed = Self::uppermost(front) != self.above();
        if page_changed {
            self.page = Self::page_for(&self.front.clone(), window, cx);
        }
        if sheet_changed {
            self.sheet = Self::sheet_for(&self.front.clone(), window, cx);
        }
        if (sheet_changed || page_changed) && matches!(self.sheet, Sheet::Nothing) {
            self.focus_the_page(window, cx);
        }
        if full_screen != window.is_fullscreen() {
            window.toggle_fullscreen();
        }
        self.title(window, cx);
    }

    fn focus_the_page(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        match &self.page {
            Page::Servers(page) => page.update(cx, |page, cx| page.take_focus(window, cx)),
            Page::Rooms(page) => page.update(cx, |page, cx| page.take_focus(window, cx)),
            Page::Connecting | Page::Room(_) => {}
        }
    }

    fn title(&self, window: &mut Window, cx: &mut Context<Self>) {
        let title = match self.front.read(cx).core.room() {
            Some(room) => format!("{} - Whisperia", room.name.as_str()),
            None => "Whisperia".to_owned(),
        };
        window.set_window_title(&title);
    }

    fn notice(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = *cx.c();
        let notice = self.front.read(cx).core.notice.as_ref()?;
        let said = notice.text.clone();
        let fill = if notice.is_error { c.bad_fill } else { c.toast };
        let front = self.front.clone();
        Some(
            div()
                .absolute()
                .top(theme::CHROME)
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .px(theme::SPACE_XL)
                .child(
                    div()
                        .id("notice")
                        .role(Role::Status)
                        .aria_label(said.clone())
                        .test_support()
                        .occlude()
                        .px(theme::SPACE_L)
                        .py(theme::SPACE_S)
                        .rounded(theme::RADIUS)
                        .bg(fill)
                        .shadow_lg()
                        .text_color(c.on_accent)
                        .text_center()
                        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                            front.act(cx, |front| front.core.clear_notice());
                        })
                        .child(said),
                )
                .into_any_element(),
        )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = *cx.c();
        let full_screen = self.front.read(cx).ui.full_screen;
        let front = self.front.clone();
        let page: AnyElement = match &self.page {
            Page::Servers(page) => page.clone().into_any_element(),
            Page::Connecting => connecting_page(&self.front, cx).into_any_element(),
            Page::Rooms(page) => page.clone().into_any_element(),
            Page::Room(page) => page.clone().into_any_element(),
        };
        let sheet: Option<AnyElement> = match &self.sheet {
            Sheet::Nothing => None,
            Sheet::Prompt(sheet) => Some(sheet.clone().into_any_element()),
            Sheet::Name(sheet) => Some(sheet.clone().into_any_element()),
            Sheet::Settings(sheet) => Some(sheet.clone().into_any_element()),
            Sheet::Share(sheet) => Some(sheet.clone().into_any_element()),
            Sheet::Numbers(sheet) => Some(sheet.clone().into_any_element()),
        };
        div()
            .id("shell")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(c.window)
            .text_color(c.text)
            .text_size(theme::BODY)
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                let in_a_room = front.read(cx).core.room().is_some();
                let full_screen = front.read(cx).ui.full_screen;
                match event.keystroke.key.as_str() {
                    "escape" if full_screen => {
                        front.act(cx, |front| front.ui.full_screen = false);
                        cx.stop_propagation();
                    }
                    "f11" if in_a_room => {
                        front.act(cx, |front| front.ui.full_screen = !full_screen);
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(page)
                    .children(sheet)
                    .children(self.notice(cx))
                    .when(!full_screen, |shell| shell.child(chrome(window, cx))),
            )
    }
}
