use windows::{
    core::Interface,
    Win32::Graphics::Direct3D11::{
        ID3D11Device, ID3D11Device1, ID3D11Device5, ID3D11DeviceContext, ID3D11DeviceContext4,
        ID3D11Fence, ID3D11ShaderResourceView, ID3D11Texture2D,
    },
};

use crate::{
    present,
    shared::{ReaderQueue, SharedHandle, SharedTextures},
    Context, Error,
};

struct Fences {
    context: ID3D11DeviceContext4,
    written: ID3D11Fence,
    read: ID3D11Fence,
}

impl ReaderQueue for Fences {
    fn signal_read(&self, value: u64) -> Result<(), Error> {
        unsafe { self.context.Signal(&self.read, value) }
            .context("telling the decoder a picture is done")
    }

    fn wait_written(&self, value: u64) -> Result<(), Error> {
        unsafe { self.context.Wait(&self.written, value) }.context("waiting for the picture")
    }
}

pub struct ImportedTextures {
    views: Vec<ID3D11ShaderResourceView>,
    shared: SharedTextures,
    fences: Fences,
}

fn open_fence(
    device: &ID3D11Device5,
    handle: &SharedHandle,
    what: &'static str,
) -> Result<ID3D11Fence, Error> {
    let mut fence = None;

    unsafe { device.OpenSharedFence(handle.raw(), &mut fence) }.context(what)?;
    present(fence, what)
}

fn open_view(
    device: &ID3D11Device1,
    handle: &SharedHandle,
) -> Result<ID3D11ShaderResourceView, Error> {
    let texture: ID3D11Texture2D =
        unsafe { device.OpenSharedResource1(handle.raw()) }.context("opening a shared texture")?;
    let mut view = None;

    unsafe { device.CreateShaderResourceView(&texture, None, Some(&mut view)) }
        .context("making a shared texture readable")?;
    present(view, "the view of a shared texture")
}

impl ImportedTextures {
    pub fn open(
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        shared: SharedTextures,
    ) -> Result<Self, Error> {
        let device1: ID3D11Device1 = device.cast().context("ID3D11Device1")?;
        let device5: ID3D11Device5 = device.cast().context("ID3D11Device5")?;
        let views = shared
            .textures
            .iter()
            .map(|handle| open_view(&device1, handle))
            .collect::<Result<_, _>>()?;
        let fences = Fences {
            context: context.cast().context("ID3D11DeviceContext4")?,
            written: open_fence(&device5, &shared.written, "opening the decoder's fence")?,
            read: open_fence(&device5, &shared.read, "opening the window's fence")?,
        };
        Ok(Self {
            views,
            shared,
            fences,
        })
    }

    pub fn views(&self) -> &[ID3D11ShaderResourceView] {
        &self.views
    }

    pub fn size(&self) -> (u32, u32) {
        self.shared.size()
    }

    pub fn take(&mut self) -> Result<Option<usize>, Error> {
        self.shared.take(&self.fences)
    }

    pub fn held(&self) -> Option<usize> {
        self.shared.held()
    }

    #[cfg(feature = "testing")]
    pub(crate) fn written_within(
        &self,
        value: u64,
        patience: std::time::Duration,
    ) -> Result<bool, Error> {
        use windows::Win32::{
            Foundation::{CloseHandle, WAIT_OBJECT_0},
            System::Threading::{CreateEventW, WaitForSingleObject},
        };

        let reached =
            unsafe { CreateEventW(None, false, false, None) }.context("creating an event")?;

        let asked = unsafe { self.fences.written.SetEventOnCompletion(value, reached) }
            .context("asking to hear of a written picture");
        let millis = u32::try_from(patience.as_millis()).unwrap_or(u32::MAX);

        let heard =
            asked.is_ok() && unsafe { WaitForSingleObject(reached, millis) } == WAIT_OBJECT_0;

        let _ = unsafe { CloseHandle(reached) };
        asked.map(|()| heard)
    }
}
