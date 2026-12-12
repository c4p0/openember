//! Pushes the live fields out of the collider solids.
//!
//! A solid cell keeps no flow at all. A free cell that touches a solid feels
//! the surface: the velocity that moves into the solid is reflected with
//! `bounce`, the sliding velocity loses `friction`, and with `kill_on_contact`
//! the smoke and the heat in that cell are cleared.

use crate::ColliderSolid;

use super::Dims;

/// Clears every solid cell, then applies the feel to the cells that touch one.
pub(crate) fn apply(
    density: &mut [f32],
    temperature: &mut [f32],
    fuel: &mut [f32],
    velocity: &mut [[f32; 3]],
    solids: &[ColliderSolid],
    d: &Dims,
) {
    for solid in solids {
        if solid.solid.len() < d.cells() {
            continue;
        }
        for index in solid
            .solid
            .iter()
            .enumerate()
            .filter_map(|(index, &value)| (value > 0.5).then_some(index))
        {
            velocity[index] = [0.0; 3];
            density[index] = 0.0;
            temperature[index] = 0.0;
            fuel[index] = 0.0;
        }
        feel(solid, density, temperature, fuel, velocity, d);
    }
}

/// Applies bounce, friction and kill to the free cells next to a solid.
fn feel(
    solid: &ColliderSolid,
    density: &mut [f32],
    temperature: &mut [f32],
    fuel: &mut [f32],
    velocity: &mut [[f32; 3]],
    d: &Dims,
) {
    let keep = 1.0 - solid.friction;
    for z in 0..d.nz {
        for y in 0..d.ny {
            for x in 0..d.nx {
                let cell = [x, y, z];
                let index = d.index(x, y, z);
                if solid.solid[index] > 0.5 {
                    continue;
                }
                let touching = touching_axis(solid, d, cell);
                let Some((axis, sign)) = touching else {
                    continue;
                };
                let normal = velocity[index][axis];
                if normal * sign > 0.0 {
                    velocity[index][axis] = -normal * solid.bounce;
                }
                for (other, value) in velocity[index].iter_mut().enumerate() {
                    if other != axis {
                        *value *= keep;
                    }
                }
                if solid.kill_on_contact {
                    density[index] = 0.0;
                    temperature[index] = 0.0;
                    fuel[index] = 0.0;
                }
            }
        }
    }
}

/// The axis and direction of the first solid neighbour of a free cell.
fn touching_axis(solid: &ColliderSolid, d: &Dims, cell: [usize; 3]) -> Option<(usize, f32)> {
    let steps = [
        ([1i64, 0, 0], 0usize, 1.0),
        ([-1, 0, 0], 0, -1.0),
        ([0, 1, 0], 1, 1.0),
        ([0, -1, 0], 1, -1.0),
        ([0, 0, 1], 2, 1.0),
        ([0, 0, -1], 2, -1.0),
    ];
    for (step, axis, sign) in steps {
        let next = [
            cell[0] as i64 + step[0],
            cell[1] as i64 + step[1],
            cell[2] as i64 + step[2],
        ];
        if next.iter().any(|value| *value < 0) {
            continue;
        }
        let next = [next[0] as usize, next[1] as usize, next[2] as usize];
        if next[0] >= d.nx || next[1] >= d.ny || next[2] >= d.nz {
            continue;
        }
        if solid.solid[d.index(next[0], next[1], next[2])] > 0.5 {
            return Some((axis, sign));
        }
    }
    None
}
