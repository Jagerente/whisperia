use std::{
    cell::{Cell, RefCell},
    path::Path,
    rc::Rc,
    sync::{Arc, OnceLock},
    time::Duration,
};

use gpui_kit::{
    base::test_support::{self as observation, ElementSnapshot, TextSnapshot},
    point, px, size,
    test::{TestEventExt, TestQueryExt, TestWindowExt},
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Entity, HeadlessAppContext, Hsla,
    InputEvent, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, PlatformHeadlessRenderer,
    PlatformTextSystem, Rgba, Role, ScrollDelta, ScrollEvent, Window, WindowBounds, WindowOptions,
};

use super::{
    assets,
    outside::Handed,
    shell::Shell,
    show,
    theme::{self, Themed},
    Front, Options, Pace, WINDOW_SIZE,
};

const INSIDE_THE_FIRST_LETTER: f32 = 6.0;
const FRAME_AROUND: f32 = 12.0;
const ONE_STEP: Duration = Duration::from_millis(250);
const LOOKS_FOR_IT: usize = 12;

enum Driver {
    Unseen(RefCell<HeadlessAppContext>),
    Desk(RefCell<AsyncApp>),
}

pub struct Hands {
    driver: Driver,
    front: Entity<Front>,
    pictures: Rc<Cell<u64>>,
}

type Place = (f32, f32, f32, f32);

fn place(bounds: Bounds<Pixels>) -> Place {
    (
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    )
}

fn middle((x, y, width, height): Place) -> (f32, f32) {
    (x + width / 2.0, y + height / 2.0)
}

fn holds(outer: Place, inner: Place) -> bool {
    let (x, y) = middle(inner);
    x >= outer.0 && x <= outer.0 + outer.2 && y >= outer.1 && y <= outer.1 + outer.3
}

fn is_text(element: &ElementSnapshot) -> bool {
    matches!(
        element.role(),
        None | Some(Role::Label | Role::Status | Role::Paragraph | Role::Image)
    )
}

fn role_name(role: Role) -> String {
    match role {
        Role::TextInput | Role::MultilineTextInput | Role::PasswordInput | Role::SearchInput => {
            "textinput".to_owned()
        }
        Role::ComboBox | Role::EditableComboBox => "combobox".to_owned(),
        other => format!("{other:?}").to_lowercase(),
    }
}

fn is_on(element: &ElementSnapshot) -> Option<bool> {
    element.checked().or(element.selected())
}

fn the_one(label: &str, mut found: Vec<ElementSnapshot>) -> Option<ElementSnapshot> {
    if found.len() > 1 {
        let places: Vec<String> = found
            .iter()
            .map(|element| format!("{:?} at {:?}", element.role(), place(element.bounds())))
            .collect();
        panic!(
            "\"{label}\" is the label of {} elements, a test cannot tell which one is meant: {}",
            found.len(),
            places.join(", ")
        );
    }
    found.pop()
}

impl Hands {
    pub(super) fn on_the_desk(cx: AsyncApp, front: Entity<Front>, pictures: Rc<Cell<u64>>) -> Self {
        Self {
            driver: Driver::Desk(RefCell::new(cx)),
            front,
            pictures,
        }
    }

    fn app<R>(&self, with: impl FnOnce(&mut App) -> R) -> R {
        match &self.driver {
            Driver::Unseen(cx) => cx.borrow_mut().update(with),
            Driver::Desk(cx) => cx.borrow_mut().update(with),
        }
    }

    fn window(&self) -> Option<AnyWindowHandle> {
        self.app(|cx| self.front.read(cx).window)
    }

    fn in_window<R>(&self, with: impl FnOnce(&mut Window, &mut App) -> R) -> Option<R> {
        let window = self.window()?;
        self.app(|cx| window.update(cx, |_, window, cx| with(window, cx)).ok())
    }

    fn settle(&self) {
        let Driver::Unseen(cx) = &self.driver else {
            return;
        };
        {
            let cx = cx.borrow();
            cx.advance_clock(ONE_STEP);
            cx.run_until_parked();
        }
        self.in_window(|window, cx| window.render_frame(cx));
        cx.borrow().run_until_parked();
    }

    fn elements(&self) -> Vec<ElementSnapshot> {
        self.in_window(|window, _| window.elements())
            .unwrap_or_default()
    }

    fn said(&self) -> Vec<TextSnapshot> {
        self.in_window(|window, _| observation::texts(window))
            .unwrap_or_default()
    }

    fn all_labelled(&self, label: &str) -> Vec<ElementSnapshot> {
        self.elements()
            .into_iter()
            .filter(|element| element.label() == Some(label))
            .collect()
    }

    fn labelled(&self, label: &str) -> Option<ElementSnapshot> {
        let found = self
            .all_labelled(label)
            .into_iter()
            .filter(|element| !is_text(element))
            .collect();
        the_one(label, found)
    }

    fn text_places(&self, text: &str) -> Vec<Place> {
        let painted = self
            .said()
            .into_iter()
            .filter(|said| said.text() == text)
            .map(|said| place(said.bounds()));
        let named = self
            .all_labelled(text)
            .into_iter()
            .filter(is_text)
            .map(|element| place(element.bounds()));
        painted.chain(named).collect()
    }

    fn find(&self, label: &str) -> Option<Place> {
        match self.labelled(label) {
            Some(element) => Some(place(element.bounds())),
            None => {
                let mut texts = self.text_places(label);
                assert!(
                    texts.len() <= 1,
                    "\"{label}\" is written {} times, a test cannot tell which one is meant",
                    texts.len()
                );
                texts.pop()
            }
        }
    }

    fn all_texts(&self) -> Vec<(Place, String)> {
        let painted = self
            .said()
            .into_iter()
            .map(|said| (place(said.bounds()), said.text().to_owned()));
        let named = self
            .elements()
            .into_iter()
            .filter(is_text)
            .filter_map(|element| Some((place(element.bounds()), element.label()?.to_owned())));
        painted
            .chain(named)
            .filter(|(_, text)| !text.is_empty())
            .collect()
    }

    pub fn has(&self, label: &str) -> bool {
        self.all_labelled(label)
            .iter()
            .any(|element| !is_text(element))
    }

    pub fn texts(&self) -> Vec<String> {
        self.all_texts().into_iter().map(|(_, text)| text).collect()
    }

    pub fn count_text(&self, text: &str) -> usize {
        self.text_places(text).len()
    }

    pub fn has_text(&self, text: &str) -> bool {
        self.count_text(text) > 0
    }

    pub fn value_of(&self, label: &str) -> Option<String> {
        self.labelled(label)
            .and_then(|element| element.value().map(str::to_owned))
    }

    pub fn values_of(&self, label: &str) -> Vec<String> {
        self.all_labelled(label)
            .iter()
            .filter(|element| !is_text(element))
            .filter_map(|element| element.value().map(str::to_owned))
            .collect()
    }

    pub fn placeholder_of(&self, label: &str) -> Option<String> {
        self.labelled(label)
            .and_then(|element| element.placeholder().map(str::to_owned))
    }

    pub fn is_on(&self, label: &str) -> Option<bool> {
        is_on(&self.labelled(label)?)
    }

    pub fn is_unfolded(&self, label: &str) -> Option<bool> {
        self.labelled(label)?.expanded()
    }

    pub fn focused(&self) -> Option<String> {
        let area = |element: &ElementSnapshot| {
            let (_, _, width, height) = place(element.bounds());
            width * height
        };
        self.elements()
            .into_iter()
            .filter(|element| !is_text(element) && element.label().is_some())
            .filter(|element| element.focused() == Some(true))
            .min_by(|a, b| area(a).total_cmp(&area(b)))
            .and_then(|element| element.label().map(str::to_owned))
    }

    pub fn texts_within(&self, label: &str) -> Vec<String> {
        let Some(outer) = self.find(label) else {
            return Vec::new();
        };
        self.all_texts()
            .into_iter()
            .filter(|(inner, _)| holds(outer, *inner))
            .map(|(_, text)| text)
            .collect()
    }

    pub fn labels_starting_with(&self, start: &str) -> Vec<String> {
        self.elements()
            .iter()
            .filter(|element| !is_text(element))
            .filter_map(|element| element.label())
            .filter(|label| label.starts_with(start))
            .map(str::to_owned)
            .collect()
    }

    pub fn text_bounds(&self, text: &str) -> Vec<Place> {
        self.text_places(text)
    }

    pub fn labels_reaching_above(&self, y: f32) -> Vec<String> {
        self.elements()
            .iter()
            .filter(|element| !is_text(element) && element.visible())
            .filter(|element| place(element.bounds()).1 < y)
            .filter_map(|element| element.label())
            .filter(|label| !label.is_empty())
            .map(str::to_owned)
            .collect()
    }

    pub fn labels_in(&self, part: &str) -> Vec<String> {
        let Some(outer) = self.find(part) else {
            return Vec::new();
        };
        self.elements()
            .iter()
            .filter(|element| !is_text(element) && holds(outer, place(element.bounds())))
            .filter_map(|element| element.label())
            .filter(|label| !label.is_empty() && *label != part)
            .map(str::to_owned)
            .collect()
    }

    pub fn screen(&self) -> String {
        let mut lines: Vec<(Place, String)> = self.all_texts();
        for element in self.elements() {
            let (Some(role), Some(label)) = (element.role(), element.label()) else {
                continue;
            };
            if is_text(&element) || label.is_empty() {
                continue;
            }
            let mut line = format!("[{}] {label}", role_name(role));
            if let Some(value) = element.value().filter(|value| !value.is_empty()) {
                line.push_str(&format!(" = {value}"));
            }
            match is_on(&element) {
                Some(true) => line.push_str(" (on)"),
                Some(false) => line.push_str(" (off)"),
                None => {}
            }
            lines.push((place(element.bounds()), line));
        }
        lines.sort_by(|(a, _), (b, _)| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
        let mut said = String::new();
        for (_, line) in lines {
            said.push_str(&line);
            said.push('\n');
        }
        said
    }

    fn pointer(&self, x: f32, y: f32) {
        self.in_window(|window, cx| window.pointer_move(point(px(x), px(y)), None, cx));
    }

    fn click_at(&self, x: f32, y: f32) {
        self.in_window(|window, cx| {
            let at = point(px(x), px(y));
            window.pointer_move(at, None, cx);
            window.pointer_down(at, MouseButton::Left, cx);
            window.pointer_up(at, MouseButton::Left, cx);
        });
        self.settle();
    }

    fn wheel(&self, x: f32, y: f32, down: f32) {
        self.in_window(|window, cx| {
            let position = point(px(x), px(y));
            window.pointer_move(position, None, cx);
            window.dispatch_event(
                ScrollEvent {
                    position,
                    delta: ScrollDelta::Pixels(point(px(0.0), px(-down))),
                    modifiers: window.modifiers(),
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);
        });
        self.settle();
    }

    pub fn viewport(&self) -> (f32, f32) {
        self.in_window(|window, _| {
            let size = window.viewport_size();
            (f32::from(size.width), f32::from(size.height))
        })
        .unwrap_or(WINDOW_SIZE)
    }

    fn in_view(&self, label: &str) -> Option<(f32, f32)> {
        let (width, height) = self.viewport();
        for _ in 0..LOOKS_FOR_IT {
            let element = self.labelled(label)?;
            let (x, y) = middle(place(element.bounds()));
            if element.visible() && (0.0..height).contains(&y) && (0.0..width).contains(&x) {
                return Some((x, y));
            }
            let near = (
                x.clamp(1.0, width - 1.0),
                y.clamp(height * 0.25, height * 0.75),
            );
            self.wheel(near.0, near.1, y - near.1);
        }
        self.labelled(label)
            .map(|element| middle(place(element.bounds())))
    }

    pub fn press(&mut self, label: &str) -> bool {
        let Some((x, y)) = self.in_view(label) else {
            return false;
        };
        self.click_at(x, y);
        true
    }

    pub fn double_press(&mut self, label: &str) -> bool {
        let Some((x, y)) = self.in_view(label) else {
            return false;
        };
        self.in_window(|window, cx| {
            let position = point(px(x), px(y));
            window.pointer_move(position, None, cx);
            for click_count in 1..=2 {
                let modifiers = window.modifiers();
                window.dispatch_event(
                    MouseDownEvent {
                        button: MouseButton::Left,
                        position,
                        modifiers,
                        click_count,
                        first_mouse: false,
                    }
                    .to_platform_input(),
                    cx,
                );
                window.dispatch_event(
                    MouseUpEvent {
                        button: MouseButton::Left,
                        position,
                        modifiers,
                        click_count,
                    }
                    .to_platform_input(),
                    cx,
                );
                window.render_frame(cx);
            }
        });
        self.settle();
        true
    }

    pub fn type_into(&mut self, label: &str, text: &str) -> bool {
        if !self.press(label) {
            return false;
        }
        self.in_window(|window, cx| {
            window.press("ctrl-a", cx);
            match text.is_empty() {
                true => window.press("backspace", cx),
                false => window.input(text, cx),
            }
        });
        self.settle();
        true
    }

    pub fn slide(&mut self, label: &str, value: f32) -> bool {
        let Some(element) = self.labelled(label) else {
            return false;
        };
        let (x, _, width, _) = place(element.bounds());
        let (_, middle_y) = middle(place(element.bounds()));
        let read = |hands: &Self| -> Option<f32> { hands.value_of(label)?.parse().ok() };
        let (left, right) = (x + 1.0, x + width - 1.0);
        self.click_at(left, middle_y);
        let Some(least) = read(self) else {
            return false;
        };
        self.click_at(right, middle_y);
        let Some(most) = read(self) else {
            return false;
        };
        if most <= least {
            return false;
        }
        let along = ((value - least) / (most - least)).clamp(0.0, 1.0);
        self.click_at(left + along * (right - left), middle_y);
        for _ in 0..LOOKS_FOR_IT {
            let Some(now) = read(self) else {
                return false;
            };
            if (now - value).abs() < f32::EPSILON {
                break;
            }
            let key = if now < value { "right" } else { "left" };
            self.in_window(|window, cx| window.press(key, cx));
            self.settle();
            if read(self) == Some(now) {
                break;
            }
        }
        true
    }

    pub fn middle_of(&self, label: &str) -> Option<(f32, f32)> {
        self.find(label).map(middle)
    }

    pub fn bounds(&self, label: &str) -> Option<Place> {
        self.find(label)
    }

    pub fn hover(&mut self, label: &str) -> bool {
        let Some((x, y)) = self.middle_of(label) else {
            return false;
        };
        self.pointer(x, y);
        self.settle();
        true
    }

    pub fn hover_at(&mut self, x: f32, y: f32) {
        self.pointer(x, y);
        self.settle();
    }

    pub fn tap(&mut self, label: &str) -> bool {
        let Some((x, y)) = self.middle_of(label) else {
            return false;
        };
        self.click_at(x, y);
        true
    }

    pub fn tap_start(&mut self, label: &str) -> bool {
        let Some((x, y, ..)) = self.bounds(label) else {
            return false;
        };
        self.click_at(x + INSIDE_THE_FIRST_LETTER, y + INSIDE_THE_FIRST_LETTER);
        true
    }

    pub fn tap_at(&mut self, x: f32, y: f32) {
        self.click_at(x, y);
    }

    pub fn drag(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.in_window(|window, cx| {
            window.drag(point(px(from.0), px(from.1)), point(px(to.0), px(to.1)), cx);
        });
        self.settle();
    }

    pub fn scroll(&mut self, label: &str, down: f32) -> bool {
        let Some((x, y)) = self.middle_of(label) else {
            return false;
        };
        self.wheel(x, y, down);
        true
    }

    pub fn mouse_leaves(&mut self) {
        self.pointer(-10.0, -10.0);
        self.settle();
    }

    fn key(&mut self, key: &str) {
        self.in_window(|window, cx| window.press(key, cx));
        self.settle();
    }

    pub fn escape(&mut self) {
        self.key("escape");
    }

    pub fn tab(&mut self) {
        self.key("tab");
    }

    pub fn back_tab(&mut self) {
        self.key("shift-tab");
    }

    pub fn enter(&mut self) {
        self.key("enter");
    }

    pub fn shift_enter(&mut self) {
        self.key("shift-enter");
    }

    pub fn type_text(&mut self, text: &str) {
        self.in_window(|window, cx| window.input(text, cx));
        self.settle();
    }

    pub fn space(&mut self) {
        self.key("space");
    }

    pub fn down(&mut self) {
        self.key("down");
    }

    pub fn f11(&mut self) {
        self.key("f11");
    }

    pub fn control(&mut self, letter: char) {
        self.key(&format!("ctrl-{letter}"));
    }

    pub fn pictures_shown(&self) -> u64 {
        self.pictures.get()
    }

    fn with_front<R>(&self, with: impl FnOnce(&Front, &App) -> R) -> R {
        self.app(|cx| with(self.front.read(cx), cx))
    }

    fn update_front(&self, with: impl FnOnce(&mut Front, &mut gpui_kit::Context<Front>)) {
        self.app(|cx| self.front.update(cx, with));
    }

    pub fn use_dark_colours(&mut self, dark: bool) {
        self.update_front(|front, cx| front.system_is_dark(dark, cx));
        self.settle();
    }

    pub fn in_dark_colours(&self) -> bool {
        self.with_front(|front, _| front.dark == Some(true))
    }

    pub fn notice(&self) -> Option<String> {
        self.with_front(|front, _| front.core.notice.as_ref().map(|notice| notice.text.clone()))
    }

    pub fn colour(&self, token: Token) -> (u8, u8, u8) {
        let c = self.with_front(|_, cx| *cx.c());
        rgb_of(match token {
            Token::Window => c.window,
            Token::Surface => c.surface,
            Token::Card => c.card,
            Token::Raised => c.raised,
            Token::RaisedHover => c.raised_hover,
            Token::Text => c.text,
            Token::TextDim => c.text_dim,
            Token::TextFaint => c.text_faint,
            Token::Good => c.good,
            Token::Bad => c.bad,
            Token::Warn => c.warn,
            Token::Gold => c.gold,
            Token::OnAccent => c.on_accent,
            Token::GoodFill => c.good_fill,
            Token::BadFill => c.bad_fill,
            Token::Toast => c.toast,
            Token::Menu => c.menu,
            Token::MenuHover => c.menu_hover,
            Token::Accent => c.accent,
            Token::Link => c.link,
            Token::Segment => c.segment,
        })
    }

    pub fn avatar_colours(&self) -> Vec<(u8, u8, u8)> {
        (0..theme::AVATARS.len())
            .map(|tint| rgb_of(theme::avatar(tint)))
            .collect()
    }
}

fn most_colourful(pixels: &[[u8; 4]]) -> Option<(u8, u8, u8)> {
    let spread = |[r, g, b, _]: &&[u8; 4]| r.max(g).max(b) - r.min(g).min(b);
    pixels
        .iter()
        .max_by_key(spread)
        .map(|[r, g, b, _]| (*r, *g, *b))
}

fn rgb_of(colour: Hsla) -> (u8, u8, u8) {
    let colour = Rgba::from(colour);
    let byte = |part: f32| (part * 255.0).round() as u8;
    (byte(colour.r), byte(colour.g), byte(colour.b))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    Window,
    Surface,
    Card,
    Raised,
    RaisedHover,
    Text,
    TextDim,
    TextFaint,
    Good,
    Bad,
    Warn,
    Gold,
    OnAccent,
    GoodFill,
    BadFill,
    Toast,
    Menu,
    MenuHover,
    Accent,
    Link,
    Segment,
}

pub struct Harness {
    hands: Hands,
    handed: Rc<Handed>,
}

impl std::ops::Deref for Harness {
    type Target = Hands;

    fn deref(&self) -> &Hands {
        &self.hands
    }
}

impl std::ops::DerefMut for Harness {
    fn deref_mut(&mut self) -> &mut Hands {
        &mut self.hands
    }
}

fn text_system() -> Arc<dyn PlatformTextSystem> {
    static SHARED: OnceLock<Arc<gpui_wgpu::CosmicTextSystem>> = OnceLock::new();
    SHARED
        .get_or_init(|| Arc::new(gpui_wgpu::CosmicTextSystem::new("Segoe UI")))
        .clone()
}

fn renderer() -> anyhow::Result<Option<Box<dyn PlatformHeadlessRenderer>>> {
    let renderer = gpui_wgpu::WgpuHeadlessRenderer::new()?;
    Ok(Some(Box::new(renderer)))
}

fn open_unseen(front: Entity<Front>, cx: &mut App) -> anyhow::Result<AnyWindowHandle> {
    let bounds = Bounds {
        origin: point(px(0.0), px(0.0)),
        size: size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)),
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        focus: true,
        show: false,
        ..Default::default()
    };
    let window = cx.open_window(options, |window, cx| {
        window.activate_window();
        let shell = cx.new(|cx| Shell::new(front, window, cx));
        cx.new(|cx| gpui_kit::component::Root::new(shell, window, cx))
    })?;
    Ok(window.into())
}

impl Harness {
    pub fn new(options: Options) -> anyhow::Result<Self> {
        let mut cx =
            HeadlessAppContext::with_platform(text_system(), Arc::new(assets::Assets), renderer);
        let handed = Rc::new(Handed::default());
        let outside = handed.clone();
        let front = cx.update(|cx| {
            gpui_kit::init(cx);
            Front::new(options, outside, Rc::new(open_unseen), Pace::Driven, cx)
        })?;
        cx.update(|cx| show(&front, cx));
        let hands = Hands {
            driver: Driver::Unseen(RefCell::new(cx)),
            front,
            pictures: Rc::default(),
        };
        hands.settle();
        Ok(Self { hands, handed })
    }

    pub fn opened(&self) -> Vec<String> {
        self.handed.opened.borrow().clone()
    }

    pub fn copied(&self) -> Vec<String> {
        self.handed.copied.borrow().clone()
    }

    pub fn tick(&mut self) {
        self.hands.update_front(|front, cx| front.tick(cx));
        self.hands.settle();
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.hands.in_window(|window, cx| {
            window.resize(size(px(width), px(height)));
            window.bounds_changed(cx);
        });
        self.hands.settle();
    }

    pub fn hide(&mut self) {
        self.hands.in_window(|window, _| window.remove_window());
        self.hands.update_front(|front, _| front.window = None);
        self.hands.settle();
    }

    pub fn close(&mut self) {
        self.hands.in_window(|window, _| window.remove_window());
        self.hands.update_front(|front, cx| {
            front.window_closed();
            front.tick(cx);
        });
        self.hands.settle();
    }

    pub fn is_shown(&self) -> bool {
        self.hands.window().is_some()
    }

    pub fn wants_to_quit(&self) -> bool {
        self.hands.with_front(|front, _| front.quitting)
    }

    pub fn next_tick_in(&self) -> Option<Duration> {
        let now = std::time::Instant::now();
        self.hands.with_front(|front, _| {
            front
                .core
                .next_tick(now)
                .map(|at| at.saturating_duration_since(now))
        })
    }

    fn pixels(&self, of: Place) -> anyhow::Result<Vec<[u8; 4]>> {
        let (scale, picture) = self
            .hands
            .in_window(|window, _| (window.scale_factor(), window.render_to_image()))
            .ok_or_else(|| anyhow::anyhow!("the window is not open"))?;
        let picture = picture?;
        let across = |from: f32, length: f32, limit: u32| {
            let first = ((from * scale).max(0.0) as u32).min(limit);
            let last = (((from + length) * scale).max(0.0) as u32).min(limit);
            first..last
        };
        let mut found = Vec::new();
        for y in across(of.1, of.3, picture.height()) {
            for x in across(of.0, of.2, picture.width()) {
                found.push(picture.get_pixel(x, y).0);
            }
        }
        Ok(found)
    }

    fn pixels_of(&self, label: &str) -> anyhow::Result<Vec<[u8; 4]>> {
        let (x, y, width, height) = self
            .hands
            .find(label)
            .ok_or_else(|| anyhow::anyhow!("nothing is called \"{label}\""))?;
        let typed_into = self
            .hands
            .labelled(label)
            .and_then(|element| element.role())
            .is_some_and(|role| role_name(role) == "textinput");
        let around = if typed_into { FRAME_AROUND } else { 0.0 };
        self.pixels((
            x - around,
            y - around,
            width + 2.0 * around,
            height + 2.0 * around,
        ))
    }

    pub fn colour_at(&self, x: f32, y: f32) -> anyhow::Result<(u8, u8, u8)> {
        let [r, g, b, _] = *self
            .pixels((x, y, 1.0, 1.0))?
            .first()
            .ok_or_else(|| anyhow::anyhow!("{x}, {y} is outside the window"))?;
        Ok((r, g, b))
    }

    pub fn brightest_in(&self, label: &str) -> anyhow::Result<u8> {
        let brightest = self
            .pixels_of(label)?
            .iter()
            .map(|[r, g, b, _]| *r.min(g).min(b))
            .max();
        Ok(brightest.unwrap_or(0))
    }

    pub fn darkest_in(&self, label: &str) -> anyhow::Result<u8> {
        let darkest = self
            .pixels_of(label)?
            .iter()
            .map(|[r, g, b, _]| *r.max(g).max(b))
            .min();
        Ok(darkest.unwrap_or(u8::MAX))
    }

    pub fn most_colourful_in(&self, label: &str) -> anyhow::Result<(u8, u8, u8)> {
        most_colourful(&self.pixels_of(label)?)
            .ok_or_else(|| anyhow::anyhow!("\"{label}\" is nowhere in the window"))
    }

    pub fn most_colourful_within(&self, place: Place) -> anyhow::Result<(u8, u8, u8)> {
        most_colourful(&self.pixels(place)?)
            .ok_or_else(|| anyhow::anyhow!("{place:?} is outside the window"))
    }

    pub fn picture(&self, to: &Path) -> anyhow::Result<()> {
        self.hands.settle();
        let picture = self
            .hands
            .in_window(|window, _| window.render_to_image())
            .ok_or_else(|| anyhow::anyhow!("the window is not open"))??;
        picture.save(to)?;
        Ok(())
    }
}
