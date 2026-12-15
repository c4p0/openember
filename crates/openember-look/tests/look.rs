//! The look model: ramps, tone curves, bloom and focus.

use openember_look::{BlackbodyRamp, Bloom, Curve, Dof, Look, Tonemap};

fn dark(pixel: [f32; 3]) -> bool {
    pixel.iter().all(|&value| value < 0.06)
}

fn bright(pixel: [f32; 3]) -> bool {
    pixel.iter().all(|&value| value > 0.5)
}

#[test]
fn the_fire_ramp_is_dark_at_the_bottom_and_bright_at_the_top() {
    let ramp = BlackbodyRamp::fire();
    assert!(dark(ramp.sample(300.0)), "soot: {:?}", ramp.sample(300.0));
    assert!(
        bright(ramp.sample(2000.0)),
        "core: {:?}",
        ramp.sample(2000.0)
    );
    let hot = ramp.sample(2200.0);
    assert!(
        hot.iter().all(|&value| value > 0.85),
        "white yellow: {hot:?}"
    );
}

#[test]
fn the_blackbody_ramp_is_zero_below_700_k_and_has_a_hot_core() {
    let ramp = BlackbodyRamp::blackbody();
    assert_eq!(ramp.sample(300.0), [0.0; 3]);
    assert_eq!(ramp.sample(700.0), [0.0; 3]);
    let red = ramp.sample(1000.0);
    assert!(red[0] > red[1] && red[1] >= red[2], "dark red: {red:?}");
    let core = ramp.sample(5000.0);
    assert!(
        core.iter().all(|&value| value > 0.9),
        "white core: {core:?}"
    );
    assert_eq!(BlackbodyRamp::default(), ramp, "blackbody is the default");
    assert_eq!(Look::default().ramp, ramp, "the default look is blackbody");
    assert_eq!(Look::fire().ramp, ramp);
}

#[test]
fn the_smoke_ramp_is_grey_and_the_ember_ramp_stays_red() {
    let smoke = BlackbodyRamp::smoke();
    for kelvin in [300.0, 1200.0, 2200.0] {
        let color = smoke.sample(kelvin);
        assert!(
            (color[0] - color[1]).abs() < 1e-6 && (color[1] - color[2]).abs() < 1e-6,
            "grey at {kelvin}: {color:?}"
        );
    }
    let ember = BlackbodyRamp::ember();
    let top = ember.sample(2200.0);
    assert!(top[0] > top[2], "ember stays red: {top:?}");
}

#[test]
fn the_named_ramps_and_looks_exist() {
    for name in ["blackbody", "fire", "smoke", "ember"] {
        assert!(BlackbodyRamp::preset(name).is_some(), "{name}");
    }
    for name in ["fire", "smoke", "ember"] {
        assert!(Look::preset(name).is_some(), "{name}");
    }
    assert!(BlackbodyRamp::preset("plasma").is_none());
    assert!(Look::preset("plasma").is_none());
}

#[test]
fn exposure_adds_light_and_the_curves_rise() {
    let low = Tonemap {
        curve: Curve::Aces,
        exposure: 0.0,
        gamma: 2.2,
    };
    let high = Tonemap {
        exposure: 2.0,
        ..low
    };
    let value = [0.1, 0.1, 0.1];
    assert!(high.apply(value)[0] > low.apply(value)[0], "more exposure");

    for curve in [Curve::Aces, Curve::Filmic] {
        let map = Tonemap {
            curve,
            exposure: 0.0,
            gamma: 2.2,
        };
        let mut previous = 0.0;
        for step in 0..20 {
            let value = step as f32 * 0.05;
            let now = map.apply([value; 3])[0];
            assert!(now >= previous, "{curve:?} fell at {value}");
            previous = now;
        }
        assert_eq!(
            map.apply([0.0; 3]),
            [0.0, 0.0, 0.0],
            "{curve:?} keeps black"
        );
    }
}

#[test]
fn bloom_leaves_black_alone_and_spreads_a_bright_pixel() {
    let bloom = Bloom {
        strength: 0.8,
        threshold: 0.5,
    };
    let mut black = vec![[0.0f32; 3]; 16 * 16];
    bloom.apply(16, 16, &mut black);
    assert!(black.iter().all(|pixel| *pixel == [0.0; 3]), "black stayed");

    let mut frame = vec![[0.0f32; 3]; 16 * 16];
    frame[8 * 16 + 8] = [4.0, 3.0, 2.0];
    bloom.apply(16, 16, &mut frame);
    let neighbour = frame[8 * 16 + 10];
    assert!(neighbour[0] > 0.0, "light spread to {neighbour:?}");
}

#[test]
fn focus_stays_sharp_and_the_far_field_blurs() {
    let dof = Dof {
        focus: 3.0,
        strength: 1.0,
    };
    assert_eq!(dof.radius(3.0), 0.0);

    let width = 32;
    let height = 8;
    // A hard vertical edge in the middle, so a blur has something to soften.
    let mut frame: Vec<[f32; 3]> = (0..width * height)
        .map(|index| {
            if index % width < width / 2 {
                [1.0; 3]
            } else {
                [0.2; 3]
            }
        })
        .collect();
    let before = frame.clone();
    let depth: Vec<f32> = (0..width * height).map(|_| 3.0).collect();
    dof.apply(width, height, &mut frame, &depth);
    assert_eq!(frame, before, "the focus distance stays sharp");

    let far: Vec<f32> = (0..width * height).map(|_| 9.0).collect();
    dof.apply(width, height, &mut frame, &far);
    assert_ne!(frame, before, "the far field blurs");
}
