use gpui_kit::{div, prelude::*, px, App, Context, Div, Entity, Pixels, SharedString, Window};
use whisperia_proto::control::RoomLimit;

use crate::gui::{
    theme,
    widgets::{slider, Said, Slider},
    words::Seats,
};

const PAST_THE_MOST: u8 = RoomLimit::MOST + 1;
const WORDS: Pixels = px(72.0);

fn seats_at(along: f32) -> Seats {
    let along = along.round();
    Seats {
        any: along >= f32::from(PAST_THE_MOST),
        most: (along as u8).clamp(RoomLimit::FEWEST, RoomLimit::MOST),
    }
}

fn along(seats: Seats) -> u8 {
    match seats.limit() {
        Some(limit) => limit.get(),
        None => PAST_THE_MOST,
    }
}

pub(crate) fn seats_in_words(seats: Seats) -> String {
    match seats.limit() {
        Some(limit) => format!("{limit} people"),
        None => "No limit".to_owned(),
    }
}

pub(crate) fn size_slider(
    sized: impl Fn(Seats, &mut Window, &mut App) + 'static,
    settled: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut Context<Slider>,
) -> Slider {
    Slider::new(
        f32::from(RoomLimit::FEWEST)..=f32::from(PAST_THE_MOST),
        move |along, window, cx| sized(seats_at(along), window, cx),
        settled,
        window,
        cx,
    )
}

pub(crate) fn room_size(
    label: impl Into<SharedString>,
    size: &Entity<Slider>,
    seats: Seats,
    words: Said,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme::SPACE_S)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(slider(size, label, f32::from(along(seats)))),
        )
        .child(words.w(WORDS).flex_none().text_right())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_the_most_seats_there_is_no_limit() {
        assert_eq!(seats_at(26.0).limit(), None);
        assert_eq!(seats_at(25.0).limit(), Some(RoomLimit::new(25)));
        assert_eq!(seats_at(2.0).limit(), Some(RoomLimit::new(2)));
        assert_eq!(seats_at(2.4).limit(), Some(RoomLimit::new(2)));
        assert_eq!(seats_at(0.0).limit(), Some(RoomLimit::new(2)));
        assert_eq!(seats_at(f32::NAN).limit(), Some(RoomLimit::new(2)));
    }

    #[test]
    fn seats_stand_on_the_slider_where_they_were_put() {
        for put in RoomLimit::FEWEST..=PAST_THE_MOST {
            assert_eq!(along(seats_at(f32::from(put))), put);
        }
        assert_eq!(along(Seats::of(None)), PAST_THE_MOST);
    }

    #[test]
    fn a_size_is_said_in_people() {
        assert_eq!(seats_in_words(seats_at(2.0)), "2 people");
        assert_eq!(seats_in_words(seats_at(26.0)), "No limit");
    }
}
