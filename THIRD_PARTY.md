# Third-party software

OpenEmber uses these direct dependencies. All are permissively licensed.
Transitive dependencies and their exact versions are listed in `Cargo.lock`.

| Crate | Licence | Use |
| --- | --- | --- |
| [wgpu](https://crates.io/crates/wgpu) | MIT OR Apache-2.0 | GPU device, surface and compute |
| [egui](https://crates.io/crates/egui) | MIT OR Apache-2.0 | Immediate-mode UI |
| [egui-wgpu](https://crates.io/crates/egui-wgpu) | MIT OR Apache-2.0 | Draws the egui meshes with wgpu |
| [egui-winit](https://crates.io/crates/egui-winit) | MIT OR Apache-2.0 | Feeds window input to egui |
| [winit](https://crates.io/crates/winit) | Apache-2.0 | Window and input |
| [glam](https://crates.io/crates/glam) | MIT OR Apache-2.0 | Vector and matrix math |
| [bytemuck](https://crates.io/crates/bytemuck) | Zlib OR Apache-2.0 OR MIT | Plain-data casting for GPU buffers |
| [thiserror](https://crates.io/crates/thiserror) | MIT OR Apache-2.0 | Error types |
| [pollster](https://crates.io/crates/pollster) | MIT OR Apache-2.0 | Blocks on wgpu futures |
