# gpui-pre-windows 0.3.12, changed

This is the `gpui-pre-windows` crate, version 0.3.12, as published on crates.io (Zed's `gpui_windows`, Apache-2.0, see `LICENSE-APACHE`), with one addition made for Whisperia: a texture that is already on the video card can be drawn as an image, without its pixels passing through the processor.

Changed files:

- `src/external_image.rs` is new: the Direct3D device of the renderer, and binding a shader resource view to an image id.
- `src/gpui_windows.rs` exports that module.
- `src/directx_atlas.rs` answers for a bound image id with a tile that covers its texture, and gives its view to the renderer.
- `src/directx_renderer.rs` samples such a texture with a clamping sampler.
- `src/platform.rs` tells the module when the device is created, dropped or lost.
- `Cargo.toml` has an empty `[workspace]` table, so that the crate builds on its own.
