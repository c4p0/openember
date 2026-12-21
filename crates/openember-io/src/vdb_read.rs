//! Reads density and temperature out of an OpenVDB file.
//!
//! The decoder is built on `OpenVDB-rs`, a pure-Rust OpenVDB library. It
//! accepts the files this crate writes and other OpenVDB files in the formats
//! that library reads (file versions 220 to 225, 5-4-3 float trees, none, zip,
//! active-mask and Blosc compression, and linear transforms). The sparse tree
//! is made dense inside the grid's bounding box so the rest of OpenEmber can
//! use it as a [`Volume`].
//!
//! Only 32-bit float grids named `density` and `temperature` are loaded. A
//! density grid is required; a temperature grid is used when present and
//! otherwise left at zero. Other grids are listed in [`VdbVolume::other_grids`]
//! and not decoded.

use std::io::Cursor;
use std::path::Path;

use OpenVDB_rs::grid::AnyGrid;
use OpenVDB_rs::math::CoordBBox;
use OpenVDB_rs::metadata::MetaValue;
use openember_core::{Grid, Volume};

use crate::ExportError;

/// Largest side of a dense grid this reader will materialize.
const MAX_AXIS: i64 = 256;
/// Largest number of cells this reader will materialize.
const MAX_CELLS: i64 = 256 * 256 * 256;

/// Metadata of one loaded float grid.
#[derive(Clone, Debug, PartialEq)]
pub struct VdbGridInfo {
    /// Grid name from the file (`density` or `temperature`).
    pub name: String,
    /// OpenVDB grid class, for example `fog volume`.
    pub grid_class: String,
    /// OpenVDB grid type, for example `Tree_float_5_4_3`.
    pub grid_type: String,
    /// Number of active voxels the tree holds.
    pub active_voxels: u64,
    /// Background value outside the active voxels.
    pub background: f32,
    /// First grid index that was materialized.
    pub bbox_min: [i32; 3],
    /// Last grid index that was materialized.
    pub bbox_max: [i32; 3],
}

/// A volume decoded from an OpenVDB file.
#[derive(Clone, Debug)]
pub struct VdbVolume {
    /// Grid shape and cell size.
    pub grid: Grid,
    /// Dense density, temperature (zero when no temperature grid exists) and
    /// zero velocity.
    pub volume: Volume,
    /// Metadata of the density grid.
    pub density: VdbGridInfo,
    /// Metadata of the temperature grid, when the file has one.
    pub temperature: Option<VdbGridInfo>,
    /// Names of grids in the file that were not decoded.
    pub other_grids: Vec<String>,
}

/// Reads an OpenVDB file from disk and materializes its density and
/// temperature grids.
pub fn read_vdb(path: &Path) -> Result<VdbVolume, ExportError> {
    let bytes = std::fs::read(path).map_err(|source| ExportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    decode_vdb(&bytes).map_err(|error| match error {
        ExportError::VdbDecode { message } => ExportError::VdbRead {
            path: path.to_path_buf(),
            message,
        },
        other => other,
    })
}

/// Decodes OpenVDB bytes and materializes their density and temperature grids.
pub fn decode_vdb(bytes: &[u8]) -> Result<VdbVolume, ExportError> {
    let (_, grids) = OpenVDB_rs::io::read_stream(Cursor::new(bytes)).map_err(|error| {
        ExportError::VdbDecode {
            message: error.to_string(),
        }
    })?;
    decode_grids(&grids)
}

fn decode_grids(grids: &[AnyGrid]) -> Result<VdbVolume, ExportError> {
    let mut density: Option<(Vec<f32>, VdbGridInfo, Grid)> = None;
    let mut temperature: Option<(Vec<f32>, VdbGridInfo)> = None;
    let mut other_grids = Vec::new();
    for grid in grids {
        let name = grid.name().to_string();
        match name.as_str() {
            "density" if density.is_none() => {
                let (values, info, grid_dims) = extract(grid)?;
                density = Some((values, info, grid_dims));
            }
            "temperature" if temperature.is_none() => {
                let (values, info, _) = extract(grid)?;
                temperature = Some((values, info));
            }
            _ => other_grids.push(name),
        }
    }
    let Some((density_values, density_info, grid)) = density else {
        return Err(ExportError::VdbUnsupported {
            message: "no float grid named \"density\" was found; OpenEmber reads float density and temperature grids".to_string(),
        });
    };
    let cells = grid.cell_count();
    let (temperature_values, temperature_info) = match temperature {
        Some((values, info)) => {
            if values.len() != cells {
                return Err(ExportError::VdbUnsupported {
                    message: format!(
                        "temperature grid has {} cells but density has {cells}; both grids must have the same extent",
                        values.len()
                    ),
                });
            }
            (values, Some(info))
        }
        None => (vec![0.0; cells], None),
    };
    let volume = Volume {
        density: density_values,
        temperature: temperature_values,
        velocity: vec![[0.0; 3]; cells],
    };
    Ok(VdbVolume {
        grid,
        volume,
        density: density_info,
        temperature: temperature_info,
        other_grids,
    })
}

/// Turns one float grid into a dense array at its bounding box.
fn extract(grid: &AnyGrid) -> Result<(Vec<f32>, VdbGridInfo, Grid), ExportError> {
    let name = grid.name().to_string();
    let AnyGrid::Float(float_grid) = grid else {
        return Err(ExportError::VdbUnsupported {
            message: format!(
                "grid \"{name}\" is {}, not a 32-bit float grid",
                grid.grid_type()
            ),
        });
    };
    let tree = float_grid.tree();
    let background = *tree.background();
    let bbox = grid_bounds(grid, float_grid);
    let (min, max) = (bbox.min.0, bbox.max.0);
    let mut size = [0u32; 3];
    for axis in 0..3 {
        let span = i64::from(max[axis]) - i64::from(min[axis]) + 1;
        if span <= 0 || span > MAX_AXIS {
            return Err(ExportError::VdbUnsupported {
                message: format!(
                    "grid \"{name}\" has an extent of {span} cells along axis {axis}; this reader materializes grids up to {MAX_AXIS} cells along one axis"
                ),
            });
        }
        size[axis] = span as u32;
    }
    let cells = i64::from(size[0]) * i64::from(size[1]) * i64::from(size[2]);
    if cells > MAX_CELLS {
        return Err(ExportError::VdbUnsupported {
            message: format!(
                "grid \"{name}\" would need {cells} cells; this reader materializes up to {MAX_CELLS} cells"
            ),
        });
    }
    let voxel = float_grid.transform().voxel_size();
    let [vx, vy, vz] = [voxel[0], voxel[1], voxel[2]];
    let tolerance = 1.0e-4 * vx.abs().max(vy.abs()).max(vz.abs()).max(1.0e-12);
    if !vx.is_finite() || vx <= 0.0 || (vy - vx).abs() > tolerance || (vz - vx).abs() > tolerance {
        return Err(ExportError::VdbUnsupported {
            message: format!(
                "grid \"{name}\" has a non-uniform or non-positive transform (voxel size {vx}, {vy}, {vz}); OpenEmber needs a uniform positive scale"
            ),
        });
    }
    let cell_size = vx as f32;
    let mut values = vec![background; cells as usize];
    let [nx, ny, nz] = [size[0] as i32, size[1] as i32, size[2] as i32];
    for item in tree.iter_values_on() {
        let low = item.bbox.min.0;
        let high = item.bbox.max.0;
        for z in low[2].max(min[2])..=high[2].min(max[2]) {
            for y in low[1].max(min[1])..=high[1].min(max[1]) {
                for x in low[0].max(min[0])..=high[0].min(max[0]) {
                    let local = [
                        (x - min[0]).clamp(0, nx - 1),
                        (y - min[1]).clamp(0, ny - 1),
                        (z - min[2]).clamp(0, nz - 1),
                    ];
                    let index = (local[0] + nx * (local[1] + ny * local[2])) as usize;
                    values[index] = item.value;
                }
            }
        }
    }
    if !values.iter().all(|value| value.is_finite()) {
        return Err(ExportError::VdbUnsupported {
            message: format!("grid \"{name}\" holds a value that is not a finite number"),
        });
    }
    let info = VdbGridInfo {
        name,
        grid_class: grid.grid_class().as_str().to_string(),
        grid_type: grid.grid_type(),
        active_voxels: grid.active_voxel_count(),
        background,
        bbox_min: min,
        bbox_max: max,
    };
    let shape = Grid {
        size: [size[0], size[1], size[2]],
        cell_size,
    };
    Ok((values, info, shape))
}

/// The box the grid is materialized in: the file's saved bounding box when it
/// has one, else the box of active voxels.
fn grid_bounds(grid: &AnyGrid, float_grid: &OpenVDB_rs::grid::FloatGrid) -> CoordBBox {
    let metadata = grid.metadata();
    let saved = |key: &str| {
        metadata
            .get(key)
            .and_then(MetaValue::as_vec3i)
            .map(|value| value.0)
    };
    if let (Some(min), Some(max)) = (saved("file_bbox_min"), saved("file_bbox_max"))
        && min.iter().zip(max).all(|(low, high)| low <= &high)
    {
        return CoordBBox::new(
            OpenVDB_rs::math::Coord::new(min[0], min[1], min[2]),
            OpenVDB_rs::math::Coord::new(max[0], max[1], max[2]),
        );
    }
    float_grid.tree().eval_active_voxel_bbox()
}
