//! Volume masks: a multiplier for one channel inside a shape.
//!
//! Masks can be chained, so a mask may be limited by the mask linked into it.
//! A chain always appears upstream first in the compiled list, and
//! [`mask_factor`] walks the chain from a mask down to its first parent.

use openember_core::Grid;

use crate::params::{MaskChannel, ShapeParams};
use crate::sample::{EmitterFields, weight};

/// One compiled mask and its place in a chain.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledMask {
    /// Channel this mask multiplies.
    pub channel: MaskChannel,
    /// Shape the mask covers, in metres from the box centre.
    pub shape: ShapeParams,
    /// Multiplier inside the shape.
    pub strength: f32,
    /// Multiply outside the shape instead.
    pub invert: bool,
    /// Index of the mask linked into this one, if any.
    pub upstream: Option<usize>,
}

/// Product of one mask and every mask upstream of it, at `point`.
pub fn mask_factor(masks: &[CompiledMask], index: usize, point: [f32; 3]) -> f32 {
    let mut product = 1.0;
    let mut current = Some(index);
    for _ in 0..masks.len() {
        let Some(mask) = current.and_then(|i| masks.get(i)) else {
            break;
        };
        product *= single(mask, point);
        current = mask.upstream;
    }
    product
}

/// Product of every mask chain in one list, at `point`.
///
/// This is the multiplier an emitter's own masks give its injection: two masks
/// on the same emitter multiply, the same way two masks on the Simulation do.
pub fn combined_mask_factor(masks: &[CompiledMask], point: [f32; 3]) -> f32 {
    chain_heads(masks)
        .into_iter()
        .map(|index| mask_factor(masks, index, point))
        .product()
}

/// Multiplier of one mask alone.
fn single(mask: &CompiledMask, point: [f32; 3]) -> f32 {
    let w = weight(&mask.shape, point).clamp(0.0, 1.0);
    let inside = if mask.invert { 1.0 - w } else { w };
    1.0 + (mask.strength - 1.0) * inside
}

/// Multiplies the density or temperature of `fields` for every mask chain.
///
/// Only the last mask of a chain applies, so a chain multiplies once, into the
/// channel of the mask at its end. A mask on the force channel changes no
/// field; the app scales the force strength with [`force_scale`].
pub fn apply_masks(fields: &mut EmitterFields, grid: Grid, masks: &[CompiledMask]) {
    if masks.is_empty() || fields.size.contains(&0) {
        return;
    }
    let heads = chain_heads(masks);
    let half = [
        grid.size[0] as f32 * 0.5,
        grid.size[1] as f32 * 0.5,
        grid.size[2] as f32 * 0.5,
    ];
    for z in 0..fields.size[2] {
        for y in 0..fields.size[1] {
            for x in 0..fields.size[0] {
                let world = [
                    (fields.min[0] + x) as f32 + 0.5 - half[0],
                    (fields.min[1] + y) as f32 + 0.5 - half[1],
                    (fields.min[2] + z) as f32 + 0.5 - half[2],
                ];
                let point = [
                    world[0] * grid.cell_size,
                    world[1] * grid.cell_size,
                    world[2] * grid.cell_size,
                ];
                let offset = x as usize
                    + fields.size[0] as usize * (y as usize + fields.size[1] as usize * z as usize);
                for &index in &heads {
                    let mask = &masks[index];
                    let factor = mask_factor(masks, index, point);
                    match mask.channel {
                        MaskChannel::Density => fields.density[offset] *= factor,
                        MaskChannel::Heat => fields.temperature[offset] *= factor,
                        MaskChannel::Both => {
                            fields.density[offset] *= factor;
                            fields.temperature[offset] *= factor;
                        }
                        MaskChannel::Velocity => {
                            for channel in &mut fields.velocity[offset] {
                                *channel *= factor;
                            }
                        }
                        MaskChannel::Force => {}
                    }
                }
            }
        }
    }
}

/// One per-cell mask over the whole grid, for the solver's mask pass.
#[derive(Clone, Debug, PartialEq)]
pub struct MaskGrid {
    /// Multiplier per cell, row-major with x fastest, 0 to 1.
    pub factor: Vec<f32>,
    /// Channels it multiplies: 1 density, 2 temperature, 4/8/16 velocity x/y/z.
    pub channels: u32,
}

/// One factor field per mask chain, over the whole grid.
///
/// Only the last mask of a chain applies, so a chain multiplies once, into the
/// channel of the mask at its end. The app hands these to
/// `GpuSolver::apply_masks` once per frame, so a mask acts on the solved fields
/// and not only on the injected ones.
pub fn mask_fields(grid: Grid, masks: &[CompiledMask]) -> Vec<MaskGrid> {
    let cells = grid.size[0] as usize * grid.size[1] as usize * grid.size[2] as usize;
    if masks.is_empty() || cells == 0 {
        return Vec::new();
    }
    let half = [
        grid.size[0] as f32 * 0.5,
        grid.size[1] as f32 * 0.5,
        grid.size[2] as f32 * 0.5,
    ];
    chain_heads(masks)
        .into_iter()
        .map(|index| {
            let mask = &masks[index];
            let channels = match mask.channel {
                MaskChannel::Density => 1,
                MaskChannel::Heat => 2,
                MaskChannel::Both => 3,
                MaskChannel::Velocity => 4 | 8 | 16,
                MaskChannel::Force => 0,
            };
            let mut factor = vec![1.0; cells];
            for z in 0..grid.size[2] as usize {
                for y in 0..grid.size[1] as usize {
                    for x in 0..grid.size[0] as usize {
                        let point = [
                            (x as f32 + 0.5 - half[0]) * grid.cell_size,
                            (y as f32 + 0.5 - half[1]) * grid.cell_size,
                            (z as f32 + 0.5 - half[2]) * grid.cell_size,
                        ];
                        factor[x + grid.size[0] as usize * (y + grid.size[1] as usize * z)] =
                            mask_factor(masks, index, point).clamp(0.0, 1.0);
                    }
                }
            }
            MaskGrid { factor, channels }
        })
        .collect()
}

/// Product of every force-channel mask, for the app to scale force strengths.
pub fn force_scale(masks: &[CompiledMask]) -> f32 {
    let mut product = 1.0;
    for &index in &chain_heads(masks) {
        if masks[index].channel == MaskChannel::Force {
            product *= mask_factor(masks, index, masks[index].shape.position);
        }
    }
    product
}

/// Indexes of the masks that no other mask links into.
fn chain_heads(masks: &[CompiledMask]) -> Vec<usize> {
    let mut used = vec![false; masks.len()];
    for mask in masks {
        if let Some(upstream) = mask.upstream.filter(|&index| index < used.len()) {
            used[upstream] = true;
        }
    }
    (0..masks.len()).filter(|&i| !used[i]).collect()
}
