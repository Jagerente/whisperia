use std::borrow::Cow;

use gpui_kit::{AssetSource, SharedString};

macro_rules! icons {
    ($($name:ident = $file:literal),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub(crate) enum Icon {
            $($name),*
        }

        impl Icon {
            pub(crate) fn path(self) -> &'static str {
                match self {
                    $(Icon::$name => concat!("whisperia/", $file, ".svg")),*
                }
            }
        }

        const DRAWN: &[(&str, &[u8])] = &[
            $((
                concat!("whisperia/", $file, ".svg"),
                include_bytes!(concat!("../../assets/icons/", $file, ".svg")).as_slice(),
            )),*
        ];
    };
}

icons! {
    Logo = "logo",
    Mic = "mic",
    MicOff = "mic-off",
    Sound = "sound",
    SoundOff = "sound-off",
    Screen = "screen",
    ScreenOff = "screen-off",
    Settings = "settings",
    Leave = "leave",
    Chat = "chat",
    FullScreen = "full-screen",
    Window = "window",
    Close = "close",
    Volume = "volume",
    VolumeOff = "volume-off",
    Next = "next",
    Down = "down",
    Check = "check",
    Send = "send",
    Eye = "eye",
    AppWindow = "app-window",
    Bell = "bell",
    Keyboard = "keyboard",
    Info = "info",
    Code = "code",
    Copy = "copy",
    Play = "play",
    Revert = "revert",
    Sliders = "sliders",
    Edit = "edit",
    Person = "person",
    Plus = "plus",
    Door = "door",
    Crown = "crown",
    Lock = "lock",
    Unlock = "unlock",
    More = "more",
    PersonPlus = "person-plus",
    WindowMinimize = "window-minimize",
    WindowMaximize = "window-maximize",
    WindowRestore = "window-restore",
    WindowClose = "window-close",
}

pub(crate) struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        match DRAWN.iter().find(|(drawn, _)| *drawn == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(*bytes))),
            None => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        let mut listed = gpui_kit::assets::Assets.list(path)?;
        listed.extend(
            DRAWN
                .iter()
                .filter(|(drawn, _)| drawn.starts_with(path))
                .map(|(drawn, _)| SharedString::new_static(drawn)),
        );
        Ok(listed)
    }
}
