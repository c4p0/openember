//! The VDB encoder bytes must not change across solver or readback refactors.
//!
//! The input volume is analytic on purpose: this test guards the export path
//! itself, so it must not fail when a solver iteration order changes. Solver
//! results are covered by the GPU/CPU parity tests.

use openember_core::{Grid, Volume};
use openember_io::encode_vdb;

const FIXTURE: &[u8] = include_bytes!("data/plume32.vdb");

/// Writes the current bytes over the fixture. Run it once when the field or
/// the encoder changes on purpose: `cargo test -p openember-io --test vdb_bytes
/// write_the_fixture -- --ignored`.
#[test]
#[ignore]
fn write_the_fixture() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.16 / 32.0,
    };
    let volume = fixed_volume(grid);
    let bytes = encode_vdb(&grid, &volume, 0.0).expect("encode");
    std::fs::write("tests/data/plume32.vdb", &bytes).expect("write the fixture");
}

#[test]
fn vdb_bytes_match_the_pre_6c_fixture() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.16 / 32.0,
    };
    let volume = fixed_volume(grid);
    let bytes = encode_vdb(&grid, &volume, 0.0).expect("encode");
    if bytes != FIXTURE {
        let first = bytes
            .iter()
            .zip(FIXTURE)
            .position(|(found, expected)| found != expected);
        panic!(
            "VDB bytes changed: new {} bytes, fixture {} bytes, first differing byte {:?}",
            bytes.len(),
            FIXTURE.len(),
            first
        );
    }
}

/// A deterministic 32³ field with both smooth and sharp edges.
fn fixed_volume(grid: Grid) -> Volume {
    let [nx, ny, nz] = grid.size;
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let i = (x + nx * (y + ny * z)) as usize;
                let fx = x as f32 / nx as f32;
                let fy = y as f32 / ny as f32;
                let fz = z as f32 / nz as f32;
                let plume =
                    (1.0 - ((fx - 0.5).powi(2) + (fz - 0.5).powi(2)).sqrt() * 6.0).max(0.0) * fy;
                // No sine or cosine here: a transcendant call is allowed to
                // differ in the last bit between the Windows and the Linux C
                // library, and then the encoded bytes differ too. A sawtooth
                // and a step give the same smooth and sharp edges with exact
                // arithmetic, so the fixture holds on every platform.
                let wave = (fx * 11.0).fract() * 0.5 - 0.25;
                let step = if (fx - 0.2).abs() < 0.03 && fy > 0.4 {
                    1.0
                } else {
                    0.0
                };
                volume.density[i] = plume * 2.0 + wave * 0.25 + step;
                volume.temperature[i] = plume * 5.0 + wave * 0.5;
            }
        }
    }
    volume
}
