//! Lights, the background, the saved look and the grade.

use openember_look::{Background, BlackbodyRamp, Bloom, Light, Look, clamp_lights, glow, grade};

#[test]
fn lights_clamp_at_eight_and_fall_off() {
    let lights: Vec<Light> = (0..9)
        .map(|index| Light {
            position: [index as f32, 0.0, 0.0],
            ..Light::default()
        })
        .collect();
    assert_eq!(clamp_lights(&lights).len(), 8);

    let one = [Light {
        position: [0.0; 3],
        radius: 1.0,
        color: [1.0; 3],
        strength: 1.0,
    }];
    assert_eq!(glow(&one, [2.0, 0.0, 0.0]), [0.0; 3], "beyond the radius");
    let near = glow(&one, [0.1, 0.0, 0.0])[0];
    let far = glow(&one, [0.8, 0.0, 0.0])[0];
    assert!(near > 0.0, "lit inside");
    assert!(near > far, "stronger nearer: {near} vs {far}");
}

#[test]
fn the_background_is_flat_or_a_gradient() {
    let flat = Background::Flat([0.2, 0.3, 0.4]);
    assert_eq!(flat.color(0.0), [0.2, 0.3, 0.4]);
    assert_eq!(flat.color(1.0), [0.2, 0.3, 0.4]);

    let gradient = Background::Gradient {
        top: [0.0, 0.0, 1.0],
        bottom: [1.0, 0.0, 0.0],
    };
    assert_eq!(gradient.color(0.0), [1.0, 0.0, 0.0]);
    assert_eq!(gradient.color(1.0), [0.0, 0.0, 1.0]);
}

#[test]
fn the_look_round_trips_through_json() {
    let look = Look::preset("smoke").expect("smoke look");
    let text = serde_json::to_string(&look).expect("serialise");
    let back: Look = serde_json::from_str(&text).expect("deserialise");
    assert_eq!(look, back);
    assert_eq!(look.ramp, BlackbodyRamp::smoke());
}

#[test]
fn an_empty_frame_shows_the_background() {
    let look = Look {
        ramp: BlackbodyRamp::fire(),
        background: Background::Gradient {
            top: [0.5, 0.5, 0.5],
            bottom: [0.1, 0.1, 0.1],
        },
        ..Look::default()
    };
    let width = 4;
    let height = 4;
    let hdr = vec![[0.0f32; 3]; width * height];
    let depth = vec![3.0f32; width * height];
    let frame = grade(width, height, &hdr, &depth, &look);
    let top = frame[0];
    let bottom = frame[(height - 1) * width];
    assert!(top[0] > bottom[0], "gradient runs top to bottom");
    assert!(top[0] > 0.2, "the background is not black: {top:?}");
}

#[test]
fn a_bright_pixel_spreads_with_bloom_on() {
    let look = Look {
        background: Background::Flat([0.0; 3]),
        bloom: Bloom {
            strength: 1.0,
            threshold: 0.5,
        },
        ..Look::default()
    };
    let width = 16;
    let height = 16;
    let mut hdr = vec![[0.0f32; 3]; width * height];
    hdr[8 * width + 8] = [8.0, 8.0, 8.0];
    let depth = vec![3.0f32; width * height];
    let frame = grade(width, height, &hdr, &depth, &look);
    assert!(frame[8 * width + 10][0] > frame[width + 1][0], "glow");
    assert!(frame[8 * width + 10][0] > 0.0, "glow is visible");
}
