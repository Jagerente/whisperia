use whisperia::{desktop::DesktopLink, wake::Waker};
use whisperia_e2e::{gui::*, TestServer};

#[test]
fn tab_reaches_the_buttons_enter_presses_them_and_escape_closes_the_sheet() {
    let mut panda = window(named("Panda"));
    wait_for_text(&mut panda, "Servers");
    for _ in 0..2 {
        panda.tab();
    }
    panda.enter();
    wait_until(&mut panda, "the settings", |ui| ui.has("Close"));
    assert_eq!(panda.is_on("General"), Some(true));

    for _ in 0..3 {
        panda.tab();
    }
    picture(&panda, "52-focus-ring");
    panda.space();
    wait_for_switch(&mut panda, "Profile", true);

    panda.escape();
    wait_until(&mut panda, "the settings closing", |ui| !ui.has("Close"));
    assert!(panda.has_text("Servers"));
}

const IN_THE_RING: f32 = 2.0;
const TRAY: &str = "Minimize Whisperia to the system tray";

#[test]
fn a_switch_turned_with_the_mouse_wears_no_ring_and_one_reached_with_tab_does() {
    let (link, _desktop, _commands) = DesktopLink::channels(&Waker::default());
    let mut panda = opening(named("Panda")).desktop(link).open();
    wait_for_text(&mut panda, "Servers");
    press(&mut panda, "Settings");
    wait_for_switch(&mut panda, TRAY, true);
    let (x, y, _, height) = place_of(&panda, TRAY);
    let beside = (x - IN_THE_RING, y + height / 2.0);
    let ground = panda.colour_at(beside.0, beside.1).unwrap();

    press(&mut panda, TRAY);
    wait_for_switch(&mut panda, TRAY, false);
    assert_eq!(panda.focused().as_deref(), Some(TRAY));
    let clicked = panda.colour_at(beside.0, beside.1).unwrap();
    assert!(
        looks_like(clicked, ground),
        "a ring of {clicked:?} stays around the switch on {ground:?}"
    );

    panda.back_tab();
    panda.tab();
    assert_eq!(panda.focused().as_deref(), Some(TRAY));
    let reached = panda.colour_at(beside.0, beside.1).unwrap();
    assert!(
        !looks_like(reached, ground),
        "the switch reached with Tab shows no ring"
    );
    picture(&panda, "52c-a-switch-reached-with-tab");
}

#[test]
fn an_address_is_typed_straight_away_when_no_server_is_found() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    wait_for_text(&mut panda, "Servers");
    panda.type_text(&server.address());
    panda.enter();
    wait_for(&mut panda, "[listboxoption] New room");
}

#[test]
fn enter_goes_into_the_room_in_view() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut mouse = window(named("Mouse"));
    enter_general(&mut mouse, &server.address(), "Mouse");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    wait_for(&mut panda, "[button] Enter General");
    panda.enter();
    wait_for(&mut panda, "Panda (you)");
}

#[test]
fn the_first_name_is_typed_straight_away_and_saved_with_enter() {
    let mut panda = window(whisperia::config::Config::default());
    wait_for(&mut panda, "Set up your profile");
    panda.type_text("Panda");
    panda.enter();
    wait_until_gone(&mut panda, "Set up your profile");
    assert_eq!(panda.saved_settings().name, "Panda");
}

#[test]
fn escape_puts_a_popover_away() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    press(&mut panda, "Quick audio settings");
    wait_until(&mut panda, "the quick audio panel", |ui| {
        ui.has("All audio settings")
    });
    panda.escape();
    wait_until(&mut panda, "the quick audio panel put away", |ui| {
        !ui.has("All audio settings")
    });
}

#[test]
fn escape_folds_the_line_of_a_person() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut room = room_of(&server, &["Panda", "Mouse"]);
    let panda = &mut room[0];
    press(panda, "Mouse");
    wait_until(panda, "Mouse's line open", |ui| ui.has("Volume of Mouse"));
    panda.escape();
    wait_until(panda, "Mouse's line folded", |ui| {
        !ui.has("Volume of Mouse")
    });
}

#[test]
fn escape_empties_a_typed_room_password_before_it_closes_the_room_settings() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    press(&mut panda, "Room settings");
    type_into(&mut panda, "Room password", "owl");
    wait_until(&mut panda, "a way to set the password", |ui| {
        ui.has("Enter")
    });

    panda.escape();
    wait_until(&mut panda, "the password let go", |ui| !ui.has("Enter"));
    assert!(panda.has("Room size"), "the room settings stay open");

    panda.escape();
    wait_until(&mut panda, "the room settings closed", |ui| {
        !ui.has("Room size")
    });
}

#[test]
fn the_down_arrow_turns_a_person_down() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut room = room_of(&server, &["Panda", "Mouse"]);
    let panda = &mut room[0];
    press(panda, "Mouse");
    slide(panda, "Volume of Mouse", 4.0);
    wait_for_value(panda, "Volume of Mouse", "4");
    panda.down();
    wait_for_value(panda, "Volume of Mouse", "3");
    assert!(panda.has_text("+3 dB"), "{}", panda.screen());
}

#[test]
fn the_down_arrow_turns_a_watched_screen_down() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    slide(raccoon, "Volume of Panda's screen", -6.0);
    wait_for_value(raccoon, "Volume of Panda's screen", "-6");
    raccoon.down();
    wait_for_value(raccoon, "Volume of Panda's screen", "-7");
    assert_eq!(raccoon.saved_settings().person_screen_volume("Panda"), -7.0);
}

#[test]
fn the_down_arrow_makes_a_new_room_smaller() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    slide(&mut panda, "Size of the new room", 5.0);
    wait_for_text(&mut panda, "5 people");
    panda.down();
    wait_for_value(&mut panda, "Size of the new room", "4");
    assert!(panda.has_text("4 people"), "{}", panda.screen());
}

#[test]
fn the_down_arrow_turns_the_speakers_down() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    press(&mut panda, "Quick audio settings");
    slide(&mut panda, "Speaker volume", 120.0);
    wait_for_value(&mut panda, "Speaker volume", "120");
    panda.down();
    wait_for_value(&mut panda, "Speaker volume", "119");
    assert!(panda.has_text("119 %"), "{}", panda.screen());
}

#[test]
fn tab_reaches_the_room_settings_and_enter_opens_them() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    panda.tab();
    picture(&panda, "52b-focus-ring-in-a-room");
    panda.enter();
    wait_until(&mut panda, "the room settings", |ui| ui.has("Room size"));
}

const MORE_STOPS_THAN_A_SHEET_HAS: usize = 40;

#[track_caller]
fn tab_to(ui: &mut Window, label: &str) {
    for _ in 0..MORE_STOPS_THAN_A_SHEET_HAS {
        ui.tab();
        if ui.focused().as_deref() == Some(label) {
            return;
        }
    }
    panic!(
        "Tab never reached \"{label}\". The window says:\n{}",
        ui.screen()
    );
}

#[test]
fn tab_goes_around_an_open_sheet_and_never_behind_it() {
    let mut panda = window(named("Panda"));
    wait_for_text(&mut panda, "Servers");
    let behind = panda.labels_starting_with("");
    assert!(behind.contains(&"Connect".to_owned()), "{behind:?}");
    press(&mut panda, "Settings");
    wait_until(&mut panda, "the settings", |ui| ui.has("Close"));

    let mut reached = Vec::new();
    for _ in 0..MORE_STOPS_THAN_A_SHEET_HAS {
        panda.tab();
        reached.extend(panda.focused());
    }
    for _ in 0..MORE_STOPS_THAN_A_SHEET_HAS {
        panda.back_tab();
        reached.extend(panda.focused());
    }
    assert_eq!(reached.len(), 2 * MORE_STOPS_THAN_A_SHEET_HAS);
    assert!(reached.contains(&"Close".to_owned()), "{reached:?}");
    let escaped: Vec<&String> = reached
        .iter()
        .filter(|label| behind.contains(label))
        .collect();
    assert!(escaped.is_empty(), "Tab left the sheet for {escaped:?}");
}

#[test]
fn enter_on_a_focused_button_presses_that_button_and_not_the_sheet() {
    let mut two = two_with_screens();
    let panda = &mut two.panda;
    open_the_picker(panda);
    press(panda, "Screen 2");
    wait_for_switch(panda, "Screen 2", true);
    tab_to(panda, "Cancel");
    panda.enter();
    wait_until_gone(panda, "Share your screen");
    assert_eq!(two.panda_screen.shares_started(), 0);
}

#[test]
fn f11_fills_the_screen_after_watching_from_a_card() {
    let mut two = room_with_a_share();
    say(&mut two.panda, "Look");
    let raccoon = &mut two.raccoon;
    wait_for_text(raccoon, "Look");
    let sender = raccoon.labels_starting_with("Panda, ");
    assert_eq!(sender.len(), 1, "{}", raccoon.screen());
    press(raccoon, &sender[0]);
    press(raccoon, "Watch the screen of Panda");
    wait_for(raccoon, "[button] Stop watching Panda");
    raccoon.f11();
    wait_until(raccoon, "full screen by f11", |ui| {
        ui.has("Leave full screen")
    });
}

#[test]
fn f11_and_escape_work_after_the_crown_is_handed_over_from_the_open_room_settings() {
    let mut two = two_with_screens();
    share(&mut two.raccoon, "Screen 1");
    let panda = &mut two.panda;
    wait_for(panda, "[button] Watch what Raccoon shows");
    watch(panda, "Raccoon");
    press(panda, "Room settings");
    wait_until(panda, "the room settings", |ui| ui.has("Room size"));
    press(panda, "Raccoon");
    press(panda, "Make Raccoon the host");
    press(panda, "Hand the crown to Raccoon");
    wait_until(panda, "the room settings gone", |ui| !ui.has("Room size"));

    panda.f11();
    wait_until(panda, "full screen by f11", |ui| {
        ui.has("Leave full screen")
    });
    panda.escape();
    wait_until(panda, "full screen left by esc", |ui| ui.has("Full screen"));
}
