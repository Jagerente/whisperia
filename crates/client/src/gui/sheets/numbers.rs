use gpui_kit::{
    div, prelude::*, px, relative, App, Context, Div, Entity, FocusHandle, FontWeight, Hsla,
    Pixels, Window,
};

use crate::{
    app::{
        link::{self, Link, Quality, Way},
        Stage,
    },
    gui::{
        room::tools::{quality_colour, signal},
        theme::{self, Themed},
        widgets::{caption, heading, note, sheet, text},
        words::{delay_in_words, loss_in_words},
        Act, Front,
    },
};

const STAT: Pixels = px(64.0);
const STAT_SIGNAL: Pixels = px(17.0);
const GRAPH: Pixels = px(86.0);
const GRAPH_GUTTER: Pixels = px(54.0);
const GRAPH_CEILING: Pixels = px(13.0);
const GRAPH_FLOOR: Pixels = px(15.0);
const GRAPH_MARK: Pixels = px(14.0);
const BAR_GAP: Pixels = px(2.0);
const BAR_ROUND: Pixels = px(1.5);
const LOWEST_BAR: f32 = 0.04;

pub(crate) struct NumbersSheet {
    front: Entity<Front>,
    focus: FocusHandle,
}

impl NumbersSheet {
    pub(crate) fn new(front: Entity<Front>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self { front, focus }
    }
}

fn tint(quality: Quality, cx: &App) -> Hsla {
    match quality {
        Quality::Good => cx.c().text,
        quality => quality_colour(quality, cx),
    }
}

fn stat(value: String, says: &'static str, tint: Hsla, graded: Option<Quality>, cx: &App) -> Div {
    let c = cx.c();
    div()
        .flex_1()
        .min_w_0()
        .h(STAT)
        .flex()
        .flex_col()
        .justify_center()
        .gap(theme::SPACE_XXS)
        .px(theme::SPACE_L)
        .rounded(theme::RADIUS)
        .bg(c.raised)
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::SPACE_S)
                .children(graded.map(|quality| signal(quality, STAT_SIGNAL, cx)))
                .child(
                    text(value, cx)
                        .text_size(theme::FIGURE)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tint)
                        .line_height(relative(1.2)),
                ),
        )
        .child(
            text(says, cx)
                .text_size(theme::TINY)
                .text_color(c.text_dim)
                .truncate(),
        )
}

fn graph(link: &Link, cx: &App) -> Div {
    let c = cx.c();
    let top = link.top_ms();
    let tall = GRAPH - GRAPH_CEILING - GRAPH_FLOOR;
    let marks = [
        delay_in_words(top),
        delay_in_words(top / 2.0),
        "0".to_owned(),
    ];
    let waiting = link::KEEP.saturating_sub(link.delays().len());
    let bars = std::iter::repeat_n(None, waiting).chain(link.delays().zip(link.losses()).map(
        |(ms, lost)| {
            let quality = Quality::of_delay(ms).max(Quality::of_loss(lost.worst()));
            Some(((ms / top).clamp(LOWEST_BAR, 1.0), quality))
        },
    ));
    div()
        .relative()
        .h(GRAPH)
        .rounded(theme::RADIUS)
        .bg(c.raised)
        .children(marks.into_iter().enumerate().map(|(at, mark)| {
            div()
                .absolute()
                .left_0()
                .right(theme::SPACE_M)
                .top(GRAPH_CEILING + tall * (at as f32 / 2.0) - GRAPH_MARK / 2.0)
                .h(GRAPH_MARK)
                .flex()
                .items_center()
                .child(
                    note(mark, cx)
                        .w(GRAPH_GUTTER)
                        .flex_none()
                        .pl(theme::SPACE_S)
                        .pr(theme::SPACE_S)
                        .text_right()
                        .line_height(GRAPH_MARK),
                )
                .child(div().flex_1().h(px(1.0)).bg(c.line))
        }))
        .child(
            div()
                .absolute()
                .left(GRAPH_GUTTER)
                .right(theme::SPACE_M)
                .top(GRAPH_CEILING)
                .h(tall)
                .flex()
                .items_end()
                .gap(BAR_GAP)
                .children(bars.map(|bar| {
                    div().flex_1().min_w_0().map(|drawn| match bar {
                        Some((part, quality)) => drawn
                            .h(relative(part))
                            .rounded(BAR_ROUND)
                            .bg(quality_colour(quality, cx)),
                        None => drawn,
                    })
                })),
        )
}

impl Render for NumbersSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let closing = self.front.clone();
        let confirming = self.front.clone();
        let sheet = sheet("Connection", &self.focus)
            .width(theme::SHEET_MEDIUM)
            .on_close(move |_, cx| closing.act(cx, |front| front.ui.numbers_open = false))
            .on_confirm(move |_, cx| confirming.act(cx, |front| front.ui.numbers_open = false));
        let Stage::Online(online) = &self.front.read(cx).core.stage else {
            return sheet;
        };
        let link = &online.link;
        let quality = link.quality();
        let latest = link.latest();
        let delay = latest.map_or(quality, |look| Quality::of_delay(look.rtt_ms));
        let loss = link.loss();
        let lost = match loss.way() {
            None => "Lost in the last 30 seconds",
            Some(Way::Out) => "Lost on the way out",
            Some(Way::In) => "Lost on the way in",
        };
        let server = format!(
            "{}, {}, certificate {}",
            online.welcome.server_name,
            online.welcome.addr,
            online.welcome.fingerprint.short()
        );
        sheet
            .child(
                div()
                    .flex()
                    .gap(theme::SPACE_S)
                    .child(stat(
                        latest.map_or_else(String::new, |look| delay_in_words(look.rtt_ms)),
                        "Round trip",
                        tint(delay, cx),
                        None,
                        cx,
                    ))
                    .child(stat(
                        loss_in_words(loss.worst()),
                        lost,
                        tint(Quality::of_loss(loss.worst()), cx),
                        None,
                        cx,
                    ))
                    .child(stat(
                        quality.word().to_owned(),
                        "Overall",
                        quality_colour(quality, cx),
                        Some(quality),
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::SPACE_S)
                    .child(heading("Round trip, last 30 seconds", cx))
                    .child(graph(link, cx)),
            )
            .child(caption(server, cx))
    }
}
