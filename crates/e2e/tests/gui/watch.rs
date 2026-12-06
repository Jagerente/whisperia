use std::time::{Duration, Instant};

use whisperia::{
    desktop::DesktopEvent,
    screen::{fake::FakeScreen, SourceNews},
};
use whisperia_e2e::{gui::*, net, TestServer};

#[track_caller]
fn pictures_shown(watcher: &mut Window, other: &mut Window, screen: &FakeScreen, at_least: usize) {
    let deadline = Instant::now() + PATIENCE;
    loop {
        watcher.tick();
        other.tick();
        let shown = screen
            .viewers()
            .first()
            .map(|viewer| viewer.shown().len())
            .unwrap_or_default();
        if shown >= at_least {
            return;
        }
        assert!(Instant::now() < deadline, "only {shown} pictures");
        std::thread::sleep(Duration::from_millis(20));
    }
}

const STOP: &str = "Stop watching Panda";
const VOLUME: &str = "Volume of Panda's screen";
const WAITING: &str = "Waiting for Panda's picture...";
const OFFER: &str = "Watch what Panda shows";
const SHOWN: u8 = 200;
const HIDDEN: u8 = 60;
const RESTS_SEVERAL_TIMES: usize = 40;

fn three_with_two_shares(server: &TestServer) -> Vec<Window> {
    let mut room = room_of(server, &["Panda", "Raccoon", "Fox"]);
    share(&mut room[0], "Screen 1");
    share(&mut room[2], "Screen 1");
    wait_for(&mut room[1], "[button] Watch what Fox shows");
    wait_for(&mut room[1], "[button] Watch what Panda shows");
    room
}

#[test]
fn watching_starts_on_a_keyframe_and_waits_for_the_first_picture() {
    let mut two = room_with_a_share();
    let screen = two.panda_screen.clone();
    wait_until(&mut two.panda, "the share under way", |_| {
        screen.pictures_sent() > 20
    });
    press(&mut two.raccoon, OFFER);
    pictures_shown(&mut two.raccoon, &mut two.panda, &two.raccoon_screen, 20);
    let shown = two.raccoon_screen.viewers()[0].shown();
    assert!(shown[0].0, "the first picture is a keyframe: {shown:?}");
    assert!(
        shown.windows(2).all(|w| w[1].1 == w[0].1 + 1),
        "no picture is missing: {shown:?}"
    );

    wait_for(&mut two.raccoon, &format!("[button] {STOP}"));
    assert!(two.raccoon.has_text(WAITING), "{}", two.raccoon.screen());
    assert!(two.raccoon.has(VOLUME));
    assert!(!two.raccoon.has(OFFER));
    picture(&two.raccoon, "10-watching");
}

#[test]
fn the_sharer_sees_who_watches() {
    let mut two = room_with_a_share();
    assert!(!two.panda.screen().contains("watches your screen"));
    watch(&mut two.raccoon, "Panda");
    wait_for(&mut two.panda, "Raccoon watches your screen");
    assert!(!two.panda.screen().contains("watching"));
    assert!(!two.raccoon.screen().contains("watches your screen"));
    wait_for_colour(
        &mut two.panda,
        "Raccoon watches your screen",
        |(r, g, b)| r > g + 80 && (g - b).abs() < 40,
    );
    picture(&two.panda, "15-watched");
    assert!(two.raccoon.has_text("LIVE"));
    assert!(!two.raccoon.has("Watch Panda's screen"));
}

#[test]
fn viewer_controls_show_only_under_the_mouse() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    raccoon.mouse_leaves();
    wait_for_brightness(raccoon, STOP, |bright| bright < HIDDEN);
    hover(raccoon, "Full screen");
    wait_for_brightness(raccoon, STOP, |bright| bright > SHOWN);
    hover(raccoon, VOLUME);
    wait_for_brightness(raccoon, STOP, |bright| bright > SHOWN);
    raccoon.mouse_leaves();
    wait_for_brightness(raccoon, STOP, |bright| bright < HIDDEN);

    let line = |ui: &Window, label: &str| middle_of(ui, label).1;
    let slider = line(raccoon, VOLUME);
    for button in ["Mute Panda's screen", "Full screen", STOP] {
        assert!(
            (line(raccoon, button) - slider).abs() < 1.0,
            "{button} stands in the row of the volume"
        );
    }
}

#[test]
fn viewer_controls_go_away_when_the_mouse_rests_on_the_picture() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    hover(raccoon, WAITING);
    wait_for_brightness(raccoon, STOP, |bright| bright > SHOWN);
    wait_for_brightness(raccoon, "Hide what is shared", |bright| bright > SHOWN);
    picture(raccoon, "10b-watching-with-the-mouse-over");
    wait_for_brightness(raccoon, STOP, |bright| bright < HIDDEN);
    wait_for_brightness(raccoon, "Hide what is shared", |bright| bright < HIDDEN);
    wait_for_brightness(raccoon, "Hide the chat", |bright| bright < HIDDEN);
}

#[test]
fn viewer_controls_stay_while_the_mouse_rests_on_them() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    hover(raccoon, WAITING);
    wait_for_brightness(raccoon, STOP, |bright| bright > SHOWN);
    wait_for_brightness(raccoon, STOP, |bright| bright < HIDDEN);
    hover(raccoon, STOP);
    for _ in 0..RESTS_SEVERAL_TIMES {
        raccoon.tick();
    }
    assert!(
        raccoon.brightest_in(STOP).unwrap() > SHOWN,
        "the bar went away from under the mouse"
    );
}

#[test]
fn screen_volume_mutes_and_comes_back() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    slide(raccoon, VOLUME, -6.0);
    wait_for_value(raccoon, VOLUME, "-6");
    press(raccoon, "Mute Panda's screen");
    wait_until(raccoon, "the screen muted", |ui| {
        ui.has("Unmute Panda's screen")
    });
    assert_eq!(raccoon.value_of(VOLUME).as_deref(), Some("-30"));
    hover(raccoon, "Unmute Panda's screen");
    picture(raccoon, "17-screen-muted");
    raccoon.mouse_leaves();
    press(raccoon, "Unmute Panda's screen");
    wait_for_value(raccoon, VOLUME, "-6");
}

#[test]
fn the_screen_volume_is_kept_for_the_next_time() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    slide(&mut two.raccoon, VOLUME, -6.0);
    wait_for_value(&mut two.raccoon, VOLUME, "-6");
    assert_eq!(
        two.raccoon.saved_settings().person_screen_volume("Panda"),
        -6.0
    );
}

#[test]
fn a_persons_line_turns_their_voice_and_their_screen() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    slide(raccoon, VOLUME, -6.0);
    wait_for_value(raccoon, VOLUME, "-6");
    press(raccoon, "Panda");
    wait_until(raccoon, "Panda's line open", |ui| ui.has("Volume of Panda"));
    assert_eq!(
        raccoon.values_of(VOLUME),
        ["-6", "-6"],
        "the line and the picture turn the same screen"
    );
    slide(raccoon, "Volume of Panda", 4.0);
    wait_for_text(raccoon, "+4 dB");
    picture(raccoon, "12-person-open");
    press(raccoon, "Panda");
    wait_until(raccoon, "Panda's line closed", |ui| {
        !ui.has("Volume of Panda")
    });
    let before = two
        .raccoon_screen
        .viewers()
        .first()
        .map_or(0, |viewer| viewer.shown().len());
    pictures_shown(
        &mut two.raccoon,
        &mut two.panda,
        &two.raccoon_screen,
        before + 10,
    );
}

#[test]
fn full_screen_by_button_esc_and_f11() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    press(raccoon, "Full screen");
    wait_until(raccoon, "full screen", |ui| ui.has("Leave full screen"));
    raccoon.escape();
    wait_until(raccoon, "full screen left by esc", |ui| {
        ui.has("Full screen")
    });
    raccoon.f11();
    wait_until(raccoon, "full screen by f11", |ui| {
        ui.has("Leave full screen")
    });
    assert!(
        !raccoon.has("Leave the room"),
        "the picture has the window to itself"
    );
    assert!(!raccoon.has("Hide what is shared"));
    raccoon.f11();
    wait_until(raccoon, "full screen left by f11", |ui| {
        ui.has("Leave the room")
    });
}

#[test]
fn a_double_click_on_the_picture_fills_the_screen_and_gives_it_back() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    assert!(raccoon.double_press("Panda's screen"));
    wait_until(raccoon, "full screen", |ui| ui.has("Leave full screen"));
    assert!(raccoon.double_press("Panda's screen"));
    wait_until(raccoon, "full screen left", |ui| ui.has("Full screen"));
    assert!(raccoon.has(STOP), "a double click does not stop watching");
}

#[test]
fn what_is_shared_is_put_away_and_brought_back() {
    let mut two = room_with_a_share();
    let raccoon = &mut two.raccoon;
    press(raccoon, "Hide what is shared");
    wait_until(raccoon, "the offer put away", |ui| !ui.has(OFFER));
    assert!(!raccoon.has("Hide what is shared"));
    picture(raccoon, "36c-what-is-shared-put-away");
    press(raccoon, "Show what is shared");
    wait_for(raccoon, &format!("[button] {OFFER}"));
    assert!(!raccoon.has("Show what is shared"));
}

#[test]
fn putting_what_is_shared_away_stops_watching() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    press(raccoon, "Hide what is shared");
    wait_until(raccoon, "the picture put away", |ui| !ui.has(STOP));
    press(raccoon, "Show what is shared");
    wait_for(raccoon, &format!("[button] {OFFER}"));
}

#[test]
fn hiding_what_is_shared_gives_the_chat_its_room() {
    let mut two = room_with_a_share();
    let raccoon = &mut two.raccoon;
    let (narrow, _) = middle_of(raccoon, "Message");
    press(raccoon, "Hide what is shared");
    wait_until(raccoon, "the offer hidden", |ui| !ui.has(OFFER));
    let (wide, _) = middle_of(raccoon, "Message");
    assert!(
        wide < narrow - 100.0,
        "the chat did not get its room back: {wide} against {narrow}"
    );
    picture(raccoon, "36-chat-alone");
    press(raccoon, "Watch Panda's screen");
    wait_for(raccoon, &format!("[button] {STOP}"));
    wait_for(&mut two.panda, "Raccoon watches your screen");
}

#[test]
fn the_chat_beside_the_stage_is_hidden_and_shown() {
    let mut two = room_with_a_share();
    let raccoon = &mut two.raccoon;
    let (beside, _) = middle_of(raccoon, OFFER);
    press(raccoon, "Hide the chat");
    wait_until(raccoon, "the chat hidden", |ui| ui.has("Show the chat"));
    let (alone, _) = middle_of(raccoon, OFFER);
    assert!(
        alone > beside + 100.0,
        "the stage did not take the room of the chat: {alone} against {beside}"
    );
    press(raccoon, "Show the chat");
    wait_until(raccoon, "the chat shown", |ui| ui.has("Hide the chat"));
    assert_eq!(middle_of(raccoon, OFFER).0, beside);
}

#[test]
fn unread_messages_stay_in_sight_while_the_other_controls_rest() {
    let mut two = room_with_a_share();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fox = runtime.block_on(net::member(two.server.addr(), "Fox"));
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    press(raccoon, "Hide the chat");
    wait_until(raccoon, "the chat hidden", |ui| ui.has("Show the chat"));
    hover(raccoon, WAITING);
    wait_for_brightness(raccoon, "Show the chat", |bright| bright < HIDDEN);
    net::say(&fox.session, "Hello World!");
    wait_for_text(raccoon, "1 unread message");
    wait_for_brightness(raccoon, "Show the chat", |bright| bright > SHOWN);
    assert!(
        raccoon.brightest_in(STOP).unwrap() < HIDDEN,
        "a message brought the bar back over the picture"
    );
    picture(raccoon, "10d-unread-while-watching");
    press(raccoon, "Show the chat");
    wait_until_text_gone(raccoon, "1 unread message");
}

#[test]
fn a_narrow_window_has_no_chat_beside_the_stage() {
    let mut two = room_with_a_share();
    let raccoon = &mut two.raccoon;
    assert!(raccoon.has("Hide the chat"));
    raccoon.resize(720.0, 520.0);
    wait_until(raccoon, "the chat button gone", |ui| {
        !ui.has("Hide the chat") && !ui.has("Show the chat")
    });
    assert!(raccoon.has("Hide what is shared"));
    watch(raccoon, "Panda");
    hover(raccoon, STOP);
    picture(raccoon, "10c-watching-in-the-smallest-window");
}

#[test]
fn stopping_watching_brings_the_offer_back() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    press(&mut two.raccoon, STOP);
    wait_for(&mut two.raccoon, &format!("[button] {OFFER}"));
    assert!(!two.raccoon.has(STOP));
}

#[test]
fn stopping_watching_is_told_to_the_sharer() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    wait_for(&mut two.panda, "Raccoon watches your screen");
    press(&mut two.raccoon, STOP);
    wait_until_gone(&mut two.panda, "Raccoon watches your screen");
}

#[test]
fn a_share_that_stops_under_a_full_screen_watcher_says_so() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    press(&mut two.raccoon, "Full screen");
    wait_until(&mut two.raccoon, "full screen", |ui| {
        ui.has("Leave full screen")
    });
    two.desktop.send(DesktopEvent::ToggleShare).unwrap();
    wait_until(&mut two.panda, "the share stopped", |ui| {
        !ui.has("Stop sharing my screen")
    });
    wait_for_text(&mut two.raccoon, "Panda stopped sharing");
    assert!(two.raccoon.has("Leave the room"), "full screen is left");
    wait_until(&mut two.raccoon, "the picture gone", |ui| !ui.has(STOP));
    wait_until_text_gone(&mut two.raccoon, "Panda stopped sharing");
    wait_for(&mut two.raccoon, "Panda stopped sharing their screen");
}

#[test]
fn a_minimized_share_says_so_on_its_offer() {
    let mut two = room_with_a_share();
    let told = "The window is minimized: the others see its last picture until you open it.";
    two.panda_screen.tell_what_is_shared(SourceNews::Minimized);
    wait_for_text(&mut two.panda, told);
    wait_for_text(&mut two.raccoon, "The window is minimized right now");
    picture(&two.raccoon, "09b-a-minimized-offer");
    two.panda_screen.tell_what_is_shared(SourceNews::Restored);
    wait_until_text_gone(&mut two.panda, told);
    wait_until_text_gone(&mut two.raccoon, "The window is minimized right now");
}

#[test]
fn offers_wait_on_a_shelf_while_a_screen_is_watched() {
    let server = TestServer::start("DESKTOP-HB21");
    let mut room = three_with_two_shares(&server);
    let raccoon = &mut room[1];
    let big = middle_of(raccoon, "Watch what Fox shows").1;
    picture(raccoon, "33-two-offers");

    watch(raccoon, "Panda");
    let small = middle_of(raccoon, "Watch what Fox shows").1;
    assert!(
        small > big + 200.0,
        "Fox's offer stayed beside the picture: {small} against {big}"
    );
    picture(raccoon, "34-one-watched");

    share(raccoon, "Screen 1");
    assert!(raccoon.has(STOP), "sharing does not stop watching");
    assert_eq!(middle_of(raccoon, "Watch what Fox shows").1, small);
    let mine = raccoon.text_bounds("You are sharing Screen 1");
    assert!(
        mine.iter()
            .any(|(_, top, _, height)| (top + height / 2.0 - small).abs() < 1.0),
        "my own share stands on the shelf too: {mine:?} against {small}"
    );
    hover(raccoon, STOP);
    picture(raccoon, "34b-watching-and-sharing");

    press(raccoon, STOP);
    wait_until(raccoon, "the offers large again", |ui| {
        ui.middle_of("Watch what Fox shows")
            .is_some_and(|(_, y)| y < small - 200.0)
    });
}

#[test]
fn only_one_screen_is_watched_at_a_time() {
    let server = TestServer::start("DESKTOP-HB21");
    let mut room = three_with_two_shares(&server);
    let raccoon = &mut room[1];
    watch(raccoon, "Panda");
    press(raccoon, "Watch what Fox shows");
    wait_for(raccoon, "[button] Stop watching Fox");
    assert!(!raccoon.has(STOP));
    assert!(raccoon.has(OFFER));
    hover(raccoon, "Stop watching Fox");
    picture(raccoon, "35-switched");
}

#[test]
fn the_sharers_are_told_when_a_watcher_goes_to_another_screen() {
    let server = TestServer::start("DESKTOP-HB21");
    let mut room = three_with_two_shares(&server);
    let [panda, raccoon, fox] = &mut room[..] else {
        unreachable!("three were asked for");
    };
    watch(raccoon, "Panda");
    wait_for(panda, "Raccoon watches your screen");
    watch(raccoon, "Fox");
    wait_until_gone(panda, "Raccoon watches your screen");
    wait_for(fox, "Raccoon watches your screen");
    press(raccoon, "Stop watching Fox");
    wait_until_gone(fox, "Raccoon watches your screen");
}

#[test]
fn a_screen_that_cannot_be_shown_says_why() {
    let mut two = room_with_a_share();
    two.raccoon_screen
        .cannot_view
        .store(true, std::sync::atomic::Ordering::Relaxed);
    press(&mut two.raccoon, OFFER);
    wait_for_text(
        &mut two.raccoon,
        "Cannot watch: the window has no video card to show the screen with",
    );
    assert!(two.raccoon.has(OFFER));
    assert!(!two.raccoon.has(STOP));
}
