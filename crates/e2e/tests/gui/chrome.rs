use whisperia::gui::{Harness, Token};
use whisperia_e2e::{gui::*, TestServer};

const WINDOW_BUTTONS: [&str; 3] = [
    "Minimize the window",
    "Maximize the window",
    "Close the window",
];

fn strip_height(ui: &Harness) -> f32 {
    let (_, top, _, height) = place_of(ui, "Close the window");
    top + height
}

#[track_caller]
fn only_the_window_buttons_reach_into_the_strip(ui: &Harness, page: &str) {
    let strip = strip_height(ui);
    let under: Vec<String> = ui
        .labels_reaching_above(strip)
        .into_iter()
        .filter(|label| !WINDOW_BUTTONS.contains(&label.as_str()))
        .collect();
    assert!(
        under.is_empty(),
        "on {page} {under:?} reach under the strip that moves the window. The window says:\n{}",
        ui.screen()
    );
}

#[test]
fn the_window_buttons_stand_in_the_top_right_corner() {
    let mut panda = window(named("Panda"));
    wait_for_text(&mut panda, "Servers");
    let (right, _) = panda.viewport();
    let mut left_of = right;
    for label in WINDOW_BUTTONS.iter().rev() {
        let (x, y, width, _) = place_of(&panda, label);
        assert_eq!(y, 0.0, "\"{label}\" is not at the top");
        assert_eq!(
            x + width,
            left_of,
            "\"{label}\" does not follow its neighbour"
        );
        left_of = x;
    }
}

#[test]
fn nothing_to_press_lies_under_the_strip_that_moves_the_window() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    wait_for_text(&mut panda, "Servers");
    only_the_window_buttons_reach_into_the_strip(&panda, "the servers");

    press(&mut panda, "Settings");
    wait_until(&mut panda, "the settings", |ui| ui.has("Close"));
    only_the_window_buttons_reach_into_the_strip(&panda, "the settings");
    press(&mut panda, "Close");
    wait_until(&mut panda, "the settings closing", |ui| !ui.has("Close"));

    reach(&mut panda, &server.address());
    only_the_window_buttons_reach_into_the_strip(&panda, "the rooms");

    press(&mut panda, "Open");
    wait_for(&mut panda, "Panda (you)");
    only_the_window_buttons_reach_into_the_strip(&panda, "the room");
}

#[test]
fn the_way_back_to_a_put_away_share_lies_below_the_strip() {
    let mut two = room_with_a_share();
    let raccoon = &mut two.raccoon;
    press(raccoon, "Hide what is shared");
    wait_for(raccoon, "[button] Show what is shared");
    only_the_window_buttons_reach_into_the_strip(raccoon, "the chat with a share put away");
}

const SMALLEST: (f32, f32) = (720.0, 520.0);

#[test]
fn a_sheet_in_the_smallest_window_stays_below_the_strip() {
    let mut panda = window(named("Panda"));
    wait_for_text(&mut panda, "Servers");
    let (width, height) = SMALLEST;
    panda.resize(width, height);
    press(&mut panda, "Settings");
    wait_until(&mut panda, "the settings", |ui| ui.has("Close"));
    let middle = width / 2.0;
    let top = panda.colour_at(middle, 1.0).unwrap();
    let bottom_of_the_strip = panda.colour_at(middle, strip_height(&panda) - 1.0).unwrap();
    assert!(
        looks_like(bottom_of_the_strip, top),
        "the sheet reaches under the strip: {bottom_of_the_strip:?} under {top:?}"
    );
}

#[track_caller]
fn the_strip_shows_the_sidebar_and_the_page(ui: &Harness, page: &str) {
    for (x, token) in [
        (LEFT_SIDE / 2.0, Token::Surface),
        (LEFT_SIDE + 40.0, Token::Window),
    ] {
        let painted = ui.colour_at(x, 1.0).unwrap();
        assert!(
            looks_like(painted, ui.colour(token)),
            "on {page} the top edge at {x} is {painted:?}, not {token:?}"
        );
    }
}

#[test]
fn the_sidebar_runs_up_to_the_top_edge_of_the_window() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    the_strip_shows_the_sidebar_and_the_page(&panda, "the rooms");

    press(&mut panda, "Open");
    wait_for(&mut panda, "Panda (you)");
    the_strip_shows_the_sidebar_and_the_page(&panda, "the room");
}
