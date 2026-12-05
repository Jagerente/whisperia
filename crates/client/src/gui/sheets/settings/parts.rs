use gpui_kit::{
    base::Button as Pressable, div, prelude::*, AnyElement, App, Div, ElementId, Entity, Hsla,
    Role, SharedString, Window,
};

use crate::gui::{
    assets::Icon,
    theme::{self, Themed},
    widgets::{caption, heading, icon, lit, quiet_button, text, tip, Tipped},
    Act, Front,
};

pub(crate) fn icon_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    says: &'static str,
    shape: Icon,
    enabled: bool,
    pressed: impl Fn(&mut App) + 'static,
    cx: &App,
) -> Tipped {
    let c = *cx.c();
    let id = id.into();
    tip(says).over(
        id.clone(),
        Pressable::new(id)
            .accessibility_label(label)
            .aria_description(says)
            .disabled(!enabled)
            .size(theme::CONTROL_COMPACT)
            .flex_none()
            .rounded(theme::RADIUS_SMALL)
            .focus_visible(|button| lit(button, cx))
            .map(|button| match enabled {
                true => button.hover(|button| button.bg(c.raised_hover)),
                false => button.opacity(theme::DISABLED),
            })
            .on_click(move |_, _, cx| pressed(cx))
            .child(icon(shape, theme::ICON_SMALL, c.text_dim)),
    )
}

#[derive(IntoElement)]
pub(crate) struct Setting {
    name: SharedString,
    remark: Option<(SharedString, Hsla)>,
    dim: bool,
    control: Option<AnyElement>,
}

pub(crate) fn setting(name: impl Into<SharedString>) -> Setting {
    Setting {
        name: name.into(),
        remark: None,
        dim: false,
        control: None,
    }
}

impl Setting {
    pub(crate) fn remark(mut self, said: impl Into<SharedString>, colour: Hsla) -> Self {
        self.remark = Some((said.into(), colour));
        self
    }

    pub(crate) fn dim(mut self, dim: bool) -> Self {
        self.dim = dim;
        self
    }

    pub(crate) fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }
}

impl RenderOnce for Setting {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = *cx.c();
        let ink = if self.dim { c.text_faint } else { c.text };
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::SPACE_M)
                    .min_h(theme::ROW)
                    .child(
                        text(self.name, cx)
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(ink),
                    )
                    .children(self.control),
            )
            .children(
                self.remark
                    .map(|(said, colour)| caption(said, cx).pb(theme::SPACE_XS).text_color(colour)),
            )
    }
}

pub(crate) fn section(title: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(theme::SPACE_XS)
        .child(heading(title, cx))
}

pub(crate) fn link(
    label: impl Into<SharedString>,
    url: &'static str,
    front: &Entity<Front>,
    cx: &App,
) -> Pressable {
    let front = front.clone();
    let label = label.into();
    quiet_button(label.clone(), cx.c().raised_hover, cx)
        .role(Role::Link)
        .accessibility_label(label)
        .on_click(move |_, _, cx| front.act(cx, |front| front.core.open_link(url)))
}
