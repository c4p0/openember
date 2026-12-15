//! Renders the three O5 stills through the new look path.

mod raymarch;
mod volume;

use std::path::Path;

use openember_look::{
    Background, BlackbodyRamp, Bloom, Curve, Dof, Light, Look, Tonemap, grade_with_world,
};

use raymarch::{HEIGHT, WIDTH, raymarch};
use volume::build_volume;

fn write(path: &str, pixels: &[[f32; 3]]) -> Result<(), String> {
    let mut rgba = Vec::with_capacity(WIDTH * HEIGHT * 4);
    for pixel in pixels {
        for channel in pixel {
            rgba.push((channel.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
        rgba.push(255);
    }
    openember_io::write_rgba_png(Path::new(path), WIDTH as u32, HEIGHT as u32, &rgba)
        .map_err(|error| error.to_string())
}

fn look(ramp: BlackbodyRamp, tonemap: Curve, exposure: f32) -> Look {
    Look {
        ramp,
        tonemap: Tonemap {
            curve: tonemap,
            exposure,
            gamma: 2.2,
        },
        bloom: Bloom {
            strength: 0.14,
            threshold: 0.55,
        },
        dof: Dof {
            focus: 2.5,
            strength: 0.0,
        },
        background: Background::Gradient {
            top: [0.04, 0.05, 0.08],
            bottom: [0.13, 0.10, 0.08],
        },
        lights: Vec::new(),
    }
}

fn main() -> Result<(), String> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "assets/screenshots".to_string());
    std::fs::create_dir_all(&out).map_err(|error| error.to_string())?;
    let volume = build_volume("box_jet", 150)?;

    let fire = look(BlackbodyRamp::blackbody(), Curve::Aces, -0.2);
    let raw = raymarch(&volume, &fire.ramp, 2.4, &[[0.0; 3]]);
    write(
        &format!("{out}/look_fire.png"),
        &grade_with_world(WIDTH, HEIGHT, &raw.hdr, &raw.depth, &raw.world, &fire),
    )?;

    let mut smoke = look(BlackbodyRamp::smoke(), Curve::Filmic, 0.1);
    smoke.lights = vec![Light {
        position: [0.0, 0.05, 0.0],
        radius: 1.2,
        color: [1.0, 0.72, 0.42],
        strength: 2.6,
    }];
    smoke.background = Background::Flat([0.04, 0.05, 0.07]);
    let raw = raymarch(&volume, &smoke.ramp, 1.1, &[[0.0; 3]]);
    write(
        &format!("{out}/look_smoke_light.png"),
        &grade_with_world(WIDTH, HEIGHT, &raw.hdr, &raw.depth, &raw.world, &smoke),
    )?;

    // A near plume and a far one: the focus sits on the near one.
    let mut soft = look(BlackbodyRamp::blackbody(), Curve::Aces, -0.2);
    soft.dof = Dof {
        focus: 1.05,
        strength: 2.6,
    };
    let raw = raymarch(&volume, &soft.ramp, 2.4, &[[0.0; 3], [0.55, 0.0, 1.55]]);
    write(
        &format!("{out}/look_dof.png"),
        &grade_with_world(WIDTH, HEIGHT, &raw.hdr, &raw.depth, &raw.world, &soft),
    )?;
    Ok(())
}
