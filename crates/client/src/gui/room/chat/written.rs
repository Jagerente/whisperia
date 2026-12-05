use std::{cell::Cell, ops::Range, panic::Location, rc::Rc};

use gpui_kit::{
    base::{TextSelection, TextSelectionHandle, TextSelectionRegistration, TextSelectionRun},
    fill, point, App, Bounds, CursorStyle, DispatchPhase, Element, ElementId, GlobalElementId,
    HighlightStyle, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Role, SharedString,
    StyledText, TextLayout, Window,
};

use crate::app::{Message, Piece, Url};

pub(super) type Links = Vec<(Range<usize>, Url)>;
type Opened = Rc<dyn Fn(&Url, &mut Window, &mut App)>;

pub(super) fn links_in(message: &Message) -> Links {
    let mut links = Links::new();
    let mut at = 0;
    for piece in message.pieces() {
        match piece {
            Piece::Plain(text) => at += text.len(),
            Piece::Link { shown, url } => {
                links.push((at..at + shown.len(), url.clone()));
                at += shown.len();
            }
        }
    }
    links
}

fn link_at(links: &Links, index: usize) -> Option<usize> {
    links.iter().position(|(range, _)| range.contains(&index))
}

fn selected_boxes(
    start: Point<Pixels>,
    end: Point<Pixels>,
    bounds: Bounds<Pixels>,
    line_height: Pixels,
) -> Vec<Bounds<Pixels>> {
    if start.y == end.y {
        return vec![Bounds::from_corners(
            start,
            point(end.x, end.y + line_height),
        )];
    }
    let mut boxes = vec![Bounds::from_corners(
        start,
        point(bounds.right(), start.y + line_height),
    )];
    if end.y > start.y + line_height {
        boxes.push(Bounds::from_corners(
            point(bounds.left(), start.y + line_height),
            point(bounds.right(), end.y),
        ));
    }
    boxes.push(Bounds::from_corners(
        point(bounds.left(), end.y),
        point(end.x, end.y + line_height),
    ));
    boxes
}

#[derive(Default, Clone)]
struct Pointed {
    pressed: Rc<Cell<Option<usize>>>,
    over: Rc<Cell<Option<usize>>>,
}

pub(super) struct Written {
    id: ElementId,
    text: SharedString,
    styled: StyledText,
    links: Links,
    order: u64,
    selection: Hsla,
    opened: Opened,
}

impl Written {
    pub(super) fn new(
        id: impl Into<ElementId>,
        message: &Message,
        order: u64,
        link: Hsla,
        selection: Hsla,
        opened: impl Fn(&Url, &mut Window, &mut App) + 'static,
    ) -> Self {
        let text = SharedString::new(message.text());
        let links = links_in(message);
        let coloured = links.iter().map(|(range, _)| {
            (
                range.clone(),
                HighlightStyle {
                    color: Some(link),
                    ..Default::default()
                },
            )
        });
        Self {
            id: id.into(),
            styled: StyledText::new(text.clone()).with_highlights(coloured),
            text,
            links,
            order,
            selection,
            opened: Rc::new(opened),
        }
    }

    fn follow_the_pointer(
        &self,
        id: &GlobalElementId,
        layout: &TextLayout,
        hitbox: &Hitbox,
        window: &mut Window,
    ) {
        let pointed = window.with_element_state(id, |pointed: Option<Pointed>, _| {
            let pointed = pointed.unwrap_or_default();
            (pointed.clone(), pointed)
        });
        let link_under = {
            let layout = layout.clone();
            let links = self.links.clone();
            move |position: Point<Pixels>| {
                layout
                    .index_for_position(position)
                    .ok()
                    .and_then(|index| link_at(&links, index))
            }
        };
        if hitbox.is_hovered(window) && link_under(window.mouse_position()).is_some() {
            window.set_cursor_style(CursorStyle::PointingHand, hitbox);
        }
        window.on_mouse_event({
            let (hitbox, pointed, link_under) =
                (hitbox.clone(), pointed.clone(), link_under.clone());
            move |event: &MouseMoveEvent, phase, window, _| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let over = hitbox
                    .is_hovered(window)
                    .then(|| link_under(event.position))
                    .flatten();
                if pointed.over.replace(over) != over {
                    window.refresh();
                }
            }
        });
        window.on_mouse_event({
            let (hitbox, pointed, link_under) =
                (hitbox.clone(), pointed.clone(), link_under.clone());
            move |event: &MouseDownEvent, phase, window, _| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                    let pressed = hitbox
                        .is_hovered(window)
                        .then(|| link_under(event.position))
                        .flatten();
                    pointed.pressed.set(pressed);
                }
            }
        });
        window.on_mouse_event({
            let hitbox = hitbox.clone();
            let links = self.links.clone();
            let opened = self.opened.clone();
            move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                    return;
                }
                let Some(pressed) = pointed.pressed.take() else {
                    return;
                };
                let released_on_it =
                    hitbox.is_hovered(window) && link_under(event.position) == Some(pressed);
                if released_on_it && !TextSelection::has_selection(window, cx) {
                    if let Some((_, url)) = links.get(pressed) {
                        opened(url, window, cx);
                    }
                }
            }
        });
    }
}

impl IntoElement for Written {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Written {
    type RequestLayoutState = TextSelectionHandle;
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::Label)
    }

    fn write_a11y_info(&self, node: &mut gpui_kit::accesskit::Node) {
        node.set_value(self.text.to_string());
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, TextSelectionHandle) {
        let handle = match id {
            Some(id) => window.with_element_state(id, |kept: Option<TextSelectionHandle>, _| {
                let handle =
                    kept.unwrap_or_else(|| TextSelectionHandle::new(self.text.clone(), cx));
                (handle.clone(), handle)
            }),
            None => TextSelectionHandle::new(self.text.clone(), cx),
        };
        let (layout, ()) = self.styled.request_layout(id, inspector, window, cx);
        (layout, handle)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        handle: &mut TextSelectionHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        self.styled
            .prepaint(id, inspector, bounds, &mut (), window, cx);
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let registration = TextSelectionRegistration::new(hitbox.clone(), bounds)
            .with_document_order(self.order)
            .with_text_bounds(vec![bounds])
            .with_rendered_element(handle, window, cx);
        handle.register(registration, window, cx);
        hitbox
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        handle: &mut TextSelectionHandle,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = self.styled.layout().clone();
        let run = TextSelectionRun::new(self.text.clone(), layout.clone(), bounds)
            .with_document_order(self.order);
        let selected = handle.update_runs(&[run], cx);
        for range in selected.ranges().iter().flatten() {
            let ends = (
                layout.position_for_index(range.start),
                layout.position_for_index(range.end),
            );
            if let (Some(start), Some(end)) = ends {
                for marked in selected_boxes(start, end, layout.bounds(), layout.line_height()) {
                    window.paint_quad(fill(marked, self.selection));
                }
            }
        }
        if let (Some(id), false) = (id, self.links.is_empty()) {
            self.follow_the_pointer(id, &layout, hitbox, window);
        }
        self.styled
            .paint(id, inspector, bounds, &mut (), &mut (), window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{super::lines::tests::message, *};

    fn shown_as_links(text: &str) -> Vec<String> {
        let message = message(text);
        links_in(&message)
            .into_iter()
            .map(|(range, url)| {
                let shown = &message.text()[range];
                assert_eq!(
                    url.as_str().trim_start_matches("https://"),
                    shown.trim_start_matches("https://")
                );
                shown.to_owned()
            })
            .collect()
    }

    #[test]
    fn ordinary_text_has_nothing_to_open() {
        for text in [
            "*not bold* _nor this_ ~~nor this~~",
            "# not a heading",
            "> not a quote",
            "`no code` and [no](link) & &amp; <b>no tags</b>",
            "back\\slash, 100% {braces}",
            "spaces  stay   as   they are",
        ] {
            let message = message(text);
            assert_eq!(message.text(), text);
            assert_eq!(links_in(&message), Links::new(), "{text}");
        }
    }

    #[test]
    fn links_are_marked_where_they_are_written() {
        assert_eq!(
            shown_as_links("see https://example.org/a_b?c=(1)&d=*e*f now"),
            ["https://example.org/a_b?c=(1)&d=*e*f"]
        );
        assert_eq!(shown_as_links("www.rust-lang.org"), ["www.rust-lang.org"]);
        assert_eq!(
            shown_as_links("\u{43f}\u{440}\u{438}: https://a.org and https://b.org/[x]."),
            ["https://a.org", "https://b.org/[x]"]
        );
    }

    #[test]
    fn a_place_in_the_text_knows_its_link() {
        let links = links_in(&message("a https://a.org b https://b.org"));
        assert_eq!(link_at(&links, 0), None);
        assert_eq!(link_at(&links, 2), Some(0));
        assert_eq!(link_at(&links, 15), None);
        assert_eq!(link_at(&links, 20), Some(1));
    }

    #[test]
    fn a_selection_over_several_lines_fills_the_lines_between() {
        let px = gpui_kit::px;
        let bounds = Bounds::new(point(px(10.), px(20.)), gpui_kit::size(px(100.), px(100.)));
        assert_eq!(
            selected_boxes(
                point(px(40.), px(20.)),
                point(px(30.), px(80.)),
                bounds,
                px(20.)
            ),
            vec![
                Bounds::from_corners(point(px(40.), px(20.)), point(px(110.), px(40.))),
                Bounds::from_corners(point(px(10.), px(40.)), point(px(110.), px(80.))),
                Bounds::from_corners(point(px(10.), px(80.)), point(px(30.), px(100.))),
            ]
        );
    }
}
