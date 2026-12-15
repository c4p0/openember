//! Auxiliary volume fields for the data passes: velocity and pressure.
//!
//! Both live in their own 3D textures, so a pass can read them without a host
//! round trip. Until a frame sets them, the bindings point at 1x1x1 textures
//! that hold zero, and every data pass reads zero.

use openember_core::Grid;

use crate::RenderError;

/// The velocity and pressure textures the raymarch reads.
pub(crate) struct AuxFields {
    /// Texture behind [`Self::velocity_view`], kept alive.
    _velocity: Option<wgpu::Texture>,
    /// Texture behind [`Self::pressure_view`], kept alive.
    _pressure: Option<wgpu::Texture>,
    /// Texture behind [`Self::age_view`], kept alive.
    _age: Option<wgpu::Texture>,
    /// Texture behind [`Self::fuel_view`], kept alive.
    _fuel: Option<wgpu::Texture>,
    /// The zeros used when no field is set.
    dummy_velocity: wgpu::TextureView,
    /// The zeros used when no field is set.
    dummy_pressure: wgpu::TextureView,
    /// The zeros used when no field is set.
    dummy_age: wgpu::TextureView,
    /// The zeros used when no field is set.
    dummy_fuel: wgpu::TextureView,
    /// What the shader reads as velocity.
    pub(crate) velocity_view: wgpu::TextureView,
    /// What the shader reads as pressure.
    pub(crate) pressure_view: wgpu::TextureView,
    /// What the shader reads as smoke age.
    pub(crate) age_view: wgpu::TextureView,
    /// What the shader reads as fuel.
    pub(crate) fuel_view: wgpu::TextureView,
    /// Size of the real textures, zero when the dummies are bound.
    size: [u32; 3],
}

impl AuxFields {
    /// Binds the zero textures.
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let velocity = dummy(device, "dummy velocity", wgpu::TextureFormat::Rgba32Float);
        let pressure = dummy(device, "dummy pressure", wgpu::TextureFormat::R32Float);
        let age = dummy(device, "dummy age", wgpu::TextureFormat::R32Float);
        let fuel = dummy(device, "dummy fuel", wgpu::TextureFormat::R32Float);
        Self {
            _velocity: None,
            _pressure: None,
            _age: None,
            _fuel: None,
            dummy_velocity: velocity.clone(),
            dummy_pressure: pressure.clone(),
            dummy_age: age.clone(),
            dummy_fuel: fuel.clone(),
            velocity_view: velocity,
            pressure_view: pressure,
            age_view: age,
            fuel_view: fuel,
            size: [0; 3],
        }
    }

    /// Uploads one snapshot of both fields.
    pub(crate) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        grid: Grid,
        velocity: &[[f32; 3]],
        pressure: &[f32],
    ) -> Result<(), RenderError> {
        let cells = grid.cell_count();
        for found in [velocity.len(), pressure.len()] {
            if found != cells {
                return Err(RenderError::DimensionMismatch {
                    expected: cells,
                    found,
                });
            }
        }
        if grid.size != self.size {
            let velocity_texture = field(
                device,
                "velocity",
                grid.size,
                wgpu::TextureFormat::Rgba32Float,
            );
            let pressure_texture =
                field(device, "pressure", grid.size, wgpu::TextureFormat::R32Float);
            self.velocity_view =
                velocity_texture.create_view(&wgpu::TextureViewDescriptor::default());
            self.pressure_view =
                pressure_texture.create_view(&wgpu::TextureViewDescriptor::default());
            self._velocity = Some(velocity_texture);
            self._pressure = Some(pressure_texture);
            self.size = grid.size;
        }
        let Some(velocity_texture) = &self._velocity else {
            return Ok(());
        };
        let Some(pressure_texture) = &self._pressure else {
            return Ok(());
        };
        let [nx, ny, nz] = grid.size;
        let mut rgba = Vec::with_capacity(cells * 4);
        for value in velocity {
            rgba.extend_from_slice(&[value[0], value[1], value[2], 0.0]);
        }
        write(queue, velocity_texture, &rgba, 16, nx, ny, nz);
        write(queue, pressure_texture, pressure, 4, nx, ny, nz);
        Ok(())
    }

    /// Points the shader at a live age texture, kept alive here. Passing
    /// `None` goes back to the zeros.
    pub(crate) fn set_age(&mut self, texture: Option<&wgpu::Texture>) {
        match texture {
            Some(texture) => {
                self.age_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
                self._age = Some(texture.clone());
            }
            None => {
                self._age = None;
                self.age_view = self.dummy_age.clone();
            }
        }
    }

    /// The age texture the blend reads, when one is bound.
    pub(crate) fn age_texture(&self) -> Option<&wgpu::Texture> {
        self._age.as_ref()
    }

    /// Points the shader at a live fuel texture, kept alive here. Passing
    /// `None` goes back to zero fuel.
    pub(crate) fn set_fuel(&mut self, texture: Option<&wgpu::Texture>) {
        match texture {
            Some(texture) => {
                self.fuel_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
                self._fuel = Some(texture.clone());
            }
            None => {
                self._fuel = None;
                self.fuel_view = self.dummy_fuel.clone();
            }
        }
    }

    /// Goes back to the zero textures.
    pub(crate) fn clear(&mut self) {
        self._velocity = None;
        self._pressure = None;
        self.size = [0; 3];
        self.velocity_view = self.dummy_velocity.clone();
        self.pressure_view = self.dummy_pressure.clone();
    }
}

/// Pads every row to 256 bytes, which `write_texture` requires.
fn write(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    data: &[f32],
    texel_bytes: usize,
    nx: u32,
    ny: u32,
    nz: u32,
) {
    let values = texel_bytes / 4;
    let row_bytes = nx as usize * texel_bytes;
    let padded = row_bytes.div_ceil(256) * 256;
    let mut bytes = vec![0u8; padded * ny as usize * nz as usize];
    for z in 0..nz as usize {
        for y in 0..ny as usize {
            let source = (z * ny as usize + y) * nx as usize * values;
            let target = (z * ny as usize + y) * padded;
            for x in 0..nx as usize {
                for part in 0..values {
                    let value = data[source + x * values + part];
                    let at = target + x * texel_bytes + part * 4;
                    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
                }
            }
        }
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(padded as u32),
            rows_per_image: Some(ny),
        },
        wgpu::Extent3d {
            width: nx,
            height: ny,
            depth_or_array_layers: nz,
        },
    );
}

fn dummy(device: &wgpu::Device, label: &str, format: wgpu::TextureFormat) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn field(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 3],
    format: wgpu::TextureFormat,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: size[2],
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}
