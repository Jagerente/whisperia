mod assets;
mod audio;
#[cfg(feature = "testing")]
mod harness;
mod outside;
mod pages;
#[cfg(windows)]
mod pictures;
mod room;
mod sheets;
mod shell;
mod theme;
mod widgets;
mod words;

use std::{cell::RefCell, rc::Rc, sync::atomic::Ordering, time::Instant};

use futures::{channel::mpsc, StreamExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Context, Entity, QuitMode, Task,
    WeakEntity, WindowAppearance, WindowBounds, WindowOptions,
};
use whisperia_proto::PeerId;

#[cfg(feature = "testing")]
pub use self::harness::{Hands, Harness, Token};
use self::{outside::Outside, shell::Shell, words::Looking};
pub use crate::app::Options;
use crate::{
    app::{link::Quality, Effect, Stage},
    audio::DeviceList,
    config::Appearance,
    dsp::level::SILENCE_DB,
    launch::Launched,
};

pub(crate) type Core = crate::app::App;

const WINDOW_SIZE: (f32, f32) = (1180.0, 760.0);
const WINDOW_LEAST: (f32, f32) = (720.0, 520.0);
const METER_STEPS: f32 = 64.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SettingsPart {
    #[default]
    General,
    Profile,
    Audio,
    Notifications,
    Keybinds,
    About,
}

#[derive(Default)]
pub(crate) struct Ui {
    pub looking: Looking,
    pub settings: Option<SettingsPart>,
    pub full_screen: bool,
    pub name_asked: bool,
    pub numbers_open: bool,
    pub meters_shown: bool,
    pub devices: DeviceList,
    devices_news: u64,
}

#[derive(Debug, Default, PartialEq)]
struct Live {
    talking: Vec<PeerId>,
    me_talking: bool,
    quality: Option<Quality>,
    ping: Option<u32>,
    loss: Option<u32>,
    points: usize,
    meter: u32,
    gain: i32,
}

type OpenWindow = Rc<dyn Fn(Entity<Front>, &mut App) -> anyhow::Result<AnyWindowHandle>>;

pub(crate) struct Front {
    pub core: Core,
    pub ui: Ui,
    live: Live,
    outside: Rc<dyn Outside>,
    pace: Pace,
    system_dark: bool,
    dark: Option<bool>,
    window: Option<AnyWindowHandle>,
    open_window: OpenWindow,
    next_tick: Option<Task<()>>,
    _woken: Task<()>,
    quitting: bool,
    on_shown: Box<dyn Fn(bool)>,
}

pub(crate) trait Act {
    fn act(&self, cx: &mut App, what: impl FnOnce(&mut Front));
}

impl Act for Entity<Front> {
    fn act(&self, cx: &mut App, what: impl FnOnce(&mut Front)) {
        self.update(cx, |front, cx| {
            what(front);
            front.step(true, cx);
        });
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pace {
    Itself,
    #[cfg(feature = "testing")]
    Driven,
}

impl Front {
    fn new(
        options: Options,
        outside: Rc<dyn Outside>,
        open_window: OpenWindow,
        pace: Pace,
        cx: &mut App,
    ) -> anyhow::Result<Entity<Self>> {
        let waker = options.waker.clone();
        let core = Core::new(options)?;
        let system_dark = is_dark(cx.window_appearance());
        let front = cx.new(|cx| {
            let woken = match pace {
                Pace::Itself => {
                    let (wake, mut woken) = mpsc::unbounded::<()>();
                    waker.attach(move || {
                        let _ = wake.unbounded_send(());
                    });
                    cx.spawn(async move |front: WeakEntity<Front>, cx: &mut AsyncApp| {
                        while woken.next().await.is_some() {
                            if front.update(cx, |front, cx| front.tick(cx)).is_err() {
                                break;
                            }
                        }
                    })
                }
                #[cfg(feature = "testing")]
                Pace::Driven => Task::ready(()),
            };
            Self {
                core,
                ui: Ui::default(),
                live: Live::default(),
                outside,
                pace,
                system_dark,
                dark: None,
                window: None,
                open_window,
                next_tick: None,
                _woken: woken,
                quitting: false,
                on_shown: Box::new(|_| {}),
            }
        });
        front.update(cx, |front, cx| front.step(true, cx));
        Ok(front)
    }

    pub(crate) fn tick(&mut self, cx: &mut Context<Self>) {
        self.step(false, cx);
    }

    fn step(&mut self, acted: bool, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.core.tick(now);
        let mut changed = acted;
        for effect in self.core.take_effects() {
            match effect {
                Effect::ShowWindow => self.bring_up(cx),
                Effect::OpenSettings => {
                    self.open_settings(SettingsPart::General);
                    changed = true;
                }
                Effect::LookAtRoom(room) => {
                    self.ui.looking = Looking::Room(room);
                    changed = true;
                }
                Effect::Open(url) => self.outside.open(&url),
                Effect::Copy(text) => self.outside.copy(&text),
                Effect::Quit => {
                    self.core.say_goodbye();
                    self.quitting = true;
                    cx.quit();
                }
            }
        }
        changed |= self.core.take_changed();
        changed |= self.settle(cx);
        let live = self.live_now();
        if changed || live != self.live {
            cx.notify();
        }
        self.live = live;
        self.schedule_tick(now, cx);
    }

    fn settle(&mut self, cx: &mut Context<Self>) -> bool {
        let mut changed = false;
        let watching = self
            .core
            .room()
            .is_some_and(|room| room.watched().is_some());
        if self.ui.full_screen && !watching {
            self.ui.full_screen = false;
            changed = true;
        }
        if self.ui.numbers_open && self.core.room().is_none() {
            self.ui.numbers_open = false;
            changed = true;
        }
        match &self.core.stage {
            Stage::Online(online) if online.room.is_none() => {
                self.ui.looking.settle(&online.rooms);
            }
            _ => self.ui.looking = Looking::default(),
        }
        if self.ui.settings.is_some() && self.core.devices_news() != self.ui.devices_news {
            self.read_devices();
            changed = true;
        }
        let dark = match self.core.config.appearance {
            Appearance::System => self.system_dark,
            Appearance::Light => false,
            Appearance::Dark => true,
        };
        if self.dark != Some(dark) {
            self.dark = Some(dark);
            theme::apply(dark, cx);
            changed = true;
        }
        changed
    }

    fn live_now(&self) -> Live {
        let telemetry = self.core.engine.telemetry();
        let mut live = Live::default();
        if let Stage::Online(online) = &self.core.stage {
            if online.room.is_some() {
                live.talking = telemetry
                    .peers()
                    .iter()
                    .filter(|peer| peer.talking)
                    .map(|peer| peer.id)
                    .collect();
                live.me_talking = telemetry.mic_talking.load(Ordering::Relaxed);
                let link = &online.link;
                live.quality = Some(link.quality());
                live.ping = link.latest().map(|look| (look.rtt_ms * 10.0) as u32);
                live.loss = Some((link.loss().worst() * 1000.0) as u32);
                live.points = link.delays().len();
            }
        }
        if self.ui.meters_shown {
            let (db, gain) = self.meters();
            live.meter = (words::along_the_meter(db) * METER_STEPS) as u32;
            live.gain = gain.round() as i32;
        }
        live
    }

    pub(crate) fn meters(&self) -> (f32, f32) {
        let hearing = self.core.is_testing_microphone() || self.core.room().is_some();
        let telemetry = self.core.engine.telemetry();
        match hearing {
            true => (telemetry.mic_db.get(), telemetry.agc_gain_db.get()),
            false => (SILENCE_DB, 0.0),
        }
    }

    fn schedule_tick(&mut self, now: Instant, cx: &mut Context<Self>) {
        if self.pace != Pace::Itself {
            return;
        }
        self.next_tick = self.core.next_tick(now).map(|at| {
            let wait = at.saturating_duration_since(now);
            let timer = cx.background_executor().timer(wait);
            cx.spawn(async move |front: WeakEntity<Front>, cx: &mut AsyncApp| {
                timer.await;
                let _ = front.update(cx, |front, cx| front.tick(cx));
            })
        });
    }

    pub(crate) fn open_settings(&mut self, part: SettingsPart) {
        self.ui.settings = Some(part);
        self.read_devices();
    }

    pub(crate) fn turn_settings(&mut self, part: SettingsPart) {
        self.core.stop_mic_test();
        self.core.cancel_hotkey_capture();
        self.ui.settings = Some(part);
    }

    pub(crate) fn close_settings(&mut self) {
        self.ui.settings = None;
        self.core.stop_mic_test();
        self.core.cancel_hotkey_capture();
        self.core.save_config();
    }

    pub(crate) fn read_devices(&mut self) {
        self.ui.devices = self.core.devices();
        self.ui.devices_news = self.core.devices_news();
    }

    pub(crate) fn system_is_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.system_dark = dark;
        if self.settle(cx) {
            cx.notify();
        }
    }

    pub(crate) fn window_closed(&mut self) {
        self.window = None;
        self.core.window_closed();
        (self.on_shown)(false);
    }

    fn bring_up(&mut self, cx: &mut Context<Self>) {
        let front = cx.entity();
        cx.defer(move |cx| {
            let shown = front.read(cx).window;
            let raised = shown.is_some_and(|window| {
                window
                    .update(cx, |_, window, _| window.activate_window())
                    .is_ok()
            });
            if !raised {
                show(&front, cx);
            }
        });
    }
}

fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

fn show(front: &Entity<Front>, cx: &mut App) {
    let open = front.read(cx).open_window.clone();
    let window = open(front.clone(), cx);
    front.update(cx, |front, _| match window {
        Ok(window) => {
            front.window = Some(window);
            (front.on_shown)(true);
        }
        Err(e) => tracing::error!("the window does not open: {e:#}"),
    });
}

fn window_options(cx: &App) -> WindowOptions {
    let size = gpui_kit::size(gpui_kit::px(WINDOW_SIZE.0), gpui_kit::px(WINDOW_SIZE.1));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        window_min_size: Some(gpui_kit::size(
            gpui_kit::px(WINDOW_LEAST.0),
            gpui_kit::px(WINDOW_LEAST.1),
        )),
        app_id: Some("whisperia".into()),
        ..gpui_kit::component::TitleBar::window_options()
    }
}

fn open_on_the_desk(front: Entity<Front>, cx: &mut App) -> anyhow::Result<AnyWindowHandle> {
    let (window, _) = gpui_kit::open_window(window_options(cx), cx, |window, cx| {
        cx.new(|cx| Shell::new(front, window, cx))
    })?;
    Ok(window)
}

#[cfg(windows)]
type Watched = Option<pictures::Pictures>;
#[cfg(not(windows))]
type Watched = ();

#[cfg(windows)]
fn watched_in_the_window(mut options: Options) -> (Options, Watched) {
    match pictures::in_window(options.screen.clone()) {
        Ok((screen, pictures)) => {
            options.screen = screen;
            (options, Some(pictures))
        }
        Err(e) => {
            tracing::warn!("shares cannot be watched on this PC: {e:#}");
            (options, None)
        }
    }
}

#[cfg(not(windows))]
fn watched_in_the_window(options: Options) -> (Options, Watched) {
    (options, ())
}

fn start(
    options: Options,
    on_picture: Box<dyn Fn()>,
    cx: &mut App,
) -> anyhow::Result<Entity<Front>> {
    gpui_kit::init(cx);
    let (options, watched) = watched_in_the_window(options);
    let front = Front::new(
        options,
        Rc::new(outside::Desk),
        Rc::new(open_on_the_desk),
        Pace::Itself,
        cx,
    )?;
    #[cfg(windows)]
    if let Some(pictures) = watched {
        pictures.show_in(&front, on_picture, cx);
    }
    #[cfg(not(windows))]
    let _ = (watched, on_picture);
    Ok(front)
}

fn application() -> gpui_kit::Application {
    gpui_kit::application()
        .with_assets(assets::Assets)
        .with_quit_mode(QuitMode::Explicit)
}

#[cfg(feature = "testing")]
#[doc(hidden)]
pub fn run_driven(
    options: Options,
    mut script: impl FnMut(&mut Hands) -> bool + 'static,
) -> anyhow::Result<()> {
    let failed = Rc::new(RefCell::new(None));
    let told = failed.clone();
    application().run(move |cx| {
        let pictures = Rc::new(std::cell::Cell::new(0u64));
        let shown = pictures.clone();
        let front = match start(options, Box::new(move || shown.set(shown.get() + 1)), cx) {
            Ok(front) => front,
            Err(e) => {
                *told.borrow_mut() = Some(e);
                cx.quit();
                return;
            }
        };
        show(&front, cx);
        let mut hands = Hands::on_the_desk(cx.to_async(), front, pictures);
        cx.spawn(async move |cx: &mut AsyncApp| loop {
            cx.background_executor().timer(crate::app::LIVE).await;
            if !script(&mut hands) {
                cx.update(|cx| cx.quit());
                break;
            }
        })
        .detach();
    });
    match failed.take() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

pub fn run(options: Options, launched: &Launched) -> anyhow::Result<()> {
    let in_the_tray = launched.hidden && options.desktop.is_some();
    let launched = launched.clone();
    let failed = Rc::new(RefCell::new(None));
    let told = failed.clone();
    application().run(move |cx| {
        let front = match start(options, Box::new(|| {}), cx) {
            Ok(front) => front,
            Err(e) => {
                *told.borrow_mut() = Some(e);
                cx.quit();
                return;
            }
        };
        #[cfg(windows)]
        {
            watch_the_session(&front, cx);
            front.update(cx, |front, _| {
                front.on_shown = Box::new(move |shown| {
                    let command = launched.command_line(!shown);
                    if let Err(e) = crate::desktop::session::restart_after_updates(&command) {
                        tracing::warn!("{e}");
                    }
                });
            });
        }
        #[cfg(not(windows))]
        let _ = launched;
        if in_the_tray {
            front.update(cx, |front, _| (front.on_shown)(false));
        } else {
            show(&front, cx);
        }
    });
    match failed.take() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

#[cfg(windows)]
fn watch_the_session(front: &Entity<Front>, cx: &mut App) {
    let front = front.downgrade();
    let app = cx.to_async();
    let watch = crate::desktop::session::SessionEnd::watch(move || {
        let _ = front.update(&mut app.clone(), |front, _| front.core.say_goodbye());
        std::process::exit(0)
    });
    match watch {
        Ok(watch) => cx.set_global(SessionWatch { _held: watch }),
        Err(e) => tracing::warn!("{e}"),
    }
}

#[cfg(windows)]
struct SessionWatch {
    _held: crate::desktop::session::SessionEnd,
}

#[cfg(windows)]
impl gpui_kit::Global for SessionWatch {}
