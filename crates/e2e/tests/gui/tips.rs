use whisperia_e2e::{gui::*, TestServer};

#[track_caller]
fn tip_of(ui: &mut Window, button: &str, tip: &str) {
    assert!(
        !ui.has_text(tip),
        "\"{tip}\" is said before its button is pointed at"
    );
    hover(ui, button);
    wait_for_text(ui, tip);
    ui.mouse_leaves();
    wait_until_text_gone(ui, tip);
}

#[test]
fn the_servers_page_says_what_its_icons_do_when_pointed_at() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    press(&mut panda, "Disconnect");
    wait_for(&mut panda, "Connect to DESKTOP-AV83");
    panda.mouse_leaves();
    tip_of(&mut panda, "Forget DESKTOP-AV83", "Forget");
    hover(&mut panda, "Forget DESKTOP-AV83");
    wait_for_text(&mut panda, "Forget");
    picture(&panda, "54-tip-on-the-servers-page");
    panda.mouse_leaves();
    tip_of(&mut panda, "Settings", "Settings");
}

#[test]
fn the_rooms_page_says_what_its_icons_do_when_pointed_at() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    tip_of(&mut panda, "Disconnect", "Disconnect");
    tip_of(&mut panda, "Settings", "Settings");
}

#[test]
fn the_stage_says_what_its_buttons_do_when_pointed_at() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    let raccoon = &mut two.raccoon;
    raccoon.mouse_leaves();
    tip_of(raccoon, "Full screen", "Full screen");
    tip_of(raccoon, "Mute Panda's screen", "Mute");
    tip_of(raccoon, "Stop watching Panda", "Stop watching");
    tip_of(raccoon, "Hide the chat", "Hide the chat");
    tip_of(raccoon, "Hide what is shared", "Hide what is shared");
    hover(raccoon, "Full screen");
    wait_for_text(raccoon, "Full screen");
    picture(raccoon, "53-tip-on-the-stage");
}

#[test]
fn the_chat_says_what_its_buttons_do_when_pointed_at() {
    let server = TestServer::start("DESKTOP-6TNC");
    let mut room = room_of(&server, &["Panda", "Raccoon"]);
    let [panda, raccoon] = &mut room[..] else {
        unreachable!("two were asked for");
    };
    say(raccoon, "Hello World!");
    wait_for_text(panda, "Hello World!");
    panda.mouse_leaves();
    tip_of(panda, "Copy the message: Hello World!", "Copy");
    tip_of(panda, "Send", "Send");
}
