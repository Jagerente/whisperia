mod avatar;
mod field;
mod keyboard;
mod picture;
mod quiet;
mod ring;
mod segments;
mod sheet;
mod slider;
mod switch;
mod text;
mod tip;

pub(crate) use self::{
    avatar::avatar,
    field::{field, Field},
    keyboard::Borrowed,
    picture::picture,
    quiet::{quiet_button, QUIET_INSET},
    ring::{lit, ring},
    segments::segments,
    sheet::sheet,
    slider::{slider, Slider, SliderBar, TRACK_INSET as SLIDER_TRACK_INSET},
    switch::{switch, Switch},
    text::{caption, heading, lead, note, page_title, text, title, Said},
    tip::{tip, Tip, Tipped},
};
use super::assets::Icon;
use gpui_kit::{base::TestSupportExt, div, prelude::*, svg, Hsla, Pixels, Role, SharedString, Svg};

pub(crate) fn icon(shape: Icon, size: Pixels, colour: Hsla) -> Svg {
    svg()
        .path(shape.path())
        .size(size)
        .flex_none()
        .text_color(colour)
}

pub(crate) fn sign(
    shape: Icon,
    size: Pixels,
    colour: Hsla,
    says: impl Into<SharedString>,
) -> impl IntoElement {
    let says = says.into();
    div()
        .id(says.clone())
        .role(Role::Label)
        .aria_label(says)
        .test_support()
        .flex_none()
        .child(icon(shape, size, colour))
}
