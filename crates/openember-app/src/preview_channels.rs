//! The Preview tab's live channel tiles: density, temperature and velocity.
//!
//! The CPU mirror takes the volume the solver read back and builds one
//! front-facing maximum-intensity picture per channel, along z. It is pure so a
//! test can feed it a small volume and check the pixels, and the app turns the
//! three pictures into egui textures for the Preview tab.

use openember_core::Volume;

/// One channel's RGBA8 picture, with the figures the panel shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ChannelTiles {
    /// Pixels across.
    pub width: u32,
    /// Pixels down.
    pub height: u32,
    /// Density, greyscale.
    pub density: Vec<u8>,
    /// Temperature, by the blackbody ramp.
    pub temperature: Vec<u8>,
    /// Velocity: direction as colour, speed as brightness.
    pub velocity: Vec<u8>,
    /// Largest density in the grid.
    pub max_density: f32,
    /// Largest temperature in the grid.
    pub max_temperature: f32,
    /// Largest speed in the grid, in metres per second.
    pub max_speed: f32,
}

impl ChannelTiles {
    /// Builds the three channel pictures from one volume.
    ///
    /// `size` is the grid size `[nx, ny, nz]`; the volume must hold `nx * ny *
    /// nz` cells. Each pixel is the front-facing maximum along z: the largest
    /// density, the largest temperature and the fastest cell of its column.
    pub(crate) fn from_volume(volume: &Volume, size: [u32; 3]) -> Self {
        let [nx, ny, nz] = size.map(|n| n.max(1));
        let cells = (nx as usize) * (ny as usize) * (nz as usize);
        if volume.density.len() < cells
            || volume.temperature.len() < cells
            || volume.velocity.len() < cells
        {
            return Self::default();
        }
        let width = nx;
        let height = ny;
        let count = (width as usize) * (height as usize);
        let mut density = vec![0u8; count * 4];
        let mut temperature = vec![0u8; count * 4];
        let mut velocity = vec![0u8; count * 4];
        let mut max_density = 0.0f32;
        let mut max_temperature = 0.0f32;
        let mut max_speed = 0.0f32;
        // Front-facing means the camera looks at z = 0 first; max projection
        // gives the same figure from either end.
        let index = |x: usize, y: usize, z: usize| x + (nx as usize) * (y + (ny as usize) * z);
        let mut column_density = vec![0.0f32; count];
        let mut column_temperature = vec![0.0f32; count];
        let mut column_velocity = vec![[0.0f32; 3]; count];
        let mut column_speed = vec![0.0f32; count];
        for z in 0..nz as usize {
            for y in 0..ny as usize {
                for x in 0..nx as usize {
                    let cell = index(x, y, z);
                    let pixel = x + (width as usize) * y;
                    let rho = volume.density[cell].max(0.0);
                    if rho.is_finite() && rho > column_density[pixel] {
                        column_density[pixel] = rho;
                        max_density = max_density.max(rho);
                    }
                    let heat = volume.temperature[cell].max(0.0);
                    if heat.is_finite() && heat > column_temperature[pixel] {
                        column_temperature[pixel] = heat;
                        max_temperature = max_temperature.max(heat);
                    }
                }
            }
        }
        // Velocity follows the smoke: a cell counts when its density is at
        // least 5 percent of its column's peak, so the ambient solver noise
        // away from the plume does not fill the tile.
        for z in 0..nz as usize {
            for y in 0..ny as usize {
                for x in 0..nx as usize {
                    let pixel = x + (width as usize) * y;
                    let peak = column_density[pixel];
                    if peak <= 0.0 {
                        continue;
                    }
                    let cell = index(x, y, z);
                    let rho = volume.density[cell].max(0.0);
                    if !rho.is_finite() || rho < peak * 0.05 {
                        continue;
                    }
                    let v = volume.velocity[cell];
                    let speed = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    if speed.is_finite() && speed > column_speed[pixel] {
                        column_speed[pixel] = speed;
                        column_velocity[pixel] = v;
                        max_speed = max_speed.max(speed);
                    }
                }
            }
        }
        for pixel in 0..count {
            let rho = column_density[pixel] / max_density.max(1.0e-6);
            let grey = to_byte(rho.clamp(0.0, 1.0).powf(0.45));
            density[pixel * 4] = grey;
            density[pixel * 4 + 1] = grey;
            density[pixel * 4 + 2] = grey;
            density[pixel * 4 + 3] = 255;

            let heat = column_temperature[pixel] / max_temperature.max(1.0e-6);
            // 700 K is soot, 5000 K is white hot: the same ramp the render
            // uses for temperature.
            let kelvin = 700.0 + heat.clamp(0.0, 1.0).powf(0.7) * 4300.0;
            let colour = openember_render::blackbody_color(kelvin);
            temperature[pixel * 4] = to_byte(colour[0].clamp(0.0, 1.0));
            temperature[pixel * 4 + 1] = to_byte(colour[1].clamp(0.0, 1.0));
            temperature[pixel * 4 + 2] = to_byte(colour[2].clamp(0.0, 1.0));
            temperature[pixel * 4 + 3] = 255;

            let v = column_velocity[pixel];
            let speed = column_speed[pixel];
            let smoke = (column_density[pixel] / max_density.max(1.0e-6))
                .clamp(0.0, 1.0)
                .powf(0.3);
            let t = (speed / max_speed.max(1.0e-6)).clamp(0.0, 1.0).sqrt() * smoke;
            if speed > 1.0e-6 {
                let dir = [v[0] / speed, v[1] / speed, v[2] / speed];
                velocity[pixel * 4] = to_byte((dir[0] * 0.5 + 0.5) * t);
                velocity[pixel * 4 + 1] = to_byte((dir[1] * 0.5 + 0.5) * t);
                velocity[pixel * 4 + 2] = to_byte((dir[2] * 0.5 + 0.5) * t);
            }
            velocity[pixel * 4 + 3] = 255;
        }
        Self {
            width,
            height,
            density,
            temperature,
            velocity,
            max_density,
            max_temperature,
            max_speed,
        }
    }

    /// The three pictures as egui colour images.
    pub(crate) fn images(&self) -> [egui::ColorImage; 3] {
        let size = [self.width as usize, self.height as usize];
        [
            egui::ColorImage::from_rgba_unmultiplied(size, &self.density),
            egui::ColorImage::from_rgba_unmultiplied(size, &self.temperature),
            egui::ColorImage::from_rgba_unmultiplied(size, &self.velocity),
        ]
    }
}

/// Linear 0..1 to an sRGB byte.
fn to_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8
}

/// Which channels the Preview tab shows, and their GPU textures.
pub(crate) struct PreviewState {
    /// The pictures of the last read volume, when one was read.
    pub(crate) tiles: Option<ChannelTiles>,
    /// Density texture.
    pub(crate) density_tex: Option<egui::TextureHandle>,
    /// Temperature texture.
    pub(crate) temperature_tex: Option<egui::TextureHandle>,
    /// Velocity texture.
    pub(crate) velocity_tex: Option<egui::TextureHandle>,
    /// Show the density tile.
    pub(crate) show_density: bool,
    /// Show the temperature tile.
    pub(crate) show_temperature: bool,
    /// Show the velocity tile.
    pub(crate) show_velocity: bool,
    /// Frame the tiles were built for.
    pub(crate) frame: Option<u64>,
    /// Grid edge the tiles were built for.
    pub(crate) resolution: Option<u32>,
}

impl Default for PreviewState {
    fn default() -> Self {
        Self {
            tiles: None,
            density_tex: None,
            temperature_tex: None,
            velocity_tex: None,
            show_density: true,
            show_temperature: true,
            show_velocity: true,
            frame: None,
            resolution: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume(size: usize, fill: impl Fn(usize) -> (f32, f32, [f32; 3])) -> (Volume, [u32; 3]) {
        let mut volume = Volume::default();
        for cell in 0..size * size * size {
            let (d, t, v) = fill(cell);
            volume.density.push(d);
            volume.temperature.push(t);
            volume.velocity.push(v);
        }
        (volume, [size as u32, size as u32, size as u32])
    }

    fn pixel(image: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((x + y * width) as usize) * 4;
        [image[i], image[i + 1], image[i + 2], image[i + 3]]
    }

    #[test]
    fn empty_volume_gives_black_opaque_tiles() {
        let (volume, size) = volume(2, |_| (0.0, 0.0, [0.0; 3]));
        let tiles = ChannelTiles::from_volume(&volume, size);
        assert_eq!((tiles.width, tiles.height), (2, 2));
        assert_eq!(tiles.max_density, 0.0);
        assert_eq!(tiles.max_speed, 0.0);
        assert_eq!(pixel(&tiles.density, 2, 0, 0), [0, 0, 0, 255]);
        assert_eq!(pixel(&tiles.temperature, 2, 1, 1), [0, 0, 0, 255]);
        assert_eq!(pixel(&tiles.velocity, 2, 0, 1), [0, 0, 0, 255]);
    }

    #[test]
    fn density_takes_the_maximum_along_z() {
        let (volume, size) = volume(2, |cell| {
            // The brightest cell sits at the back of column (1, 0).
            let x = cell % 2;
            let y = (cell / 2) % 2;
            let z = cell / 4;
            let d = if x == 1 && y == 0 && z == 1 {
                2.0
            } else {
                0.25
            };
            (d, 0.0, [0.0; 3])
        });
        let tiles = ChannelTiles::from_volume(&volume, size);
        assert_eq!(tiles.max_density, 2.0);
        let bright = pixel(&tiles.density, 2, 1, 0);
        let dim = pixel(&tiles.density, 2, 0, 0);
        assert_eq!(bright[0], bright[1]);
        assert_eq!(bright[1], bright[2]);
        assert!(bright[0] > dim[0], "the column with 2.0 is brighter");
    }

    #[test]
    fn temperature_uses_the_blackbody_ramp() {
        // 2x1x1: one cold cell and one hot cell.
        let vol = Volume {
            density: vec![0.0, 0.0],
            temperature: vec![0.0, 5000.0],
            velocity: vec![[0.0; 3], [0.0; 3]],
        };
        let tiles = ChannelTiles::from_volume(&vol, [2, 1, 1]);
        assert_eq!(tiles.max_temperature, 5000.0);
        assert_eq!(pixel(&tiles.temperature, 2, 0, 0), [0, 0, 0, 255]);
        let hot = pixel(&tiles.temperature, 2, 1, 0);
        assert!(hot[0] > 200 && hot[2] > 200, "5000 K is white hot: {hot:?}");
    }

    #[test]
    fn velocity_shows_direction_and_speed() {
        // +x and -x, the second twice as fast, both inside smoke.
        let vol = Volume {
            density: vec![1.0, 1.0],
            temperature: vec![0.0, 0.0],
            velocity: vec![[1.0, 0.0, 0.0], [-2.0, 0.0, 0.0]],
        };
        let tiles = ChannelTiles::from_volume(&vol, [2, 1, 1]);
        assert!((tiles.max_speed - 2.0).abs() < 1.0e-6);
        let right = pixel(&tiles.velocity, 2, 0, 0);
        let left = pixel(&tiles.velocity, 2, 1, 0);
        assert!(right[0] > 128, "a +x direction has red above half");
        assert!(left[0] < 128, "a -x direction has red below half");
        // The faster cell carries more brightness in the green/blue channels,
        // which do not depend on the sign of x.
        assert!(left[1] > right[1], "the faster cell is brighter");
        assert!(left[2] > right[2], "the faster cell is brighter");
    }

    #[test]
    fn velocity_ignores_empty_air() {
        // Two columns: smoke moving on the left, empty air with solver noise
        // on the right. The right column stays black.
        let mut volume = Volume::default();
        for z in 0..2 {
            for x in 0..2 {
                let smoke = x == 0 && z == 0;
                volume.density.push(if smoke { 1.0 } else { 0.0 });
                volume.temperature.push(0.0);
                volume.velocity.push(if smoke {
                    [1.0, 0.0, 0.0]
                } else {
                    [9.0, 0.0, 0.0]
                });
            }
        }
        let tiles = ChannelTiles::from_volume(&volume, [2, 1, 2]);
        assert!((tiles.max_speed - 1.0).abs() < 1.0e-6);
        assert!(pixel(&tiles.velocity, 2, 0, 0)[0] > 0);
        assert_eq!(pixel(&tiles.velocity, 2, 1, 0), [0, 0, 0, 255]);
    }

    #[test]
    fn short_volume_gives_an_empty_tile_set() {
        let volume = Volume::default();
        let tiles = ChannelTiles::from_volume(&volume, [4, 4, 4]);
        assert!(tiles.density.is_empty());
        assert_eq!(tiles.width, 0);
    }
}
