use std::{collections::HashMap, sync::Arc};

use gpui_kit::{
    base::Button as Pressable,
    component::{
        button::{Button, ButtonVariants},
        Sizable,
    },
    div, img,
    prelude::*,
    px, AnyElement, App, Entity, FontWeight, ObjectFit, Pixels, RenderImage, SharedString,
};

use crate::{
    app::Url,
    gui::{
        assets::Icon,
        theme::{self, Themed},
        widgets::{self, caption, icon, note, text, tip},
        Act, Front,
    },
    preview::{LinkPreview, Picture},
};

const WIDE_PICTURE: u32 = 300;
const TITLE_LINE: Pixels = px(18.0);
const LINES_OF_DESCRIPTION: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Below,
    Beside,
}

fn place_of(picture: &Picture) -> Place {
    if picture.width() >= WIDE_PICTURE {
        Place::Below
    } else {
        Place::Beside
    }
}

fn image_of(picture: &Picture) -> Option<Arc<RenderImage>> {
    widgets::picture(picture.width(), picture.height(), picture.rgba())
}

struct Held {
    of: Arc<LinkPreview>,
    image: Arc<RenderImage>,
    shown: bool,
}

#[derive(Default)]
pub(super) struct Pictures {
    held: HashMap<Url, Held>,
    replaced: Vec<Arc<RenderImage>>,
}

impl Pictures {
    pub(super) fn of(&mut self, url: &Url, preview: &Arc<LinkPreview>) -> Option<Arc<RenderImage>> {
        if let Some(held) = self.held.get_mut(url) {
            if Arc::ptr_eq(&held.of, preview) {
                held.shown = true;
                return Some(held.image.clone());
            }
        }
        let image = image_of(preview.picture.as_ref()?)?;
        let held = Held {
            of: preview.clone(),
            image: image.clone(),
            shown: true,
        };
        if let Some(before) = self.held.insert(url.clone(), held) {
            self.replaced.push(before.image);
        }
        Some(image)
    }

    pub(super) fn let_go_of_the_unseen(&mut self) -> Vec<Arc<RenderImage>> {
        let mut gone = std::mem::take(&mut self.replaced);
        self.held.retain(|_, held| {
            let shown = std::mem::take(&mut held.shown);
            if !shown {
                gone.push(held.image.clone());
            }
            shown
        });
        gone
    }

    pub(super) fn let_go(&mut self) -> Vec<Arc<RenderImage>> {
        let mut gone = std::mem::take(&mut self.replaced);
        gone.extend(self.held.drain().map(|(_, held)| held.image));
        gone
    }
}

pub(super) struct Embed<'a> {
    pub line: u64,
    pub place: usize,
    pub url: &'a Url,
    pub preview: &'a LinkPreview,
    pub image: Option<Arc<RenderImage>>,
    pub on_the_side: bool,
}

pub(super) fn embed(shown: Embed<'_>, front: &Entity<Front>, cx: &App) -> AnyElement {
    let c = *cx.c();
    let Embed {
        line,
        place,
        url,
        preview,
        image,
        on_the_side,
    } = shown;
    let group = SharedString::from(format!("preview-{line}-{place}"));
    let address = SharedString::new(url.as_str());
    let picture = preview.picture.as_ref().zip(image);
    let below = picture
        .as_ref()
        .filter(|(picture, _)| place_of(picture) == Place::Below)
        .map(|(picture, image)| {
            div()
                .relative()
                .w_full()
                .max_w(px(picture.width() as f32))
                .aspect_ratio(picture.width() as f32 / picture.height() as f32)
                .mt(theme::SPACE_XS)
                .child(
                    img(image.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(theme::RADIUS_SMALL)
                        .object_fit(ObjectFit::Cover),
                )
        });
    let beside = picture
        .as_ref()
        .filter(|(picture, _)| place_of(picture) == Place::Beside)
        .map(|(_, image)| {
            img(image.clone())
                .size(theme::EMBED_THUMB)
                .flex_none()
                .rounded(theme::RADIUS_SMALL)
                .object_fit(ObjectFit::Cover)
        });
    let title = preview.title.clone().map(|title| {
        let opening = front.clone();
        let opened = address.clone();
        Pressable::new(("open", place))
            .accessibility_label(format!("Open {address}"))
            .focusable(false)
            .max_w_full()
            .cursor_pointer()
            .on_click(move |_, _, cx| {
                opening.act(cx, |front| front.core.open_link(&opened));
            })
            .child(
                text(title, cx)
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(TITLE_LINE)
                    .line_clamp(2),
            )
    });
    let description = preview
        .description
        .clone()
        .map(|said| caption(said, cx).line_clamp(LINES_OF_DESCRIPTION));
    let hiding = front.clone();
    let hidden = address.clone();
    div()
        .group(group.clone())
        .relative()
        .w_full()
        .max_w(theme::CHAT_CARD)
        .flex()
        .rounded(theme::RADIUS_SMALL)
        .bg(if on_the_side { c.raised } else { c.card })
        .overflow_hidden()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .gap(theme::SPACE_M)
                .p(theme::SPACE_M)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(theme::SPACE_XS)
                        .child(note(preview.site.clone(), cx).max_w_full())
                        .children(title)
                        .children(description)
                        .children(below),
                )
                .children(beside),
        )
        .child(
            div()
                .absolute()
                .top(theme::SPACE_XS)
                .right(theme::SPACE_XS)
                .rounded(theme::RADIUS_SMALL)
                .bg(if on_the_side { c.raised } else { c.card })
                .opacity(0.0)
                .group_hover(group, |plate| plate.opacity(1.0))
                .child(
                    tip("Hide the preview").at_the_end().over(
                        ("hide-tip", place),
                        Button::new(("hide", place))
                            .ghost()
                            .xsmall()
                            .accessibility_label(format!("Hide the preview of {address}"))
                            .child(icon(Icon::Close, theme::ICON_MARK, c.text_dim))
                            .on_click(move |_, _, cx| {
                                hiding.act(cx, |front| front.core.hide_preview(line, &hidden));
                            }),
                    ),
                ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview(picture: Option<Picture>) -> Arc<LinkPreview> {
        Arc::new(LinkPreview {
            site: "example.org".into(),
            title: None,
            description: None,
            picture,
        })
    }

    fn address(text: &str) -> Url {
        Url::parse(text).unwrap()
    }

    #[test]
    fn a_wide_picture_stands_below_the_words_and_a_small_one_beside_them() {
        assert_eq!(place_of(&Picture::plain(400, 210, [0; 4])), Place::Below);
        assert_eq!(place_of(&Picture::plain(120, 120, [0; 4])), Place::Beside);
    }

    #[test]
    fn a_picture_is_made_once_for_its_preview() {
        let mut pictures = Pictures::default();
        let url = address("https://example.org");
        let shown = preview(Some(Picture::plain(40, 30, [1, 2, 3, 255])));
        let first = pictures.of(&url, &shown).unwrap();
        let again = pictures.of(&url, &shown).unwrap();
        assert_eq!(first.id, again.id);
        assert!(pictures.of(&url, &preview(None)).is_none());
    }

    #[test]
    fn a_picture_not_shown_since_the_last_look_is_let_go() {
        let mut pictures = Pictures::default();
        let (a, b) = (address("https://a.org"), address("https://b.org"));
        let shown = preview(Some(Picture::plain(40, 30, [1, 2, 3, 255])));
        let of_a = pictures.of(&a, &shown).unwrap();
        let of_b = pictures.of(&b, &shown).unwrap();
        assert!(pictures.let_go_of_the_unseen().is_empty());
        pictures.of(&a, &shown);
        let gone = pictures.let_go_of_the_unseen();
        assert_eq!(gone.len(), 1);
        assert_eq!(gone[0].id, of_b.id);
        let rest = pictures.let_go();
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].id, of_a.id);
    }

    #[test]
    fn a_new_preview_of_the_same_address_replaces_the_picture() {
        let mut pictures = Pictures::default();
        let url = address("https://example.org");
        let old = pictures
            .of(&url, &preview(Some(Picture::plain(40, 30, [0; 4]))))
            .unwrap();
        let new = pictures
            .of(&url, &preview(Some(Picture::plain(40, 30, [0; 4]))))
            .unwrap();
        assert_ne!(old.id, new.id);
        let gone = pictures.let_go_of_the_unseen();
        assert_eq!(gone.len(), 1);
        assert_eq!(gone[0].id, old.id);
    }
}
