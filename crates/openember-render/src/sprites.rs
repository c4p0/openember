//! Camera-facing sprite instances for particle emitters.
//!
//! Each instance is a puff of a particle emitter: a position, a radius already
//! scaled by the size over life and the panel size scale, where it sits in its
//! life, and how bright the emitter asks it to glow.

/// One sprite to draw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpriteInstance {
    /// Centre in metres from the box centre.
    pub position: [f32; 3],
    /// Radius in metres, after the size over life and the size scale.
    pub radius: f32,
    /// Where it is in its life, 0 at birth and 1 at death.
    pub life: f32,
    /// How much of the ramp colour it adds.
    pub brightness: f32,
    /// 0 is a square puff, 1 a round one. Read from the emitter that made it.
    pub roundness: f32,
    /// 0 is a soft puff, 1 a crisp edge.
    pub sharpness: f32,
}

impl SpriteInstance {
    /// An instance, with the falloff of the emitter that made it.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        position: [f32; 3],
        radius: f32,
        life: f32,
        brightness: f32,
        roundness: f32,
        sharpness: f32,
    ) -> Self {
        Self {
            position,
            radius: radius.max(0.0),
            life: life.clamp(0.0, 1.0),
            brightness: brightness.max(0.0),
            roundness: roundness.clamp(0.0, 1.0),
            sharpness: sharpness.clamp(0.0, 1.0),
        }
    }

    /// The two `vec4`s the shader reads.
    pub fn pack(&self) -> [f32; 8] {
        [
            self.position[0],
            self.position[1],
            self.position[2],
            self.radius,
            self.life,
            self.brightness,
            self.roundness,
            self.sharpness,
        ]
    }
}

/// How bright a sprite is, from its ramp colour and the emitter brightness.
///
/// The ramp gives the hue; the brightness is the largest colour channel, so a
/// bright stop glows more than a dark one, times the emitter brightness.
pub fn ramp_brightness(rgb: [f32; 3], brightness: f32) -> f32 {
    let peak = rgb[0].max(rgb[1]).max(rgb[2]).max(0.0);
    (peak * brightness).max(0.0)
}

/// Radius of a sprite at `life`, from the emitter size, the size over life and
/// the size scale.
pub fn sprite_radius(size: f32, life: f32, params: &SpriteScale) -> f32 {
    let scale = params.size_at(life);
    (size * scale * params.size_scale.max(0.0)).max(1.0e-4)
}

/// What the sprite pass needs from an emitter: its size over life curve and the
/// panel size scale.
pub struct SpriteScale<'a> {
    /// Multiplier at 0, 1/3, 2/3 and 1 of the life.
    pub curve: &'a [f32; 4],
    /// Panel size scale.
    pub size_scale: f32,
}

impl SpriteScale<'_> {
    /// Multiplier at `life`, 0 at birth and 1 at death.
    pub fn size_at(&self, life: f32) -> f32 {
        let t = life.clamp(0.0, 1.0) * 3.0;
        let index = (t.floor() as usize).min(2);
        let f = t - index as f32;
        let a = self.curve[index];
        let b = self.curve[index + 1];
        (a + (b - a) * f).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_growing_particle_is_smaller_at_birth_than_at_death() {
        // Positive growth: every step of the curve is larger than the last.
        let curve = [0.3, 0.8, 1.4, 2.0];
        let scale = SpriteScale {
            curve: &curve,
            size_scale: 1.0,
        };
        let birth = sprite_radius(0.1, 0.0, &scale);
        let middle = sprite_radius(0.1, 0.5, &scale);
        let death = sprite_radius(0.1, 1.0, &scale);
        assert!(birth < middle, "{birth} against {middle}");
        assert!(middle < death, "{middle} against {death}");
        assert!((birth - 0.03).abs() < 1.0e-6, "{birth}");
        assert!((death - 0.2).abs() < 1.0e-6, "{death}");
    }

    #[test]
    fn the_size_scale_multiplies_the_radius() {
        let curve = [1.0; 4];
        let plain = SpriteScale {
            curve: &curve,
            size_scale: 1.0,
        };
        let twice = SpriteScale {
            curve: &curve,
            size_scale: 2.0,
        };
        assert!(
            (sprite_radius(0.1, 0.5, &twice) - 2.0 * sprite_radius(0.1, 0.5, &plain)).abs()
                < 1.0e-6
        );
    }

    #[test]
    fn the_brightness_follows_the_ramp() {
        let bright = ramp_brightness([1.0, 0.9, 0.6], 1.0);
        let dark = ramp_brightness([0.1, 0.08, 0.08], 1.0);
        assert!(bright > dark, "{bright} against {dark}");
        assert!((bright - 1.0).abs() < 1.0e-6);
        // The emitter brightness scales it, and zero asks for nothing.
        assert!((ramp_brightness([1.0, 0.9, 0.6], 0.5) - 0.5).abs() < 1.0e-6);
        assert_eq!(ramp_brightness([1.0, 0.9, 0.6], 0.0), 0.0);
        assert_eq!(ramp_brightness([-1.0, -1.0, -1.0], 1.0), 0.0);
    }
}
