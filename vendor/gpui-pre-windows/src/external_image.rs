use std::fmt;

use gpui::{
    AtlasKey, AtlasTextureId, AtlasTextureKind, AtlasTile, Bounds, DevicePixels, ImageId, Point,
    Size, TileId,
};
use parking_lot::Mutex;
use windows::{
    Win32::Graphics::Direct3D11::{
        D3D11_COMPARISON_ALWAYS, D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_FLOAT32_MAX,
        D3D11_SAMPLER_DESC, D3D11_TEXTURE_ADDRESS_CLAMP, D3D11_TEXTURE2D_DESC, ID3D11Device,
        ID3D11DeviceContext, ID3D11SamplerState, ID3D11ShaderResourceView, ID3D11Texture2D,
    },
    core::Interface,
};

const FIRST_TEXTURE_INDEX: u32 = 1 << 31;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindError {
    NoDevice,
    ForeignDevice,
    NotATexture,
}

impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoDevice => "the renderer has no Direct3D device",
            Self::ForeignDevice => "the view belongs to another Direct3D device",
            Self::NotATexture => "the view is not a view of a 2D texture",
        })
    }
}

impl std::error::Error for BindError {}

struct Bound {
    image: ImageId,
    texture_index: u32,
    view: ID3D11ShaderResourceView,
    size: Size<DevicePixels>,
}

struct State {
    devices: Option<(ID3D11Device, ID3D11DeviceContext)>,
    sampler: Option<ID3D11SamplerState>,
    generation: u64,
    bound: Vec<Bound>,
    binds: u32,
}

static STATE: Mutex<State> = Mutex::new(State {
    devices: None,
    sampler: None,
    generation: 0,
    bound: Vec::new(),
    binds: 0,
});

impl State {
    fn free_texture_index(&mut self) -> u32 {
        loop {
            self.binds = self.binds.wrapping_add(1) % FIRST_TEXTURE_INDEX;
            let index = FIRST_TEXTURE_INDEX + self.binds;
            if self.bound.iter().all(|bound| bound.texture_index != index) {
                return index;
            }
        }
    }
}

pub fn device() -> Option<(ID3D11Device, ID3D11DeviceContext)> {
    STATE.lock().devices.clone()
}

pub fn device_generation() -> u64 {
    STATE.lock().generation
}

pub fn bind(image: ImageId, view: ID3D11ShaderResourceView) -> Result<(), BindError> {
    let mut state = STATE.lock();
    let (device, _) = state.devices.as_ref().ok_or(BindError::NoDevice)?;
    let of_view = unsafe { view.GetDevice() }.map_err(|_| BindError::ForeignDevice)?;
    if of_view != *device {
        return Err(BindError::ForeignDevice);
    }
    let texture: ID3D11Texture2D = unsafe { view.GetResource() }
        .and_then(|resource| resource.cast())
        .map_err(|_| BindError::NotATexture)?;
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut desc) };
    let size = Size {
        width: DevicePixels(i32::try_from(desc.Width).map_err(|_| BindError::NotATexture)?),
        height: DevicePixels(i32::try_from(desc.Height).map_err(|_| BindError::NotATexture)?),
    };
    let texture_index = state.free_texture_index();
    state.bound.retain(|bound| bound.image != image);
    state.bound.push(Bound {
        image,
        texture_index,
        view,
        size,
    });
    Ok(())
}

pub fn unbind(image: ImageId) {
    STATE.lock().bound.retain(|bound| bound.image != image);
}

pub(crate) fn devices_changed(devices: Option<(&ID3D11Device, &ID3D11DeviceContext)>) {
    let sampler = devices.and_then(|(device, _)| clamping_sampler(device));
    let mut state = STATE.lock();
    state.devices = devices.map(|(device, context)| (device.clone(), context.clone()));
    state.sampler = sampler;
    state.generation += 1;
    state.bound.clear();
}

pub(crate) fn tile(key: &AtlasKey) -> Option<AtlasTile> {
    let AtlasKey::Image(params) = key else {
        return None;
    };
    let state = STATE.lock();
    let bound = state
        .bound
        .iter()
        .find(|bound| bound.image == params.image_id)?;
    Some(AtlasTile {
        texture_id: AtlasTextureId {
            index: bound.texture_index,
            kind: AtlasTextureKind::Polychrome,
        },
        tile_id: TileId(bound.texture_index),
        padding: 0,
        bounds: Bounds {
            origin: Point::default(),
            size: bound.size,
        },
    })
}

pub(crate) fn is_external(texture: AtlasTextureId) -> bool {
    texture.kind == AtlasTextureKind::Polychrome && texture.index >= FIRST_TEXTURE_INDEX
}

pub(crate) fn view(texture: AtlasTextureId) -> Option<ID3D11ShaderResourceView> {
    let state = STATE.lock();
    state
        .bound
        .iter()
        .find(|bound| bound.texture_index == texture.index)
        .map(|bound| bound.view.clone())
}

pub(crate) fn sampler() -> Option<ID3D11SamplerState> {
    STATE.lock().sampler.clone()
}

fn clamping_sampler(device: &ID3D11Device) -> Option<ID3D11SamplerState> {
    let desc = D3D11_SAMPLER_DESC {
        Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
        AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
        AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
        AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
        MipLODBias: 0.0,
        MaxAnisotropy: 1,
        ComparisonFunc: D3D11_COMPARISON_ALWAYS,
        BorderColor: [0.0; 4],
        MinLOD: 0.0,
        MaxLOD: D3D11_FLOAT32_MAX,
    };
    let mut sampler = None;
    unsafe { device.CreateSamplerState(&desc, Some(&mut sampler)) }.ok()?;
    sampler
}

#[cfg(test)]
mod tests {
    use std::{borrow::Cow, cell::Cell};

    use gpui::{PlatformAtlas, RenderImageParams};
    use windows::Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_WARP,
            Direct3D11::{
                D3D11_BIND_SHADER_RESOURCE, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
                D3D11_USAGE_DEFAULT, D3D11CreateDevice,
            },
            Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC},
        },
    };

    use super::*;
    use crate::DirectXAtlas;

    fn software_device() -> (ID3D11Device, ID3D11DeviceContext) {
        let mut device = None;
        let mut context = None;
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_WARP,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
        }
        .expect("the software rasterizer starts");
        (device.expect("a device"), context.expect("a context"))
    }

    fn view_of_a_texture(
        device: &ID3D11Device,
        width: u32,
        height: u32,
    ) -> ID3D11ShaderResourceView {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut texture = None;
        unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture)) }
            .expect("a texture is created");
        let mut view = None;
        unsafe {
            device.CreateShaderResourceView(&texture.expect("a texture"), None, Some(&mut view))
        }
        .expect("a view is created");
        view.expect("a view")
    }

    fn key(image: ImageId) -> AtlasKey {
        AtlasKey::Image(RenderImageParams {
            image_id: image,
            frame_index: 0,
        })
    }

    #[test]
    fn a_bound_image_is_its_own_texture_until_it_is_unbound_or_the_device_changes() {
        let (first, context) = software_device();
        let before = device_generation();
        devices_changed(Some((&first, &context)));
        assert_ne!(device_generation(), before);
        assert!(device().is_some_and(|(current, _)| current == first));

        let atlas = DirectXAtlas::new(&first, &context);
        let image = ImageId(usize::MAX);
        let uploads = Cell::new(0);
        let one_pixel = Size {
            width: DevicePixels(1),
            height: DevicePixels(1),
        };
        let mut upload = || {
            uploads.set(uploads.get() + 1);
            Ok(Some((one_pixel, Cow::Owned(vec![0u8; 4]))))
        };
        let mut tile_of = |image| {
            atlas
                .get_or_insert_with(key(image), &mut upload)
                .expect("the atlas answers")
                .expect("with a tile")
        };

        bind(image, view_of_a_texture(&first, 640, 360)).expect("a view of this device binds");
        let bound = tile_of(image);
        assert_eq!(uploads.get(), 0);
        assert_eq!(
            bound.bounds,
            Bounds {
                origin: Point::default(),
                size: Size {
                    width: DevicePixels(640),
                    height: DevicePixels(360),
                },
            }
        );
        assert!(atlas.get_texture_view(bound.texture_id).is_some());
        atlas.remove(&key(image));
        assert!(atlas.get_texture_view(bound.texture_id).is_some());

        unbind(image);
        assert!(atlas.get_texture_view(bound.texture_id).is_none());
        let uploaded = tile_of(image);
        assert_eq!(uploads.get(), 1);
        assert_eq!(uploaded.bounds.size, one_pixel);
        assert!(!is_external(uploaded.texture_id));

        bind(image, view_of_a_texture(&first, 320, 180)).expect("a view of this device binds");
        let bound_again = tile_of(image);
        assert_eq!(uploads.get(), 1);
        assert_ne!(bound_again.texture_id, bound.texture_id);
        assert!(atlas.get_texture_view(bound_again.texture_id).is_some());

        let (other, other_context) = software_device();
        assert_eq!(
            bind(ImageId(usize::MAX - 1), view_of_a_texture(&other, 2, 2)),
            Err(BindError::ForeignDevice)
        );
        let generation = device_generation();
        devices_changed(Some((&other, &other_context)));
        assert_ne!(device_generation(), generation);
        assert!(atlas.get_texture_view(bound_again.texture_id).is_none());
        assert_eq!(tile_of(image), uploaded);

        devices_changed(None);
        assert!(device().is_none());
        assert_eq!(
            bind(image, view_of_a_texture(&other, 2, 2)),
            Err(BindError::NoDevice)
        );
    }
}
