use whisperia_e2e::{gui::*, net, TestServer};

const SMALLEST: (f32, f32) = (720.0, 520.0);

struct Crowd {
    _there: Vec<(whisperia::net::Session, net::Events)>,
    _runtime: tokio::runtime::Runtime,
}

fn crowd(server: &TestServer, rooms: usize, people: &[(String, String)]) -> Crowd {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let there = people
        .iter()
        .map(|(name, room)| {
            let (session, _, hears) = runtime.block_on(net::connect(server.addr(), name));
            net::enter(&session, room);
            (session, hears)
        })
        .collect();
    runtime.block_on(net::wait_for_occupancy(server, (rooms, people.len())));
    Crowd {
        _there: there,
        _runtime: runtime,
    }
}

fn locked_room(server: &TestServer, host: &str, room: &str, password: &str) -> Window {
    let mut ui = window(named(host));
    reach(&mut ui, &server.address());
    press(&mut ui, "New room");
    type_into(&mut ui, "Name of the new room", room);
    type_into(&mut ui, "Password of the new room", password);
    press(&mut ui, "Open");
    wait_for(&mut ui, &format!("{host} (you)"));
    ui
}

#[track_caller]
fn wait_until_inside_the_window(ui: &mut Window, label: &str, (width, height): (f32, f32)) {
    wait_until(
        ui,
        &format!("\"{label}\" beside the list in {width} x {height}"),
        |ui| {
            ui.bounds(label).is_some_and(|(x, y, across, down)| {
                x >= LEFT_SIDE && y >= 0.0 && x + across <= width && y + down <= height
            })
        },
    );
}

#[test]
fn the_smallest_window_holds_the_whole_new_room() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    panda.resize(SMALLEST.0, SMALLEST.1);
    reach(&mut panda, &server.address());
    for part in [
        "Name of the new room",
        "Password of the new room",
        "Size of the new room",
        "No limit",
        "Open",
    ] {
        wait_until_inside_the_window(&mut panda, part, SMALLEST);
    }
    picture(&panda, "03b-rooms-in-the-smallest-window");
}

#[test]
fn a_new_room_is_named_straight_away_and_opened_with_enter() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    panda.type_text("Backroom");
    panda.enter();
    wait_for(&mut panda, "Panda (you)");

    let mut mouse = window(named("Mouse"));
    reach(&mut mouse, &server.address());
    wait_for(&mut mouse, "[listboxoption] Room Backroom");
    assert!(!mouse.has("Room General"), "{}", mouse.screen());
}

#[test]
fn a_room_is_entered_with_a_double_press_on_its_line() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    let mut mouse = window(named("Mouse"));
    reach(&mut mouse, &server.address());
    press(&mut mouse, "New room");
    wait_until(&mut mouse, "the new room chosen", |ui| {
        ui.is_on("New room") == Some(true)
    });
    assert!(mouse.double_press("Room General"));
    wait_for(&mut mouse, "Mouse (you)");
}

#[test]
fn a_full_room_shows_who_is_in_it_and_lets_nobody_in() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    slide(&mut panda, "Size of the new room", 2.0);
    press(&mut panda, "Open");
    wait_for(&mut panda, "Panda (you)");
    let mut mouse = window(named("Mouse"));
    enter_general(&mut mouse, &server.address(), "Mouse");

    let mut fox = window(named("Fox"));
    reach(&mut fox, &server.address());
    wait_for(&mut fox, "Full, 2 of 2 people");
    let screen = fox.screen();
    assert!(screen.contains("Full: 2 of 2 people"), "{screen}");
    assert!(screen.contains("Panda is the host"), "{screen}");
    assert!(fox.has_text("Panda") && fox.has_text("Mouse"), "{screen}");
    wait_for_colour(&mut fox, "Full, 2 of 2 people", is_red);
    wait_for_colour(&mut fox, "Full: 2 of 2 people", is_red);
    picture(&fox, "48c-a-room-full-from-the-start");

    press(&mut fox, "Enter General");
    assert!(
        !fox.screen().contains("Entering...") && fox.has("Enter General"),
        "a full room is not tried:\n{}",
        fox.screen()
    );
    fox.enter();
    assert!(
        !fox.screen().contains("Entering...") && fox.has("Enter General"),
        "nor with the keyboard:\n{}",
        fox.screen()
    );
}

#[test]
fn a_password_typed_for_one_room_is_not_kept_for_another() {
    let server = TestServer::start("DESKTOP-AV83");
    let _panda = locked_room(&server, "Panda", "Backroom", "owl");
    let _fox = locked_room(&server, "Fox", "Cellar", "owl");
    let mut mouse = window(named("Mouse"));
    reach(&mut mouse, &server.address());
    press(&mut mouse, "Room Backroom");
    type_into(&mut mouse, "Password of Backroom", "owl");
    press(&mut mouse, "Room Cellar");
    wait_until(&mut mouse, "the other room in view", |ui| {
        ui.has("Password of Cellar")
    });
    press(&mut mouse, "Room Backroom");
    wait_until(&mut mouse, "the first room in view again", |ui| {
        ui.has("Password of Backroom")
    });

    press(&mut mouse, "Enter Backroom");
    assert!(
        !mouse.screen().contains("Entering...") && mouse.has("Enter Backroom"),
        "the password has to be typed again:\n{}",
        mouse.screen()
    );
}

#[test]
fn a_crowded_room_keeps_its_way_in_inside_the_smallest_window() {
    let server = TestServer::named("DESKTOP-AV83").max_peers(16).start();
    let guests: Vec<(String, String)> = (1..=12)
        .map(|guest| (format!("Guest {guest}"), "General".to_owned()))
        .collect();
    let _crowd = crowd(&server, 1, &guests);
    let mut mouse = window(named("Mouse"));
    mouse.resize(SMALLEST.0, SMALLEST.1);
    reach(&mut mouse, &server.address());
    wait_for_text(&mut mouse, "12 people");
    wait_until_inside_the_window(&mut mouse, "Enter General", SMALLEST);
    picture(&mouse, "43b-a-crowded-room-in-the-smallest-window");

    let (_, way_in, ..) = mouse.bounds("Enter General").unwrap();
    assert!(mouse.scroll("Guest 1", SMALLEST.1));
    wait_until(&mut mouse, "the last guest scrolled into view", |ui| {
        ui.text_bounds("Guest 12")
            .first()
            .is_some_and(|(_, y, _, down)| y + down <= way_in)
    });
}

#[test]
fn the_new_room_is_within_reach_below_a_long_list_of_rooms() {
    let server = TestServer::named("DESKTOP-AV83").max_peers(16).start();
    let hosts: Vec<(String, String)> = (1..=14)
        .map(|room| (format!("Host {room}"), format!("Room {room}")))
        .collect();
    let _crowd = crowd(&server, hosts.len(), &hosts);
    let mut mouse = window(named("Mouse"));
    mouse.resize(SMALLEST.0, SMALLEST.1);
    reach(&mut mouse, &server.address());
    assert_eq!(mouse.is_on("New room"), Some(false));
    picture(&mouse, "31b-many-rooms-in-the-smallest-window");

    press(&mut mouse, "New room");
    wait_until(&mut mouse, "the new room chosen", |ui| {
        ui.is_on("New room") == Some(true)
    });
    let (_, y, _, down) = mouse.bounds("New room").unwrap();
    let (_, foot, ..) = mouse.bounds("Disconnect").unwrap();
    assert!(
        y + down <= foot,
        "the line is shown above the foot of the list: {y} + {down} and {foot}"
    );
}

#[test]
fn the_rooms_page_puts_the_list_left_and_the_new_room_right() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    wait_for(&mut panda, "Nobody is in a room yet");
    assert_eq!(panda.is_on("New room"), Some(true));
    for on_the_left in [
        "New room",
        "Change your name and face",
        "Settings",
        "Disconnect",
    ] {
        let (x, _) = middle_of(&panda, on_the_left);
        assert!(x < LEFT_SIDE, "{on_the_left} at {x}");
    }
    for on_the_right in ["Name of the new room", "Open"] {
        let (x, _) = middle_of(&panda, on_the_right);
        assert!(x > LEFT_SIDE, "{on_the_right} at {x}");
    }
    let (name, _) = middle_of(&panda, "Name of the new room");
    let (password, _) = middle_of(&panda, "Password of the new room");
    assert!(
        (name - password).abs() < 1.0,
        "the name and the password line up: {name} and {password}"
    );
    picture(&panda, "03-rooms");
}

#[test]
fn a_room_from_outside_shows_who_is_in_it() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");

    let mut mouse = window(named("Mouse"));
    reach(&mut mouse, &server.address());
    wait_for(&mut mouse, "[button] Enter General");
    assert_eq!(mouse.is_on("Room General"), Some(true));
    assert_eq!(mouse.is_on("New room"), Some(false));
    assert!(mouse.has_text("1 person"), "{}", mouse.screen());
    assert!(mouse.has_text("Panda"), "{}", mouse.screen());
    assert!(!mouse.has("Name of the new room"));
    let (list, _) = middle_of(&mouse, "Room General");
    let (way_in, _) = middle_of(&mouse, "Enter General");
    assert!(
        list < LEFT_SIDE && way_in > LEFT_SIDE,
        "{list} and {way_in}"
    );
    picture(&mouse, "29-a-room-from-outside");
    press(&mut mouse, "Enter General");
    wait_for(&mut mouse, "Mouse (you)");
    wait_until(&mut panda, "Mouse in the room", |ui| ui.has("Mouse"));
}

#[test]
fn a_new_room_is_opened_by_name() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut mouse = window(named("Mouse"));
    enter_general(&mut mouse, &server.address(), "Mouse");
    let mut panda = window(named("Panda"));
    reach(&mut panda, &server.address());
    wait_for(&mut panda, "[button] Enter General");

    press(&mut panda, "New room");
    wait_until(&mut panda, "the new room chosen", |ui| {
        ui.is_on("New room") == Some(true)
    });
    type_into(&mut panda, "Name of the new room", "Backroom");
    picture(&panda, "30-a-new-room");
    press(&mut panda, "Open");
    wait_for(&mut panda, "Panda (you)");
    assert!(panda.has_text("Backroom"), "{}", panda.screen());
}

#[test]
fn two_rooms_each_show_their_own_people() {
    let server = TestServer::start("DESKTOP-AV83");
    let mut panda = window(named("Panda"));
    enter_general(&mut panda, &server.address(), "Panda");
    let mut mouse = window(named("Mouse"));
    reach(&mut mouse, &server.address());
    press(&mut mouse, "New room");
    type_into(&mut mouse, "Name of the new room", "Backroom");
    press(&mut mouse, "Open");
    wait_for(&mut mouse, "Mouse (you)");

    let mut fox = window(named("Fox"));
    reach(&mut fox, &server.address());
    wait_for(&mut fox, "[button] Enter Backroom");
    assert_eq!(fox.is_on("Room General"), Some(false));
    assert!(fox.has_text("Mouse") && !fox.has_text("Panda"));
    press(&mut fox, "Room General");
    wait_for(&mut fox, "[button] Enter General");
    assert!(fox.has_text("Panda") && !fox.has_text("Mouse"));
    assert!(!fox.has("Enter Backroom"));
    picture(&fox, "31-two-rooms");

    press(&mut panda, "Leave the room");
    wait_for(&mut panda, "[button] Enter Backroom");
    assert!(!panda.has("Enter General"), "an empty room is gone");
}
