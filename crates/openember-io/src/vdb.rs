//! A small OpenVDB writer for two float grids.
//!
//! The file is version 224, uses the 5-4-3 tree and writes 32-bit floats with no
//! compression. Only the root, one 32^3 node, one 16^3 node and 8^3 leaves are
//! written, so grids up to 128^3 fit. Values are stored in the VDB leaf order
//! `z + 8 * y + 64 * x`; the input is in the simulation's x-major order.

use std::fs;
use std::path::Path;

use openember_core::{Grid, Volume};

use crate::ExportError;

/// Magic bytes of a VDB file.
const MAGIC: [u8; 8] = [0x20, 0x42, 0x44, 0x56, 0, 0, 0, 0];
/// File format version this writer produces.
const FILE_VERSION: u32 = 224;
/// Simulated library version.
const LIBRARY_VERSION: (u32, u32) = (11, 0);
/// A fixed UUID. It is only an identity tag; readers accept it.
const UUID: &str = "00000000-0000-4000-8000-000000000000";
/// Node value byte that means "no compression, no mask".
const NO_COMPRESSION: u8 = 6;
/// Largest grid this one-node writer supports.
const MAX_SIZE: u32 = 128;

/// Writes density and temperature to `path` with a zero background.
pub fn write_vdb(path: &Path, grid: &Grid, volume: &Volume) -> Result<(), ExportError> {
    write_vdb_with_background(path, grid, volume, 0.0)
}

/// Writes density and temperature with a chosen background value.
///
/// A volume that equals `background` everywhere has no leaves. The file then
/// stores only the background, not a block of zeros.
pub fn write_vdb_with_background(
    path: &Path,
    grid: &Grid,
    volume: &Volume,
    background: f32,
) -> Result<(), ExportError> {
    let bytes = encode_vdb(grid, volume, background)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|source| ExportError::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, &bytes).map_err(|source| ExportError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Encodes a VDB file in memory. The tests use this to parse it back.
pub fn encode_vdb(grid: &Grid, volume: &Volume, background: f32) -> Result<Vec<u8>, ExportError> {
    validate(grid, volume)?;
    if grid.size.iter().any(|&n| n > MAX_SIZE) {
        return Err(ExportError::GridTooLarge { size: grid.size });
    }
    let mut out = Bytes::default();
    out.raw(&MAGIC);
    out.u32(FILE_VERSION);
    out.u32(LIBRARY_VERSION.0);
    out.u32(LIBRARY_VERSION.1);
    out.u8(0); // no grid offsets
    out.raw(UUID.as_bytes());
    out.u32(0); // file metadata entries
    out.u32(2); // grid count
    write_grid(&mut out, "density", grid, &volume.density, background)?;
    write_grid(
        &mut out,
        "temperature",
        grid,
        &volume.temperature,
        background,
    )?;
    Ok(out.bytes)
}

fn validate(grid: &Grid, volume: &Volume) -> Result<(), ExportError> {
    if grid.size.contains(&0) {
        return Err(ExportError::EmptyGrid { size: grid.size });
    }
    let expected = grid.cell_count();
    for found in [
        volume.density.len(),
        volume.temperature.len(),
        volume.velocity.len(),
    ] {
        if found != expected {
            return Err(ExportError::DimensionMismatch { expected, found });
        }
    }
    Ok(())
}

fn write_grid(
    out: &mut Bytes,
    name: &str,
    grid: &Grid,
    values: &[f32],
    background: f32,
) -> Result<(), ExportError> {
    let [nx, ny, nz] = grid.size;
    out.name(name);
    out.name("Tree_float_5_4_3");
    out.name(""); // no instance parent
    let descriptor_start = out.bytes.len() as u64 + 24;
    out.u64(descriptor_start);
    out.u64(0);
    out.u64(0);
    out.u32(0); // no compression
    write_metadata(out, name, grid);
    write_transform(out, grid.cell_size);

    // Leaves that hold at least one value different from the background.
    let mut leaves = Vec::new();
    let leaf_span = MAX_SIZE / 8;
    for lx in 0..leaf_span {
        for ly in 0..leaf_span {
            for lz in 0..leaf_span {
                if leaf_has_data(grid.size, values, background, [lx, ly, lz]) {
                    leaves.push((lx, ly, lz));
                }
            }
        }
    }

    // Root node.
    out.u32(1);
    out.f32(background);
    out.u32(0); // no root tiles
    out.u32(u32::from(!leaves.is_empty()));
    if leaves.is_empty() {
        return Ok(());
    }

    // One 32^3 node at the origin, with one 16^3 child.
    out.i32(0);
    out.i32(0);
    out.i32(0);
    let mut mask5 = [0u64; 512];
    mask5[0] = 1;
    for word in mask5 {
        out.u64(word);
    }
    for _ in 0..512 {
        out.u64(0);
    }
    out.u8(NO_COMPRESSION);
    for _ in 0..32768 {
        out.f32(0.0);
    }

    // The 16^3 node holds every leaf of the grid.
    let mut mask4 = [0u64; 64];
    for &(lx, ly, lz) in &leaves {
        let bit = lz + ly * 16 + lx * 256;
        mask4[(bit / 64) as usize] |= 1u64 << (bit % 64);
    }
    for word in mask4 {
        out.u64(word);
    }
    for _ in 0..64 {
        out.u64(0);
    }
    out.u8(NO_COMPRESSION);
    for _ in 0..4096 {
        out.f32(0.0);
    }

    // Leaf topology. Every voxel in a present leaf is active.
    for _ in &leaves {
        for _ in 0..8 {
            out.u64(u64::MAX);
        }
    }

    // Leaf values, in the same order as the topology.
    let mut leaf = [background; 512];
    for &(lx, ly, lz) in &leaves {
        leaf.fill(background);
        for i in 0..8 {
            for j in 0..8 {
                for k in 0..8 {
                    let x = lx * 8 + i;
                    let y = ly * 8 + j;
                    let z = lz * 8 + k;
                    if x < nx && y < ny && z < nz {
                        leaf[(k + 8 * j + 64 * i) as usize] =
                            values[(x + nx * (y + ny * z)) as usize];
                    }
                }
            }
        }
        for _ in 0..8 {
            out.u64(u64::MAX);
        }
        out.u8(NO_COMPRESSION);
        for value in leaf {
            out.f32(value);
        }
    }
    Ok(())
}

fn leaf_has_data(size: [u32; 3], values: &[f32], background: f32, leaf: [u32; 3]) -> bool {
    let [nx, ny, nz] = size;
    let [lx, ly, lz] = leaf;
    for i in 0..8 {
        for j in 0..8 {
            for k in 0..8 {
                let x = lx * 8 + i;
                let y = ly * 8 + j;
                let z = lz * 8 + k;
                if x >= nx || y >= ny || z >= nz {
                    continue;
                }
                let value = values[(x + nx * (y + ny * z)) as usize];
                if value != background {
                    return true;
                }
            }
        }
    }
    false
}

fn write_metadata(out: &mut Bytes, name: &str, grid: &Grid) {
    let [nx, ny, nz] = grid.size;
    let cell = grid.cell_size;
    out.u32(8);
    out.meta_string("name", name);
    out.meta_string("class", "fog volume");
    out.meta_string("file_compression", "none");
    out.meta_bool("is_saved_as_half_float", false);
    out.meta_vec3i("file_bbox_min", [0, 0, 0]);
    out.meta_vec3i(
        "file_bbox_max",
        [nx as i32 - 1, ny as i32 - 1, nz as i32 - 1],
    );
    out.meta_vec3s("world_bbox_min", [-0.5 * cell; 3]);
    out.meta_vec3s(
        "world_bbox_max",
        [
            (nx as f32 - 0.5) * cell,
            (ny as f32 - 0.5) * cell,
            (nz as f32 - 0.5) * cell,
        ],
    );
}

fn write_transform(out: &mut Bytes, cell: f32) {
    out.name("AffineMap");
    let s = cell as f64;
    for value in [
        s, 0.0, 0.0, 0.0, 0.0, s, 0.0, 0.0, 0.0, 0.0, s, 0.0, 0.0, 0.0, 0.0, 1.0,
    ] {
        out.f64(value);
    }
}

#[derive(Default)]
struct Bytes {
    bytes: Vec<u8>,
}

impl Bytes {
    fn raw(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    fn u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    fn u32(&mut self, value: u32) {
        self.raw(&value.to_le_bytes());
    }

    fn i32(&mut self, value: i32) {
        self.raw(&value.to_le_bytes());
    }

    fn u64(&mut self, value: u64) {
        self.raw(&value.to_le_bytes());
    }

    fn f32(&mut self, value: f32) {
        self.raw(&value.to_le_bytes());
    }

    fn f64(&mut self, value: f64) {
        self.raw(&value.to_le_bytes());
    }

    fn name(&mut self, value: &str) {
        self.u32(value.len() as u32);
        self.raw(value.as_bytes());
    }

    fn meta_string(&mut self, name: &str, value: &str) {
        self.name(name);
        self.name("string");
        self.name(value);
    }

    fn meta_bool(&mut self, name: &str, value: bool) {
        self.name(name);
        self.name("bool");
        self.u32(1);
        self.u8(u8::from(value));
    }

    fn meta_vec3i(&mut self, name: &str, value: [i32; 3]) {
        self.name(name);
        self.name("vec3i");
        self.u32(12);
        for item in value {
            self.i32(item);
        }
    }

    fn meta_vec3s(&mut self, name: &str, value: [f32; 3]) {
        self.name(name);
        self.name("vec3s");
        self.u32(12);
        for item in value {
            self.f32(item);
        }
    }
}

/// A VDB exporter for the frozen [`openember_core::Exporter`] trait.
#[derive(Debug, Default, Clone, Copy)]
pub struct VdbExporter;

impl openember_core::Exporter for VdbExporter {
    fn write(
        &self,
        volume: &Volume,
        grid: &Grid,
        path: &Path,
    ) -> Result<(), openember_core::IoError> {
        write_vdb(path, grid, volume).map_err(|error| openember_core::IoError::Write {
            path: path.to_path_buf(),
            source: std::io::Error::other(error.to_string()),
        })
    }
}
