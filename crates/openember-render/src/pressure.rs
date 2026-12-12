//! The divergence of a velocity field, and the scale of a pressure field.
//!
//! The pressure pass no longer uses [`divergence`]: it reads the pressure the
//! projection solve leaves behind (see `CpuSolver::pressure` and
//! `GpuSolver::pressure`). The divergence stays here as the source term the
//! solve starts from, and as the reference a test can compare the pressure
//! against.

use openember_core::{Grid, Volume};

/// `-div(v)` over the grid, x-major like the volume.
pub fn divergence(volume: &Volume, grid: Grid) -> Vec<f32> {
    let [nx, ny, nz] = grid.size;
    let (nx, ny, nz) = (nx as usize, ny as usize, nz as usize);
    let mut out = vec![0.0f32; volume.velocity.len()];
    if nx < 2 || ny < 2 || nz < 2 || volume.velocity.len() < nx * ny * nz {
        return out;
    }
    let index = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let xm = index(x.saturating_sub(1), y, z);
                let xp = index((x + 1).min(nx - 1), y, z);
                let ym = index(x, y.saturating_sub(1), z);
                let yp = index(x, (y + 1).min(ny - 1), z);
                let zm = index(x, y, z.saturating_sub(1));
                let zp = index(x, y, (z + 1).min(nz - 1));
                let dx = volume.velocity[xp][0] - volume.velocity[xm][0];
                let dy = volume.velocity[yp][1] - volume.velocity[ym][1];
                let dz = volume.velocity[zp][2] - volume.velocity[zm][2];
                out[index(x, y, z)] = -(dx + dy + dz) * 0.5;
            }
        }
    }
    out
}

/// A scale that keeps the pressure pass in range: the largest absolute value.
pub fn pressure_scale(pressure: &[f32]) -> f32 {
    pressure
        .iter()
        .fold(0.0f32, |peak, value| peak.max(value.abs()))
        .max(1.0e-4)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            size: [4, 4, 4],
            cell_size: 0.1,
        }
    }

    fn volume(velocity: [f32; 3]) -> Volume {
        Volume {
            density: vec![0.0; 64],
            temperature: vec![0.0; 64],
            velocity: vec![velocity; 64],
        }
    }

    #[test]
    fn a_uniform_flow_has_no_divergence() {
        let field = divergence(&volume([1.0, -2.0, 0.5]), grid());
        assert!(field.iter().all(|value| value.abs() < 1.0e-6));
        assert!((pressure_scale(&field) - 1.0e-4).abs() < 1.0e-9);
    }

    #[test]
    fn a_spreading_flow_diverges_outward() {
        let mut flow = volume([0.0; 3]);
        for z in 0..4 {
            for y in 0..4 {
                for x in 0..4 {
                    let i = (z * 4 + y) * 4 + x;
                    flow.velocity[i] = [x as f32 / 3.0, y as f32 / 3.0, z as f32 / 3.0];
                }
            }
        }
        let field = divergence(&flow, grid());
        let centre = field[(2 * 4 + 2) * 4 + 2];
        assert!(centre < 0.0, "a spreading flow pulls in: {centre}");
        assert!(pressure_scale(&field) > 0.2);
    }
}
