mod about;
mod audio;
mod general;
mod keybinds;
mod notifications;
pub(crate) mod parts;
pub(crate) mod profile;

use gpui_kit::{
    base::{Button as Pressable, TestSupportExt},
    component::scroll::ScrollableElement,
    div,
    prelude::*,
    AnyElement, Context, Entity, FocusHandle, FontWeight, Pixels, Role, Subscription, Window,
};

use self::{audio::AudioTab, profile::Profile};
use crate::gui::{
    assets::Icon,
    theme::{self, Themed},
    widgets::{icon, lit, ring, sheet, text},
    Act, Front, SettingsPart,
};

const TABS: Pixels = gpui_kit::px(156.0);
const TALLEST: Pixels = gpui_kit::px(560.0);

const PARTS: [(SettingsPart, &str, Icon); 6] = [
    (SettingsPart::General, "General", Icon::Settings),
    (SettingsPart::Profile, "Profile", Icon::Person),
    (SettingsPart::Audio, "Audio", Icon::Volume),
    (SettingsPart::Notifications, "Notifications", Icon::Bell),
    (SettingsPart::Keybinds, "Keybinds", Icon::Keyboard),
    (SettingsPart::About, "About", Icon::Info),
];

fn beside_the_pane() -> Pixels {
    TABS + theme::SPACE_XL + theme::SPACE_XS + theme::SPACE_M
}

enum Open {
    Plain,
    Profile(Entity<Profile>),
    Audio(Entity<AudioTab>),
}

pub(crate) struct SettingsSheet {
    front: Entity<Front>,
    focus: FocusHandle,
    part: SettingsPart,
    open: Open,
    _followed: Subscription,
}

impl SettingsSheet {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let part = front.read(cx).ui.settings.unwrap_or_default();
        let open = Self::open(part, &front, &focus, window, cx);
        let followed = cx.observe_in(&front, window, |sheet, front, window, cx| {
            let wanted = front.read(cx).ui.settings;
            if let Some(part) = wanted.filter(|part| *part != sheet.part) {
                sheet.part = part;
                sheet.open = Self::open(part, &front, &sheet.focus, window, cx);
                cx.notify();
            }
        });
        Self {
            front,
            focus,
            part,
            open,
            _followed: followed,
        }
    }

    fn open(
        part: SettingsPart,
        front: &Entity<Front>,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Open {
        match part {
            SettingsPart::Profile => {
                Open::Profile(cx.new(|cx| Profile::new(front.clone(), focus.clone(), window, cx)))
            }
            SettingsPart::Audio => {
                Open::Audio(cx.new(|cx| AudioTab::new(front.clone(), window, cx)))
            }
            _ => Open::Plain,
        }
    }

    fn tab(
        &self,
        part: SettingsPart,
        name: &'static str,
        shape: Icon,
        cx: &Context<Self>,
    ) -> Pressable {
        let c = *cx.c();
        let on = part == self.part;
        let front = self.front.clone();
        Pressable::new(name)
            .role(Role::Tab)
            .accessibility_label(name)
            .aria_selected(on)
            .w_full()
            .h(theme::CONTROL_SMALL)
            .flex_none()
            .justify_start()
            .gap(theme::SPACE_S)
            .px(theme::SPACE_M)
            .rounded(theme::RADIUS_SMALL)
            .map(|tab| match on {
                true => tab.bg(c.accent).focus_visible(|tab| ring(tab, cx)),
                false => tab
                    .hover(|tab| tab.bg(c.raised))
                    .focus_visible(|tab| lit(tab, cx)),
            })
            .on_click(move |_, _, cx| front.act(cx, |front| front.turn_settings(part)))
            .child(icon(
                shape,
                theme::ICON_SMALL,
                if on { c.on_accent } else { c.text_dim },
            ))
            .child(
                text(name, cx)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if on { c.on_accent } else { c.text }),
            )
    }

    fn pane(&self, cx: &mut Context<Self>) -> AnyElement {
        match (&self.open, self.part) {
            (Open::Profile(profile), _) => profile.clone().into_any_element(),
            (Open::Audio(audio), _) => audio.clone().into_any_element(),
            (Open::Plain, SettingsPart::Notifications) => {
                notifications::notifications(&self.front, cx).into_any_element()
            }
            (Open::Plain, SettingsPart::Keybinds) => {
                keybinds::keybinds(&self.front, cx).into_any_element()
            }
            (Open::Plain, SettingsPart::About) => about::about(&self.front, cx).into_any_element(),
            (Open::Plain, _) => general::general(&self.front, cx).into_any_element(),
        }
    }
}

impl Render for SettingsSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let closing = self.front.clone();
        let tabs = div()
            .id("settings-tabs")
            .role(Role::TabList)
            .aria_label("Settings")
            .test_support()
            .w(TABS)
            .flex_none()
            .flex()
            .flex_col()
            .gap(theme::SPACE_XXS)
            .children(
                PARTS
                    .into_iter()
                    .map(|(part, name, shape)| self.tab(part, name, shape, cx)),
            );
        let pane = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .pl(theme::SPACE_XS)
            .pr(theme::SPACE_M)
            .child(self.pane(cx))
            .overflow_y_scrollbar()
            .id(("settings-pane", self.part as usize));
        sheet("Settings", &self.focus)
            .width(theme::SHEET_WIDE)
            .on_close(move |_, cx| closing.act(cx, Front::close_settings))
            .child(
                div()
                    .flex()
                    .h(TALLEST)
                    .min_h_0()
                    .gap(theme::SPACE_XL)
                    .child(tabs)
                    .child(pane),
            )
    }
}
