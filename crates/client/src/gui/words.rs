use gpui_kit::SharedString;
use whisperia_proto::{
    control::{Avatar, RoomLimit, RoomName, RoomSummary},
    PROTOCOL_VERSION,
};

use crate::{
    app::Status,
    desktop::keys::{self, Combination},
    dsp::denoise::DenoiseMode,
    engine::{AudioTrouble, Side},
};

pub(crate) const SYSTEM_DEFAULT: &str = "System default";
const METER_FLOOR_DB: f32 = -60.0;
const TINTS: u32 = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Face {
    pub name: SharedString,
    pub initial: SharedString,
    pub animal: &'static str,
    pub tint: usize,
}

pub(crate) fn face(name: &str, avatar: Avatar) -> Face {
    Face {
        name: SharedString::new(name),
        initial: initial(name).into(),
        animal: glyph(avatar),
        tint: tint(name),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum Looking {
    #[default]
    Undecided,
    Room(RoomName),
    NewRoom,
}

impl Looking {
    pub(crate) fn settle(&mut self, rooms: &[RoomSummary]) -> Option<usize> {
        if let Looking::Room(name) = self {
            if let Some(at) = rooms.iter().position(|room| room.name == *name) {
                return Some(at);
            }
        }
        if *self != Looking::NewRoom {
            *self = rooms
                .first()
                .map_or(Looking::NewRoom, |room| Looking::Room(room.name.clone()));
        }
        (*self != Looking::NewRoom).then_some(0)
    }
}

pub(crate) fn people_in_words(count: usize, limit: Option<RoomLimit>) -> String {
    match (count, limit) {
        (count, Some(limit)) => format!("{count} of {limit} people"),
        (1, None) => "1 person".to_owned(),
        (count, None) => format!("{count} people"),
    }
}

pub(crate) fn tally(room: &RoomSummary) -> String {
    let count = room.people.len();
    match room.limit {
        Some(limit) => format!("{count}/{limit}"),
        None => count.to_string(),
    }
}

pub(crate) fn counted(count: usize, one: &str, many: &str) -> String {
    match count {
        1 => format!("1 {one}"),
        count => format!("{count} {many}"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Seats {
    pub any: bool,
    pub most: u8,
}

impl Seats {
    pub(crate) fn limit(self) -> Option<RoomLimit> {
        (!self.any).then(|| RoomLimit::new(self.most.clamp(RoomLimit::FEWEST, RoomLimit::MOST)))
    }

    pub(crate) fn of(limit: Option<RoomLimit>) -> Self {
        match limit {
            Some(limit) => Self {
                any: false,
                most: limit.get(),
            },
            None => Self {
                any: true,
                most: RoomLimit::MOST,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TroubleWith {
    Microphone,
    Speakers,
    Program,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Trouble {
    pub device: TroubleWith,
    pub title: String,
    pub caption: String,
    pub button: &'static str,
    pub button_label: &'static str,
}

pub(crate) fn trouble_in_words(trouble: &AudioTrouble) -> Trouble {
    let (device, noun, them) = match trouble.side() {
        Some(Side::Microphone) => (TroubleWith::Microphone, "Microphone", "It"),
        Some(Side::Speakers) => (TroubleWith::Speakers, "Speakers", "They"),
        None => (TroubleWith::Program, "Sound", "It"),
    };
    let (title, caption) = match trouble {
        AudioTrouble::Missing(Side::Microphone) => (
            "No microphone".to_owned(),
            "Plug one in and it is picked up by itself.".to_owned(),
        ),
        AudioTrouble::Missing(Side::Speakers) => (
            "No speakers".to_owned(),
            "Plug in speakers or headphones and they are picked up by themselves.".to_owned(),
        ),
        AudioTrouble::Unplugged(_, name) => (
            format!("{noun} not found"),
            format!("\"{name}\" is not plugged in."),
        ),
        AudioTrouble::Broken(_) => (
            format!("{noun} not working"),
            format!("{them} would not open. Trying again..."),
        ),
        AudioTrouble::Failed => ("Sound not working".to_owned(), "Trying again...".to_owned()),
    };
    let (button, button_label) = match (trouble, trouble.side()) {
        (AudioTrouble::Missing(_), _) => ("", ""),
        (_, Some(Side::Microphone)) => ("Choose another", "Choose another microphone"),
        (_, Some(Side::Speakers)) => ("Choose another", "Choose other speakers"),
        (_, None) => ("Audio settings", "Audio settings"),
    };
    Trouble {
        device,
        title,
        caption,
        button,
        button_label,
    }
}

pub(crate) fn status_in_words(status: Status) -> &'static str {
    match status {
        Status::Checking => "Checking",
        Status::Up(_) => "Online",
        Status::OtherVersion(_) => "Other version",
        Status::Silent => "Offline",
    }
}

pub(crate) fn version_in_words(server: &str, theirs: Option<u16>) -> String {
    let ours = PROTOCOL_VERSION;
    match theirs {
        Some(theirs) if theirs > ours => {
            format!("\"{server}\" has Whisperia {theirs}, this PC has {ours}. Update this PC.")
        }
        Some(theirs) => {
            format!("\"{server}\" has Whisperia {theirs}, this PC has {ours}. Update the server.")
        }
        None => format!("\"{server}\" has another Whisperia version. Update the older one."),
    }
}

pub(crate) fn keys_in_words(keys: Option<Combination>) -> String {
    keys.and_then(keys::name).unwrap_or_default()
}

pub(crate) fn device_at(devices: &[String], line: usize) -> Option<String> {
    line.checked_sub(1).and_then(|at| devices.get(at).cloned())
}

pub(crate) fn device_line(devices: &[String], wanted: &Option<String>) -> usize {
    wanted
        .as_ref()
        .and_then(|wanted| devices.iter().position(|device| device == wanted))
        .map_or(0, |at| at + 1)
}

pub(crate) fn credit_for(mode: DenoiseMode) -> Option<(&'static str, &'static str)> {
    match mode {
        DenoiseMode::Off => None,
        DenoiseMode::Light => Some(("RNNoise", "https://jmvalin.ca/demo/rnnoise/")),
        DenoiseMode::Strong => Some(("DeepFilterNet", "https://github.com/Rikorose/DeepFilterNet")),
    }
}

pub(crate) fn delay_in_words(ms: f32) -> String {
    if ms < 10.0 {
        format!("{ms:.1} ms")
    } else {
        format!("{ms:.0} ms")
    }
}

pub(crate) fn loss_in_words(part: f32) -> String {
    let percent = part * 100.0;
    if percent <= 0.0 {
        "0 %".to_owned()
    } else if percent < 0.1 {
        "< 0.1 %".to_owned()
    } else {
        format!("{percent:.1} %")
    }
}

pub(crate) fn loudness(db: f32) -> String {
    if crate::dsp::is_silent(db) {
        "off".to_owned()
    } else {
        format!("{:+.0} dB", db.round() + 0.0)
    }
}

pub(crate) fn percentage(percent: f32) -> String {
    format!("{percent:.0} %")
}

pub(crate) fn along_the_meter(db: f32) -> f32 {
    ((db - METER_FLOOR_DB) / -METER_FLOOR_DB).clamp(0.0, 1.0)
}

pub(crate) fn sentence(text: &str) -> String {
    let mut chars = text.trim().chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut said: String = first.to_uppercase().chain(chars).collect();
    if !said.ends_with(['.', '!', '?']) {
        said.push('.');
    }
    said
}

pub(crate) fn initial(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .or_else(|| name.chars().find(|c| !c.is_whitespace()))
        .into_iter()
        .flat_map(char::to_uppercase)
        .collect()
}

pub(crate) fn glyph(avatar: Avatar) -> &'static str {
    match avatar {
        Avatar::None => "",
        Avatar::Fox => "\u{1f98a}",
        Avatar::Cat => "\u{1f431}",
        Avatar::Dog => "\u{1f436}",
        Avatar::Bear => "\u{1f43b}",
        Avatar::Panda => "\u{1f43c}",
        Avatar::Koala => "\u{1f428}",
        Avatar::Tiger => "\u{1f42f}",
        Avatar::Lion => "\u{1f981}",
        Avatar::Monkey => "\u{1f435}",
        Avatar::Hamster => "\u{1f439}",
        Avatar::Rabbit => "\u{1f430}",
        Avatar::Mouse => "\u{1f42d}",
        Avatar::Cow => "\u{1f42e}",
        Avatar::Pig => "\u{1f437}",
        Avatar::Frog => "\u{1f438}",
        Avatar::Chick => "\u{1f425}",
        Avatar::Penguin => "\u{1f427}",
        Avatar::Owl => "\u{1f989}",
        Avatar::Duck => "\u{1f986}",
        Avatar::Wolf => "\u{1f43a}",
        Avatar::Raccoon => "\u{1f99d}",
        Avatar::Hedgehog => "\u{1f994}",
        Avatar::Unicorn => "\u{1f984}",
        Avatar::Octopus => "\u{1f419}",
        Avatar::Whale => "\u{1f433}",
        Avatar::Shark => "\u{1f988}",
        Avatar::Turtle => "\u{1f422}",
        Avatar::Butterfly => "\u{1f98b}",
        Avatar::Bee => "\u{1f41d}",
    }
}

pub(crate) fn animal_label(avatar: Avatar) -> String {
    match avatar {
        Avatar::None => "No animal".to_owned(),
        animal => {
            let key = animal.key();
            key[..1].to_uppercase() + &key[1..]
        }
    }
}

pub(crate) fn tint(name: &str) -> usize {
    let hash = name.bytes().fold(2166136261u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(16777619)
    });
    ((hash >> 8) % TINTS) as usize
}

#[cfg(test)]
mod tests {
    use whisperia_proto::control::{Name, RoomPerson};

    use super::*;

    #[test]
    fn another_version_says_which_side_to_update() {
        let ours = PROTOCOL_VERSION;
        assert_eq!(
            version_in_words("DESKTOP-R8ZE", Some(ours + 1)),
            format!(
                "\"DESKTOP-R8ZE\" has Whisperia {}, this PC has {ours}. Update this PC.",
                ours + 1
            )
        );
        assert_eq!(
            version_in_words("DESKTOP-R8ZE", Some(ours - 1)),
            format!(
                "\"DESKTOP-R8ZE\" has Whisperia {}, this PC has {ours}. Update the server.",
                ours - 1
            )
        );
        assert_eq!(
            version_in_words("DESKTOP-R8ZE", None),
            "\"DESKTOP-R8ZE\" has another Whisperia version. Update the older one."
        );
    }

    #[test]
    fn a_missing_device_offers_no_other_to_choose() {
        let missing = trouble_in_words(&AudioTrouble::Missing(Side::Microphone));
        assert_eq!(missing.title, "No microphone");
        assert_eq!(missing.button, "");
        let broken = trouble_in_words(&AudioTrouble::Broken(Side::Microphone));
        assert_eq!(broken.button_label, "Choose another microphone");
    }

    #[test]
    fn a_reason_is_shown_as_a_sentence() {
        assert_eq!(sentence("server shutting down"), "Server shutting down.");
        assert_eq!(sentence("Timed out."), "Timed out.");
        assert_eq!(sentence("  "), "");
    }

    #[test]
    fn names_become_initials_and_colours() {
        assert_eq!(initial("Panda Raccoon Fox"), "P");
        assert_eq!(initial("panda"), "P");
        assert_eq!(initial("Panda (2)"), "P");
        assert_eq!(initial("(2) panda"), "2");
        assert_eq!(initial(":)"), ":");
        assert_eq!(initial("  "), "");
        assert_eq!(initial("\u{44f}\u{433}\u{435}\u{440}"), "\u{42f}");
        assert_eq!(tint("Panda"), tint("Panda"));
        assert!((0..TINTS as usize).contains(&tint("Panda")));
        assert_ne!(tint("Panda"), tint("Raccoon"));
    }

    #[test]
    fn every_animal_has_a_cell_to_be_picked_in() {
        assert_eq!(Avatar::ALL.len(), 30);
        assert_eq!(glyph(Avatar::None), "");
        assert_eq!(animal_label(Avatar::None), "No animal");
        assert_eq!(animal_label(Avatar::Fox), "Fox");
        assert_eq!(animal_label(Avatar::Hedgehog), "Hedgehog");
        for animal in Avatar::ALL.into_iter().skip(1) {
            assert_ne!(glyph(animal), "", "{}", animal.key());
        }
        let mut glyphs: Vec<&str> = Avatar::ALL.into_iter().map(glyph).collect();
        glyphs.sort_unstable();
        glyphs.dedup();
        assert_eq!(glyphs.len(), Avatar::ALL.len());
    }

    fn room(name: &str, people: &[&str]) -> RoomSummary {
        RoomSummary {
            name: RoomName::new(name).unwrap(),
            people: people
                .iter()
                .map(|name| RoomPerson {
                    name: Name::new(name).unwrap(),
                    avatar: Avatar::None,
                    host: false,
                })
                .collect(),
            locked: false,
            limit: None,
        }
    }

    #[test]
    fn the_room_looked_into_stays_the_one_it_is() {
        let general = || room("General", &["Panda"]);
        let backroom = || room("Backroom", &["Panda"]);
        let mut looking = Looking::default();
        assert_eq!(looking.settle(&[]), None);

        assert_eq!(looking.settle(&[general()]), None);

        let mut looking = Looking::default();
        assert_eq!(looking.settle(&[general()]), Some(0));
        assert_eq!(looking.settle(&[backroom(), general()]), Some(1));
        assert_eq!(looking.settle(&[backroom()]), Some(0));
        assert_eq!(looking.settle(&[]), None);
        assert_eq!(looking, Looking::NewRoom);
    }

    #[test]
    fn a_room_in_the_list_says_how_full_it_is() {
        assert_eq!(people_in_words(1, None), "1 person");
        assert_eq!(people_in_words(4, None), "4 people");
        assert_eq!(people_in_words(1, Some(RoomLimit::new(2))), "1 of 2 people");
        let mut general = room("General", &["Panda", "Fox"]);
        assert_eq!(tally(&general), "2");
        general.limit = Some(RoomLimit::new(2));
        assert_eq!(tally(&general), "2/2");
        assert!(general.is_full());
    }

    #[test]
    fn things_are_counted_in_words() {
        assert_eq!(counted(1, "room", "rooms"), "1 room");
        assert_eq!(counted(3, "room", "rooms"), "3 rooms");
        assert_eq!(counted(0, "person", "people"), "0 people");
    }

    #[test]
    fn seats_for_any_number_are_no_limit_and_a_number_is_kept_in_range() {
        let most = |people| Some(RoomLimit::new(people));
        let seats = |any, most| Seats { any, most };
        assert_eq!(seats(true, 5).limit(), None);
        assert_eq!(seats(false, 25).limit(), most(25));
        assert_eq!(seats(false, 2).limit(), most(2));
        assert_eq!(seats(false, 0).limit(), most(2));
        assert_eq!(seats(false, 255).limit(), most(25));
        assert!(Seats::of(None).any);
        assert_eq!(Seats::of(most(5)), seats(false, 5));
        assert_eq!(Seats::of(None).limit(), None);
        assert_eq!(Seats::of(most(7)).limit(), most(7));
    }

    #[test]
    fn the_connection_is_put_into_words() {
        assert_eq!(delay_in_words(0.42), "0.4 ms");
        assert_eq!(delay_in_words(9.96), "10.0 ms");
        assert_eq!(delay_in_words(23.4), "23 ms");
        assert_eq!(loss_in_words(0.0), "0 %");
        assert_eq!(loss_in_words(0.0004), "< 0.1 %");
        assert_eq!(loss_in_words(0.0237), "2.4 %");
        assert_eq!(loss_in_words(1.0), "100.0 %");
    }

    #[test]
    fn volumes_and_levels_are_put_into_words_and_bars() {
        assert_eq!(loudness(3.0), "+3 dB");
        assert_eq!(loudness(-0.2), "+0 dB");
        assert_eq!(loudness(-30.0), "off");
        assert_eq!(percentage(42.4), "42 %");
        assert_eq!(along_the_meter(-60.0), 0.0);
        assert_eq!(along_the_meter(0.0), 1.0);
        assert_eq!(along_the_meter(-30.0), 0.5);
    }

    #[test]
    fn line_zero_of_a_device_list_is_the_system_default() {
        let devices = ["Headset".to_owned(), "Webcam".to_owned()];
        assert_eq!(device_at(&devices, 0), None);
        assert_eq!(device_at(&devices, 2), Some("Webcam".to_owned()));
        assert_eq!(device_at(&devices, 9), None);
        assert_eq!(device_line(&devices, &None), 0);
        assert_eq!(device_line(&devices, &Some("Webcam".to_owned())), 2);
        assert_eq!(device_line(&devices, &Some("Gone".to_owned())), 0);
    }
}
