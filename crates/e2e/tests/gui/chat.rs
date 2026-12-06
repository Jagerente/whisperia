use std::{sync::Arc, time::Duration};

use whisperia::{
    desktop::{DesktopEvent, DesktopLink},
    gui::Token,
    preview::{fake::FakePreviews, LinkPreview, Picture},
    wake::Waker,
};
use whisperia_e2e::{gui::*, TestServer};
use whisperia_proto::control::MAX_CHAT_CHARS;

const LINK: &str = "https://github.com/Jagerente/whisperia";
const MORE_LINES_THAN_FIT: usize = 40;
const FAR: f32 = 2000.0;
const BESIDE_THE_STAGE: f32 = 320.0;
const LOSS_NOTICED: Duration = Duration::from_secs(20);

fn two_in_a_room() -> (TestServer, Window, Window) {
    let server = TestServer::start("DESKTOP-6TNC");
    let mut room = room_of(&server, &["Panda", "Raccoon"]);
    let raccoon = room.pop().expect("two were asked for");
    let panda = room.pop().expect("two were asked for");
    (server, panda, raccoon)
}

fn two_in_a_room_with_a_preview() -> (TestServer, Window, Window) {
    let server = TestServer::start("DESKTOP-6TNC");
    let previews = FakePreviews::default().with(
        LINK,
        LinkPreview {
            site: "GitHub".into(),
            title: Some(
                "GitHub - Jagerente/whisperia: Self hosted voice chat with screen sharing, on a server of your own"
                    .into(),
            ),
            description: Some("Voice chat with screen sharing, on a server of your own.".into()),
            picture: Some(Picture::plain(400, 210, [30, 36, 51, 255])),
        },
    );
    let mut panda = opening(named("Panda")).previews(Arc::new(previews)).open();
    enter_general(&mut panda, &server.address(), "Panda");
    let mut raccoon = window(named("Raccoon"));
    enter_general(&mut raccoon, &server.address(), "Raccoon");
    wait_until(&mut panda, "Raccoon in the room", |ui| ui.has("Raccoon"));
    (server, panda, raccoon)
}

fn is_a_time(text: &str) -> bool {
    let digits = text.chars().filter(char::is_ascii_digit).count();
    text.len() == 5 && text.as_bytes()[2] == b':' && digits == 4
}

fn a_long_talk(talker: &mut Window, listener: &mut Window) -> String {
    for n in 1..=MORE_LINES_THAN_FIT {
        say(talker, &format!("line {n}"));
    }
    let last = format!("line {MORE_LINES_THAN_FIT}");
    wait_for_text(listener, &last);
    last
}

#[track_caller]
fn read_from_the_beginning(ui: &mut Window) {
    wait_until(ui, "the first line of the chat", |ui| {
        ui.scroll("Messages", -FAR);
        ui.has_text("line 1")
    });
}

#[track_caller]
fn stands_inside_the_messages(ui: &Window, text: &str) {
    let (left, top, width, height) = place_of(ui, "Messages");
    let (x, y, across, down) = place_of(ui, text);
    assert!(
        x >= left && x + across <= left + width && y >= top && y + down <= top + height,
        "\"{text}\" at {:?} does not stand inside the messages at {:?}",
        (x, y, across, down),
        (left, top, width, height)
    );
}

#[test]
fn consecutive_messages_are_grouped_under_one_name() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let before = panda.count_text("Raccoon");

    say(&mut raccoon, "Hello World!");
    wait_for_text(&mut panda, "Hello World!");
    say(&mut raccoon, "ave 83 \\o/");
    wait_for_text(&mut panda, "ave 83 \\o/");
    say(&mut panda, "IKEA");
    say(&mut panda, "Nice, www.rust-lang.org too");
    wait_for_text(&mut panda, "Nice, www.rust-lang.org too");
    assert_eq!(
        panda.count_text("Raccoon"),
        before + 1,
        "two messages in a row stand under one name\n{}",
        panda.screen()
    );
    picture(&panda, "11-chat");
}

#[test]
fn ones_own_messages_stand_under_ones_name_in_line_with_the_others() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let names = panda.count_text("Panda");
    say(&mut raccoon, "Hello World!");
    wait_for_text(&mut panda, "Hello World!");
    say(&mut panda, "IKEA");
    wait_for_text(&mut panda, "IKEA");
    let (theirs, ..) = place_of(&panda, "Hello World!");
    let (mine, ..) = place_of(&panda, "IKEA");
    assert_eq!(mine, theirs);
    assert_eq!(panda.count_text("Panda"), names + 1);
}

#[test]
fn a_message_and_a_note_say_when_they_were_written() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    say(&mut raccoon, "Hello World!");
    wait_for_text(&mut panda, "Hello World!");
    let times: Vec<String> = panda
        .texts()
        .into_iter()
        .filter(|text| is_a_time(text))
        .collect();
    assert_eq!(
        times.len(),
        2,
        "Raccoon joined, then said\n{}",
        panda.screen()
    );
}

#[test]
fn pointing_at_a_message_leaves_its_line_as_it_was() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    panda.use_dark_colours(false);
    say(&mut raccoon, "Hello World!");
    wait_for_text(&mut panda, "Hello World!");
    panda.tick();
    let unpointed = panda
        .brightest_in("Hello World!")
        .expect("the message is shown");
    hover(&mut panda, "Hello World!");
    let pointed = panda
        .brightest_in("Hello World!")
        .expect("the message is shown");
    assert_eq!(pointed, unpointed);
}

#[test]
fn the_send_button_sits_inside_the_message_field() {
    let server = TestServer::start("DESKTOP-6TNC");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    let (left, top, width, height) = place_of(&panda, "Message");
    let (x, y, across, down) = place_of(&panda, "Send");
    assert!(
        x >= left + width && y >= top && y < top + height,
        "Send at ({x}, {y}) does not follow the text at {:?}",
        (left, top, width, height)
    );
    let beside = panda.colour_at(x + across + 2.0, y + down / 2.0).unwrap();
    let fills = [
        panda.colour(Token::Raised),
        panda.colour(Token::RaisedHover),
    ];
    assert!(
        fills.iter().any(|fill| looks_like(beside, *fill)),
        "right of Send is {beside:?}, not the fill of the field {fills:?}"
    );
}

#[test]
fn a_chat_with_nothing_said_tells_what_it_is_for() {
    let server = TestServer::start("DESKTOP-6TNC");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    assert!(
        panda.has_text("Messages to the room appear here."),
        "{}",
        panda.screen()
    );
    say(&mut panda, "IKEA");
    wait_until_text_gone(&mut panda, "Messages to the room appear here.");
    picture(&panda, "11a-first-message");
}

#[test]
fn a_long_chat_stays_at_its_newest_line_and_lays_out_only_what_is_seen() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let last = a_long_talk(&mut raccoon, &mut panda);
    stands_inside_the_messages(&panda, &last);
    assert!(!panda.has_text("line 1"), "{}", panda.screen());
    assert!(!panda.has("Newest messages"));
    picture(&panda, "11e-chat-scrolled");
}

#[test]
fn a_long_word_wraps_inside_the_chat() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let word = "Whisperia".repeat(40);
    let link = format!("{LINK}/{}", "tree/main/".repeat(30));
    say(&mut raccoon, &word);
    say(&mut raccoon, &link);
    wait_for_text(&mut panda, &link);
    for said in [&word, &link] {
        stands_inside_the_messages(&panda, said);
        let (.., height) = place_of(&panda, said);
        assert!(height > 40.0, "the message did not wrap: {height} high");
    }
    picture(&panda, "11g-long-words");
}

#[test]
fn a_message_keeps_the_lines_it_was_written_in() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    say(&mut raccoon, "one");
    wait_for_text(&mut panda, "one");
    let (.., one_line) = place_of(&panda, "one");

    assert!(raccoon.tap("Message"));
    raccoon.type_text("first");
    raccoon.shift_enter();
    raccoon.type_text("second");
    wait_for_value(&mut raccoon, "Message", "first\nsecond");
    raccoon.enter();
    wait_for_text(&mut panda, "first\nsecond");
    let (.., two_lines) = place_of(&panda, "first\nsecond");
    assert_eq!(two_lines, one_line * 2.0);
    picture(&raccoon, "11i-two-lines");
}

#[test]
fn enter_sends_what_is_typed_and_empties_the_message_field() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    assert!(panda.tap("Message"));
    panda.type_text("IKEA");
    wait_for_value(&mut panda, "Message", "IKEA");
    panda.enter();
    wait_for_text(&mut raccoon, "IKEA");
    wait_until(&mut panda, "an empty message field", |ui| {
        ui.value_of("Message").unwrap_or_default().is_empty()
    });
}

#[test]
fn the_message_field_grows_with_its_lines_and_leaves_room_for_the_chat() {
    let (_server, mut panda, _raccoon) = two_in_a_room();
    let (.., one_line) = place_of(&panda, "Message");
    assert!(panda.tap("Message"));
    panda.type_text("one");
    panda.shift_enter();
    panda.type_text("two");
    panda.tick();
    let (.., two_lines) = place_of(&panda, "Message");
    assert!(
        two_lines > one_line,
        "the field stayed {one_line} high with two lines in it"
    );
    for _ in 0..12 {
        panda.shift_enter();
    }
    panda.tick();
    let (.., many_lines) = place_of(&panda, "Message");
    let (.., messages) = place_of(&panda, "Messages");
    assert!(
        many_lines < messages,
        "the field took {many_lines} and left {messages} to the chat"
    );
    picture(&panda, "11j-a-long-draft");
}

#[test]
fn a_link_in_a_message_opens_in_the_browser() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    say(&mut raccoon, LINK);
    wait_for_text(&mut panda, LINK);
    assert!(panda.tap_start(LINK));
    wait_until(&mut panda, "the link opened", |ui| ui.opened() == [LINK]);
}

#[test]
fn a_link_in_a_message_is_written_in_the_colour_of_links() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    say(&mut raccoon, LINK);
    wait_for_text(&mut panda, LINK);
    let drawn = panda
        .most_colourful_within(panda.text_bounds(LINK)[0])
        .unwrap();
    let link = panda.colour(Token::Link);
    assert!(
        looks_like(drawn, link),
        "the link is {drawn:?}, not {link:?}"
    );
}

#[test]
fn the_name_of_a_sender_takes_the_colour_of_links_under_the_mouse() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    say(&mut raccoon, "Hello");
    wait_for_text(&mut panda, "Hello");
    let name = panda
        .text_bounds("Raccoon")
        .into_iter()
        .find(|(x, ..)| *x > LEFT_SIDE)
        .expect("the name over the message");
    let (x, y, width, height) = name;
    assert!(is_grey(widen(panda.most_colourful_within(name).unwrap())));
    panda.hover_at(x + width / 2.0, y + height / 2.0);
    let drawn = panda.most_colourful_within(name).unwrap();
    let link = panda.colour(Token::Link);
    assert!(
        looks_like(drawn, link),
        "the name is {drawn:?}, not {link:?}"
    );
}

fn widen((r, g, b): (u8, u8, u8)) -> Colour {
    (r.into(), g.into(), b.into())
}

#[test]
fn the_words_around_a_link_open_nothing() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let said = format!("Look at {LINK}");
    say(&mut raccoon, &said);
    wait_for_text(&mut panda, &said);
    assert!(panda.tap_start(&said));
    panda.tick();
    assert_eq!(panda.opened(), [""; 0]);
}

#[test]
fn a_link_gets_a_preview_with_its_title_description_and_picture() {
    let (_server, mut panda, mut raccoon) = two_in_a_room_with_a_preview();
    say(&mut raccoon, &format!("Look at {LINK} now"));
    wait_for(&mut panda, &format!("Open {LINK}"));
    assert!(panda.has_text("GitHub"));
    assert!(panda.has_text("Voice chat with screen sharing, on a server of your own."));
    assert!(panda.hover(&format!("Open {LINK}")));
    picture(&panda, "11b-link-preview");
}

#[test]
fn a_preview_that_comes_after_its_message_keeps_the_newest_line_in_view() {
    let (_server, mut panda, mut raccoon) = two_in_a_room_with_a_preview();
    for n in 1..=MORE_LINES_THAN_FIT / 2 {
        say(&mut raccoon, &format!("line {n}"));
    }
    say(&mut raccoon, LINK);
    say(&mut raccoon, "the last word");
    wait_for(&mut panda, &format!("Open {LINK}"));
    wait_for_text(&mut panda, "the last word");
    stands_inside_the_messages(&panda, "the last word");
}

#[test]
fn a_preview_is_one_plain_card_from_its_left_edge() {
    let (_server, mut panda, mut raccoon) = two_in_a_room_with_a_preview();
    let said = format!("Look at {LINK} now");
    say(&mut raccoon, &said);
    wait_for(&mut panda, &format!("Open {LINK}"));
    panda.mouse_leaves();
    let (column, ..) = panda.text_bounds(&said)[0];
    let (_, title, _, height) = place_of(&panda, &format!("Open {LINK}"));
    let edge = panda.colour_at(column + 1.0, title + height / 2.0).unwrap();
    let card = panda.colour(Token::Card);
    assert!(
        looks_like(edge, card),
        "the left edge of the preview is {edge:?}, not the card {card:?}"
    );
}

#[test]
fn the_title_of_a_preview_is_written_like_the_words_around_it() {
    let (_server, mut panda, mut raccoon) = two_in_a_room_with_a_preview();
    say(&mut raccoon, LINK);
    wait_for(&mut panda, &format!("Open {LINK}"));
    assert!(is_grey(settled_colour(&mut panda, &format!("Open {LINK}"))));
}

#[test]
fn the_title_of_a_preview_opens_its_link() {
    let (_server, mut panda, mut raccoon) = two_in_a_room_with_a_preview();
    say(&mut raccoon, LINK);
    wait_for(&mut panda, &format!("Open {LINK}"));
    press(&mut panda, &format!("Open {LINK}"));
    wait_until(&mut panda, "the link opened", |ui| ui.opened() == [LINK]);
}

#[test]
fn a_preview_is_hidden_with_its_close_button() {
    let (_server, mut panda, mut raccoon) = two_in_a_room_with_a_preview();
    say(&mut raccoon, LINK);
    wait_for(&mut panda, &format!("Open {LINK}"));
    hover(&mut panda, &format!("Open {LINK}"));
    press(&mut panda, &format!("Hide the preview of {LINK}"));
    wait_until_gone(&mut panda, &format!("Open {LINK}"));
    assert!(panda.has_text(LINK));
}

#[test]
fn the_button_that_hides_a_preview_says_so_when_pointed_at() {
    let (_server, mut panda, mut raccoon) = two_in_a_room_with_a_preview();
    say(&mut raccoon, LINK);
    wait_for(&mut panda, &format!("Open {LINK}"));
    hover(&mut panda, &format!("Hide the preview of {LINK}"));
    wait_for_text(&mut panda, "Hide the preview");
}

#[test]
fn a_click_on_a_message_takes_the_typing_away_from_the_message_field() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    say(&mut raccoon, "Hello World!");
    wait_for_text(&mut panda, "Hello World!");
    assert!(panda.tap("Message"));
    panda.type_text("IKEA");
    wait_for_value(&mut panda, "Message", "IKEA");
    assert!(panda.tap_start("Hello World!"));
    panda.tick();
    panda.type_text("!");
    panda.tick();
    assert_eq!(panda.value_of("Message").as_deref(), Some("IKEA"));
}

#[test]
fn sending_with_the_button_keeps_typing_in_the_message_field() {
    let (_server, mut panda, _raccoon) = two_in_a_room();
    assert!(panda.tap("Message"));
    panda.type_text("one");
    wait_for_value(&mut panda, "Message", "one");
    assert!(panda.tap("Send"));
    wait_for_text(&mut panda, "one");
    panda.type_text("two");
    wait_for_value(&mut panda, "Message", "two");
}

#[test]
fn escape_takes_the_typing_away_from_the_message_field_and_keeps_the_draft() {
    let (_server, mut panda, _raccoon) = two_in_a_room();
    assert!(panda.tap("Message"));
    panda.type_text("IKEA");
    wait_for_value(&mut panda, "Message", "IKEA");
    panda.escape();
    panda.type_text("!");
    panda.tick();
    assert_eq!(panda.value_of("Message").as_deref(), Some("IKEA"));
}

#[test]
fn what_was_typed_and_not_sent_is_there_after_a_reconnect() {
    let mut server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    assert!(panda.tap("Message"));
    panda.type_text("half a tho");
    wait_for_value(&mut panda, "Message", "half a tho");

    server.stop();
    wait_for_within(&mut panda, "Reconnecting", LOSS_NOTICED);
    server.start_again();
    wait_until_gone_within(&mut panda, "Reconnecting", LOSS_NOTICED);
    wait_for(&mut panda, "Panda (you)");
    wait_for_value(&mut panda, "Message", "half a tho");
}

#[test]
fn what_was_typed_and_not_sent_is_there_when_the_window_is_opened_again() {
    let server = TestServer::start("DESKTOP-6TNC");
    let (link, desktop, _commands) = DesktopLink::channels(&Waker::default());
    let mut panda = opening(named("Panda")).desktop(link).open();
    enter_general(&mut panda, &server.address(), "Panda");
    assert!(panda.tap("Message"));
    panda.type_text("half a tho");
    wait_for_value(&mut panda, "Message", "half a tho");

    panda.hide();
    panda.tick();
    desktop.send(DesktopEvent::ShowWindow).unwrap();
    wait_until(&mut panda, "the window shown again", |ui| ui.is_shown());
    wait_for_value(&mut panda, "Message", "half a tho");
}

#[test]
fn the_copy_button_of_a_message_copies_all_of_it() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let said = format!("Look at {LINK} now");
    say(&mut raccoon, &said);
    wait_for_text(&mut panda, &said);
    let button = format!("Copy the message: {said}");
    assert!(panda.hover(&button));
    picture(&panda, "11c-message-copy");
    press(&mut panda, &button);
    wait_until(&mut panda, "the message copied", |ui| {
        ui.copied() == [said.as_str()]
    });
}

#[test]
fn text_selected_with_the_mouse_is_copied_with_control_c() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    say(&mut raccoon, "Hello World!");
    wait_for_text(&mut panda, "Hello World!");
    let (x, y, width, height) = place_of(&panda, "Hello World!");
    let middle = y + height / 2.0;
    panda.drag((x + 1.0, middle), (x + width - 1.0, middle));
    picture(&panda, "11k-selected");
    panda.control('c');
    wait_until(&mut panda, "the selection copied", |ui| {
        ui.copied() == ["Hello World!"]
    });
}

#[test]
fn a_selection_takes_in_the_messages_it_was_dragged_over() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    say(&mut raccoon, "Hello World!");
    say(&mut raccoon, "IKEA");
    wait_for_text(&mut panda, "IKEA");
    let (x, y, ..) = place_of(&panda, "Hello World!");
    let (_, last_y, width, height) = place_of(&panda, "IKEA");
    panda.drag((x + 1.0, y + 2.0), (x + width - 1.0, last_y + height - 2.0));
    panda.control('c');
    wait_until(&mut panda, "the selection copied", |ui| {
        ui.copied() == ["Hello World!\nIKEA"]
    });
}

#[test]
fn reading_older_lines_is_not_interrupted_by_new_ones() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    a_long_talk(&mut raccoon, &mut panda);
    read_from_the_beginning(&mut panda);
    let before = place_of(&panda, "line 3");

    say(&mut raccoon, "one more");
    say(&mut raccoon, "and another");
    wait_for(&mut panda, "[button] 2 new messages");
    assert_eq!(place_of(&panda, "line 3"), before);
    assert!(!panda.has_text("and another"));
    picture(&panda, "11d-new-messages-below");
}

#[test]
fn the_new_messages_button_leads_to_them_and_a_divider_marks_where_they_begin() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let last = a_long_talk(&mut raccoon, &mut panda);
    read_from_the_beginning(&mut panda);
    say(&mut raccoon, "one more");
    say(&mut raccoon, "and another");
    wait_for(&mut panda, "[button] 2 new messages");

    press(&mut panda, "2 new messages");
    wait_until_gone(&mut panda, "new messages");
    wait_for_text(&mut panda, "and another");
    stands_inside_the_messages(&panda, "and another");
    let (_, read, ..) = place_of(&panda, &last);
    let (_, divider, ..) = place_of(&panda, "New");
    let (_, unread, ..) = place_of(&panda, "one more");
    assert!(
        read < divider && divider < unread,
        "{last} at {read}, the divider at {divider}, the first new message at {unread}"
    );
    picture(&panda, "11f-new-messages-read");
}

#[test]
fn a_button_leads_back_to_the_newest_line_from_older_ones() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let last = a_long_talk(&mut raccoon, &mut panda);
    read_from_the_beginning(&mut panda);
    assert!(!panda.has_text(&last));

    press(&mut panda, "Newest messages");
    wait_for_text(&mut panda, &last);
    stands_inside_the_messages(&panda, &last);
    assert!(!panda.has("Newest messages"));
}

#[test]
fn scrolling_down_to_the_newest_line_reads_the_new_messages() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    a_long_talk(&mut raccoon, &mut panda);
    read_from_the_beginning(&mut panda);
    say(&mut raccoon, "one more");
    wait_for(&mut panda, "[button] 1 new message");

    wait_until(&mut panda, "the newest line", |ui| {
        ui.scroll("Messages", FAR);
        ui.has_text("one more")
    });
    wait_until_gone(&mut panda, "new message");
    assert!(!panda.has("Newest messages"));
}

#[test]
fn sending_a_message_while_reading_older_lines_returns_to_the_newest() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    a_long_talk(&mut raccoon, &mut panda);
    read_from_the_beginning(&mut panda);

    say(&mut panda, "IKEA");
    wait_for_text(&mut panda, "IKEA");
    stands_inside_the_messages(&panda, "IKEA");
    assert!(!panda.has("Newest messages"));
}

#[test]
fn the_line_being_read_stays_in_view_when_the_window_changes_width() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let filler = "word ".repeat(40);
    for n in 1..=MORE_LINES_THAN_FIT / 2 {
        say(&mut raccoon, &format!("line {n} {filler}"));
    }
    let last = format!("line {} {}", MORE_LINES_THAN_FIT / 2, filler.trim_end());
    wait_for_text(&mut panda, &last);
    panda.scroll("Messages", -900.0);
    panda.tick();
    let read = panda
        .texts_within("Messages")
        .into_iter()
        .find(|text| text.starts_with("line "))
        .expect("a line is shown");
    assert_ne!(read, last);

    panda.resize(760.0, 760.0);
    panda.tick();
    assert!(
        panda.texts_within("Messages").contains(&read),
        "\"{read}\" went out of view\n{}",
        panda.screen()
    );
    assert!(panda.has("Newest messages"));
}

#[test]
fn the_newest_line_stays_in_view_when_the_window_changes_width() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let filler = "word ".repeat(40);
    for n in 1..=MORE_LINES_THAN_FIT / 2 {
        say(&mut raccoon, &format!("line {n} {filler}"));
    }
    let last = format!("line {} {}", MORE_LINES_THAN_FIT / 2, filler.trim_end());
    wait_for_text(&mut panda, &last);

    panda.resize(760.0, 760.0);
    panda.tick();
    stands_inside_the_messages(&panda, &last);
    assert!(!panda.has("Newest messages"));
}

#[test]
fn the_chat_fits_a_pane_as_narrow_as_the_one_beside_the_stage() {
    let (_server, mut panda, mut raccoon) = two_in_a_room_with_a_preview();
    panda.resize(LEFT_SIDE + BESIDE_THE_STAGE, 520.0);
    let word = "Whisperia".repeat(12);
    say(&mut raccoon, &word);
    say(&mut raccoon, LINK);
    wait_for(&mut panda, &format!("Open {LINK}"));
    wait_for_text(&mut panda, LINK);

    picture(&panda, "11h-narrow-chat");
    let (left, _, width, _) = place_of(&panda, "Messages");
    assert_eq!(width, BESIDE_THE_STAGE);
    for label in [&word, "Message", "Send", &format!("Open {LINK}")] {
        let (x, _, across, _) = place_of(&panda, label);
        assert!(
            x >= left && x + across <= left + width,
            "\"{label}\" from {x} to {} does not fit the pane",
            x + across
        );
    }
    stands_inside_the_messages(&panda, LINK);
}

#[test]
fn messages_for_a_hidden_chat_are_counted_on_its_button() {
    let mut two = room_with_a_share();
    watch(&mut two.raccoon, "Panda");
    press(&mut two.raccoon, "Hide the chat");
    say(&mut two.panda, "Hello World!");
    say(&mut two.panda, "IKEA");
    wait_for_text(&mut two.raccoon, "2 unread messages");
    picture(&two.raccoon, "36b-unread-messages");
    press(&mut two.raccoon, "Show the chat");
    wait_for_text(&mut two.raccoon, "IKEA");
    assert!(!two.raccoon.has_text("2 unread messages"));
}

#[test]
fn the_last_characters_a_message_may_have_are_counted() {
    let (_server, mut panda, _raccoon) = two_in_a_room();
    type_into(&mut panda, "Message", &"a".repeat(MAX_CHAT_CHARS - 40));
    wait_for_text(&mut panda, "40 characters left");
    type_into(&mut panda, "Message", "a short one");
    wait_until_text_gone(&mut panda, "40 characters left");
}

#[test]
fn a_message_longer_than_may_be_sent_says_by_how_much_and_stays_in_its_field() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    let too_long = "a".repeat(MAX_CHAT_CHARS + 5);
    type_into(&mut panda, "Message", &too_long);
    wait_for_text(&mut panda, "5 characters too many");
    picture(&panda, "11l-too-long");
    press(&mut panda, "Send");
    assert!(panda.tap("Message"));
    panda.enter();
    say(&mut raccoon, "IKEA");
    wait_for_text(&mut panda, "IKEA");
    assert_eq!(panda.value_of("Message"), Some(too_long));
    assert!(
        panda.labels_starting_with("Panda, ").is_empty(),
        "{}",
        panda.screen()
    );
}

#[test]
fn the_picture_of_a_sender_who_left_the_room_fades() {
    let (_server, mut panda, mut raccoon) = two_in_a_room();
    panda.use_dark_colours(true);
    say(&mut raccoon, "Hello World!");
    wait_for_text(&mut panda, "Hello World!");
    let picture_of_raccoon = panda
        .labels_starting_with("Raccoon, ")
        .pop()
        .expect("Raccoon's messages stand under a picture");
    let here = panda
        .brightest_in(&picture_of_raccoon)
        .expect("the picture is shown");

    press(&mut raccoon, "Leave the room");
    wait_for_text(&mut panda, "Raccoon left");
    wait_for_brightness(&mut panda, &picture_of_raccoon, |gone| gone < here);
    picture(&panda, "11m-a-sender-who-left");
}
