use std::{
    collections::HashMap,
    panic::Location,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

use bytes::Bytes;
use futures::{channel::mpsc, StreamExt};
use gpui_kit::{
    px, size, App, AsyncApp, Bounds, Corners, Element, ElementId, Entity, Global, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, RenderImage, Size, Style, Task, WeakEntity,
    Window,
};
use gpui_windows::external_image;
use image::{Frame, RgbaImage};
use whisperia_proto::PeerId;
use whisperia_winmedia::{
    adapter_luid, AdapterLuid, ImportedTextures, SharedDecoder, SharedEvent, SharedTextures,
};

use super::Front;
use crate::screen::{
    ListedSource, Preview, ScreenBackend, ScreenError, ShareHandle, ShareOut, SourceKey,
    ViewerEvent, ViewerEvents, ViewerHandle,
};

struct Share {
    generation: u64,
    device_generation: u64,
    imported: ImportedTextures,
    images: Vec<Arc<RenderImage>>,
}

impl Share {
    fn open(generation: u64, shared: SharedTextures) -> Result<Self, ScreenError> {
        let device_generation = external_image::device_generation();
        let (device, context) = external_image::device().ok_or(ScreenError::NoDevice)?;
        let mut share = Self {
            generation,
            device_generation,
            imported: ImportedTextures::open(&device, &context, shared)?,
            images: Vec::new(),
        };
        for view in share.imported.views() {
            let image = Arc::new(RenderImage::new(vec![Frame::new(RgbaImage::new(1, 1))]));
            external_image::bind(image.id, view.clone())?;
            share.images.push(image);
        }
        Ok(share)
    }

    fn take(&mut self) -> Result<Option<usize>, ScreenError> {
        if self.device_generation != external_image::device_generation() {
            return Err(ScreenError::DeviceReplaced);
        }
        Ok(self.imported.take()?)
    }
}

impl Drop for Share {
    fn drop(&mut self) {
        for image in &self.images {
            external_image::unbind(image.id);
        }
    }
}

enum News {
    Textures(SharedTextures),
    Picture,
    Gone,
}

struct Told {
    sharer: PeerId,
    generation: u64,
    news: News,
    events: Option<ViewerEvents>,
}

struct Shown {
    shares: HashMap<PeerId, Share>,
    front: WeakEntity<Front>,
    on_picture: Box<dyn Fn()>,
    _told: Task<()>,
}

impl Global for Shown {}

#[derive(Clone)]
pub(crate) struct Picture {
    image: Arc<RenderImage>,
    size: (u32, u32),
}

pub(crate) fn current(sharer: PeerId, cx: &App) -> Option<Picture> {
    let share = cx.try_global::<Shown>()?.shares.get(&sharer)?;
    Some(Picture {
        image: share.images.get(share.imported.held()?)?.clone(),
        size: share.imported.size(),
    })
}

fn heard(shown: &mut Shown, told: Told) -> Result<bool, ScreenError> {
    let Told {
        sharer,
        generation,
        news,
        ..
    } = told;
    match news {
        News::Textures(shared) => {
            shown.shares.remove(&sharer);
            shown
                .shares
                .insert(sharer, Share::open(generation, shared)?);
            Ok(false)
        }
        News::Picture => {
            let Some(share) = shown
                .shares
                .get_mut(&sharer)
                .filter(|share| share.generation == generation)
            else {
                return Ok(false);
            };
            match share.take() {
                Ok(taken) => Ok(taken.is_some()),
                Err(e) => {
                    shown.shares.remove(&sharer);
                    Err(e)
                }
            }
        }
        News::Gone => {
            if shown
                .shares
                .get(&sharer)
                .is_some_and(|share| share.generation == generation)
            {
                shown.shares.remove(&sharer);
            }
            Ok(false)
        }
    }
}

pub(super) struct InWindow {
    inner: Arc<dyn ScreenBackend>,
    adapter_luid: AdapterLuid,
    tell: mpsc::UnboundedSender<Told>,
}

pub(super) struct Pictures {
    told: mpsc::UnboundedReceiver<Told>,
}

pub(super) fn in_window(
    inner: Arc<dyn ScreenBackend>,
) -> Result<(Arc<dyn ScreenBackend>, Pictures), ScreenError> {
    let (device, _) = external_image::device().ok_or(ScreenError::NoDevice)?;
    let adapter_luid = adapter_luid(&device)?;
    let (tell, told) = mpsc::unbounded();
    let screen = Arc::new(InWindow {
        inner,
        adapter_luid,
        tell,
    });
    Ok((screen, Pictures { told }))
}

impl Pictures {
    pub(super) fn show_in(self, front: &Entity<Front>, on_picture: Box<dyn Fn()>, cx: &mut App) {
        let mut told = self.told;
        let task = cx.spawn(async move |cx: &mut AsyncApp| {
            while let Some(told) = told.next().await {
                cx.update(|cx| {
                    let events = told.events.clone();
                    let shown = cx.global_mut::<Shown>();
                    match heard(shown, told) {
                        Ok(true) => {
                            (shown.on_picture)();
                            let front = shown.front.clone();
                            let _ = front.update(cx, |_, cx| cx.notify());
                        }
                        Ok(false) => {}
                        Err(e) => {
                            if let Some(events) = events {
                                let _ = events.send(ViewerEvent::Failed(e));
                            }
                        }
                    }
                });
            }
        });
        cx.set_global(Shown {
            shares: HashMap::new(),
            front: front.downgrade(),
            on_picture,
            _told: task,
        });
    }
}

struct Viewer {
    sharer: PeerId,
    generation: u64,
    decoder: SharedDecoder,
    tell: mpsc::UnboundedSender<Told>,
}

impl ViewerHandle for Viewer {
    fn push(&self, data: Bytes, keyframe: bool) {
        self.decoder.push(data, keyframe);
    }
}

impl Drop for Viewer {
    fn drop(&mut self) {
        self.decoder.stop();
        let _ = self.tell.unbounded_send(Told {
            sharer: self.sharer,
            generation: self.generation,
            news: News::Gone,
            events: None,
        });
    }
}

impl ScreenBackend for InWindow {
    fn list(&self) -> Result<Vec<ListedSource>, ScreenError> {
        self.inner.list()
    }

    fn preview(&self, key: SourceKey) -> Option<Preview> {
        self.inner.preview(key)
    }

    fn icon(&self, key: SourceKey) -> Option<Preview> {
        self.inner.icon(key)
    }

    fn share(
        &self,
        source: SourceKey,
        settings: &crate::config::ShareConfig,
        out: ShareOut,
    ) -> Result<Box<dyn ShareHandle>, ScreenError> {
        self.inner.share(source, settings, out)
    }

    fn view(
        &self,
        sharer: PeerId,
        events: ViewerEvents,
    ) -> Result<Arc<dyn ViewerHandle>, ScreenError> {
        static GENERATIONS: AtomicU64 = AtomicU64::new(0);
        let generation = GENERATIONS.fetch_add(1, Ordering::Relaxed);
        let tell = self.tell.clone();
        let decoder = SharedDecoder::open(
            self.adapter_luid,
            Box::new(move |event| {
                let news = match event {
                    SharedEvent::Textures(shared) => News::Textures(shared),
                    SharedEvent::Picture => News::Picture,
                    SharedEvent::NeedKeyframe => {
                        let _ = events.send(ViewerEvent::NeedKeyframe);
                        return;
                    }
                    SharedEvent::Failed(e) => {
                        let _ = events.send(ViewerEvent::Failed(e.into()));
                        return;
                    }
                };
                let _ = tell.unbounded_send(Told {
                    sharer,
                    generation,
                    news,
                    events: Some(events.clone()),
                });
            }),
        )?;
        Ok(Arc::new(Viewer {
            sharer,
            generation,
            decoder,
            tell: self.tell.clone(),
        }))
    }
}

fn fitted(picture: (u32, u32), into: Bounds<Pixels>) -> Bounds<Pixels> {
    let (width, height) = (picture.0.max(1) as f32, picture.1.max(1) as f32);
    let scale = (f32::from(into.size.width) / width).min(f32::from(into.size.height) / height);
    Bounds::centered_at(into.center(), size(px(width * scale), px(height * scale)))
}

impl IntoElement for Picture {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Picture {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style {
            size: Size::full(),
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let shown = fitted(self.size, bounds);
        let painted = window.paint_image(
            shown,
            shown,
            Corners::default(),
            self.image.clone(),
            0,
            false,
        );
        if let Err(e) = painted {
            tracing::warn!("a picture could not be painted: {e:#}");
        }
    }
}
