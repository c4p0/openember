//! An independent reader for the VDB files this crate writes.
//!
//! The test parses the bytes directly. It does not call the writer's helpers,
//! so a shared mistake cannot hide. It checks the header, grid metadata, the
//! index-to-world transform, node layout, compression bytes, active values and
//! value range, then requires the file to end exactly after the last grid.

use std::collections::BTreeMap;
use std::path::Path;

use openember_core::{Grid, Volume};
use openember_io::{encode_vdb, write_vdb_with_background};

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Text(String),
    Bool(bool),
    Vec3i([i32; 3]),
    Vec3s([f32; 3]),
}

#[derive(Debug)]
struct ParsedGrid {
    name: String,
    kind: String,
    metadata: BTreeMap<String, Value>,
    transform: [f64; 16],
    background: f32,
    leaves: usize,
    active: u64,
    min: f32,
    max: f32,
    sample: Option<f32>,
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn take(&mut self, len: usize) -> &'a [u8] {
        assert!(self.pos + len <= self.bytes.len(), "read past end of file");
        let slice = &self.bytes[self.pos..self.pos + len];
        self.pos += len;
        slice
    }

    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }

    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().expect("four bytes"))
    }

    fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.take(4).try_into().expect("four bytes"))
    }

    fn u64(&mut self) -> u64 {
        u64::from_le_bytes(self.take(8).try_into().expect("eight bytes"))
    }

    fn f32(&mut self) -> f32 {
        f32::from_le_bytes(self.take(4).try_into().expect("four bytes"))
    }

    fn f64(&mut self) -> f64 {
        f64::from_le_bytes(self.take(8).try_into().expect("eight bytes"))
    }

    fn string(&mut self) -> String {
        let len = self.u32() as usize;
        String::from_utf8(self.take(len).to_vec()).expect("UTF-8 string")
    }

    fn metadata(&mut self, count: u32) -> BTreeMap<String, Value> {
        let mut map = BTreeMap::new();
        for _ in 0..count {
            let name = self.string();
            let kind = self.string();
            let value = match kind.as_str() {
                "string" => Value::Text(self.string()),
                "bool" => {
                    let size = self.u32();
                    assert_eq!(size, 1, "bool metadata size");
                    Value::Bool(self.u8() != 0)
                }
                "vec3i" => {
                    let size = self.u32();
                    assert_eq!(size, 12, "vec3i metadata size");
                    Value::Vec3i([self.i32(), self.i32(), self.i32()])
                }
                "vec3s" => {
                    let size = self.u32();
                    assert_eq!(size, 12, "vec3s metadata size");
                    Value::Vec3s([self.f32(), self.f32(), self.f32()])
                }
                other => panic!("unexpected metadata type {other}"),
            };
            map.insert(name, value);
        }
        map
    }

    fn grid(&mut self, sample_at: Option<(u32, u32, u32)>) -> ParsedGrid {
        let name = self.string();
        let kind = self.string();
        assert_eq!(kind, "Tree_float_5_4_3", "grid type");
        let instance_parent = self.string();
        assert!(instance_parent.is_empty(), "instance parent");

        let descriptor_at = self.pos as u64 + 24;
        let grid_pos = self.u64();
        let block_pos = self.u64();
        let end_pos = self.u64();
        assert_eq!(grid_pos, descriptor_at, "grid descriptor offset");
        assert_eq!(block_pos, 0, "no block offset");
        assert_eq!(end_pos, 0, "no end offset");
        assert_eq!(self.pos as u64, grid_pos, "descriptor starts at grid_pos");
        let compression = self.u32();
        assert_eq!(compression, 0, "grid compression flags");

        let metadata_count = self.u32();
        assert_eq!(metadata_count, 8, "metadata entries");
        let metadata = self.metadata(metadata_count);

        let map = self.string();
        assert_eq!(map, "AffineMap", "transform map");
        let mut transform = [0.0f64; 16];
        for value in &mut transform {
            *value = self.f64();
        }

        assert_eq!(self.u32(), 1, "tree marker");
        let background = self.f32();
        let tiles = self.u32();
        assert_eq!(tiles, 0, "root tiles");
        let children = self.u32();
        assert!(children <= 1, "one 32^3 node at most");

        let mut leaves = Vec::new();
        let mut active = 0u64;
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        let mut sample = None;

        if children == 1 {
            let origin = [self.i32(), self.i32(), self.i32()];
            assert_eq!(origin, [0, 0, 0], "5-node origin");
            let mask5 = read_mask(self, 512);
            assert!(mask5.iter().any(|&word| word != 0));
            assert_eq!(mask5[0], 1, "one 4-node in the 5-node");
            for word in &mask5[1..] {
                assert_eq!(*word, 0, "only one 4-node");
            }
            for _ in 0..512 {
                assert_eq!(self.u64(), 0, "5-node value mask");
            }
            assert_eq!(self.u8(), 6, "5-node compression byte");
            for _ in 0..32768 {
                assert_eq!(self.f32(), 0.0, "5-node tile values");
            }

            let mask4 = read_mask(self, 64);
            for _ in 0..64 {
                assert_eq!(self.u64(), 0, "4-node value mask");
            }
            assert_eq!(self.u8(), 6, "4-node compression byte");
            for _ in 0..4096 {
                assert_eq!(self.f32(), 0.0, "4-node tile values");
            }

            for bit in set_bits(&mask4) {
                let lx = (bit / 256) as u32;
                let ly = ((bit / 16) % 16) as u32;
                let lz = (bit % 16) as u32;
                leaves.push((lx, ly, lz));
                for _ in 0..8 {
                    assert_eq!(self.u64(), u64::MAX, "leaf topology mask");
                }
            }

            for (lx, ly, lz) in &leaves {
                for _ in 0..8 {
                    assert_eq!(self.u64(), u64::MAX, "leaf value mask");
                }
                assert_eq!(self.u8(), 6, "leaf compression byte");
                let mut values = [0.0f32; 512];
                for value in &mut values {
                    *value = self.f32();
                    active += 1;
                    min = min.min(*value);
                    max = max.max(*value);
                }
                if let Some((sx, sy, sz)) = sample_at
                    && sx / 8 == *lx
                    && sy / 8 == *ly
                    && sz / 8 == *lz
                {
                    let local = (sz % 8) + 8 * (sy % 8) + 64 * (sx % 8);
                    sample = Some(values[local as usize]);
                }
            }
        }

        ParsedGrid {
            name,
            kind,
            metadata,
            transform,
            background,
            leaves: leaves.len(),
            active,
            min,
            max,
            sample,
        }
    }
}

fn read_mask(reader: &mut Reader<'_>, words: usize) -> Vec<u64> {
    (0..words).map(|_| reader.u64()).collect()
}

fn set_bits(mask: &[u64]) -> Vec<usize> {
    let mut bits = Vec::new();
    for (index, word) in mask.iter().enumerate() {
        for bit in 0..64 {
            if word & (1u64 << bit) != 0 {
                bits.push(index * 64 + bit);
            }
        }
    }
    bits
}

struct File {
    grids: Vec<ParsedGrid>,
    size: usize,
}

fn parse(bytes: &[u8], sample_at: Option<(u32, u32, u32)>) -> File {
    let mut reader = Reader::new(bytes);
    assert_eq!(
        reader.take(8),
        [0x20, 0x42, 0x44, 0x56, 0, 0, 0, 0],
        "magic"
    );
    assert_eq!(reader.u32(), 224, "file version");
    assert_eq!(reader.u32(), 11, "library major");
    assert_eq!(reader.u32(), 0, "library minor");
    assert_eq!(reader.u8(), 0, "grid offsets flag");
    let uuid = String::from_utf8(reader.take(36).to_vec()).expect("UUID");
    assert_eq!(uuid.len(), 36, "UUID length");
    assert_eq!(reader.u32(), 0, "file metadata");
    let grid_count = reader.u32();
    assert_eq!(grid_count, 2, "grid count");
    let grids = (0..grid_count)
        .map(|_| reader.grid(sample_at))
        .collect::<Vec<_>>();
    assert_eq!(reader.pos, bytes.len(), "trailing bytes");
    File {
        grids,
        size: bytes.len(),
    }
}

fn sphere_volume(grid: Grid) -> Volume {
    let [nx, ny, nz] = grid.size;
    let mut volume = Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    };
    let center = nx as f32 * 0.5;
    let radius = nx as f32 * 0.3;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let dx = x as f32 - center;
                let dy = y as f32 - center;
                let dz = z as f32 - center;
                let distance = (dx * dx + dy * dy + dz * dz).sqrt();
                let index = (x + nx * (y + ny * z)) as usize;
                let inside = if distance < radius {
                    1.0 + distance / radius
                } else {
                    0.0
                };
                volume.density[index] = 0.05 + inside;
                volume.temperature[index] = 0.1 + inside;
            }
        }
    }
    volume
}

#[test]
fn vdb_roundtrip_checks_header_metadata_tree_and_values() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 0.0675,
    };
    let volume = sphere_volume(grid);
    let bytes = encode_vdb(&grid, &volume, 0.0).expect("encode");
    let file = parse(&bytes, Some((16, 16, 16)));

    assert_eq!(file.grids[0].name, "density");
    assert_eq!(file.grids[1].name, "temperature");
    for parsed in &file.grids {
        assert_eq!(parsed.kind, "Tree_float_5_4_3");
        assert_eq!(parsed.background, 0.0);
        assert_eq!(parsed.leaves, 64, "all 8^3 leaves in a 32^3 grid");
        assert_eq!(parsed.active, 32 * 32 * 32, "active values");
        assert_eq!(
            parsed.metadata.get("class"),
            Some(&Value::Text("fog volume".to_string()))
        );
        assert_eq!(
            parsed.metadata.get("name"),
            Some(&Value::Text(parsed.name.clone()))
        );
        assert_eq!(
            parsed.metadata.get("file_bbox_min"),
            Some(&Value::Vec3i([0, 0, 0]))
        );
        assert_eq!(
            parsed.metadata.get("file_bbox_max"),
            Some(&Value::Vec3i([31, 31, 31]))
        );
        assert_eq!(
            parsed.metadata.get("is_saved_as_half_float"),
            Some(&Value::Bool(false))
        );
        assert!(parsed.metadata.contains_key("world_bbox_min"));
        assert!(parsed.metadata.contains_key("world_bbox_max"));
        assert!((parsed.transform[0] - 0.0675).abs() < 1.0e-7);
        assert!((parsed.transform[5] - 0.0675).abs() < 1.0e-7);
        assert!((parsed.transform[10] - 0.0675).abs() < 1.0e-7);
        assert_eq!(parsed.transform[15], 1.0);
        assert_eq!(parsed.transform[12..15], [0.0, 0.0, 0.0]);
    }
    let expected_min = volume.density.iter().copied().fold(f32::INFINITY, f32::min);
    let expected_max = volume
        .density
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    assert!((file.grids[0].min - expected_min).abs() < 1.0e-6);
    assert!((file.grids[0].max - expected_max).abs() < 1.0e-6);
    let index = 16 + 32 * (16 + 32 * 16);
    let density = volume.density[index as usize];
    assert!((file.grids[0].sample.expect("sample") - density).abs() < 1.0e-6);
    println!(
        "VDB 32^3: {} bytes, {} + {} active values, leaves {}",
        file.size, file.grids[0].active, file.grids[1].active, file.grids[0].leaves
    );
}

#[test]
fn uniform_background_stores_no_leaves() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 0.0675,
    };
    let volume = Volume {
        density: vec![0.25; grid.cell_count()],
        temperature: vec![0.25; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    };
    let bytes = encode_vdb(&grid, &volume, 0.25).expect("encode");
    let file = parse(&bytes, None);
    for parsed in &file.grids {
        assert_eq!(parsed.leaves, 0, "a uniform background has no leaves");
        assert_eq!(parsed.active, 0);
        assert_eq!(parsed.background, 0.25);
    }
    assert!(file.size < 4096, "empty tree file is small: {}", file.size);

    let bytes = encode_vdb(&grid, &volume, 0.0).expect("encode");
    let file = parse(&bytes, None);
    assert_eq!(file.grids[0].leaves, 64);
    assert_eq!(file.grids[0].min, 0.25);
    assert_eq!(file.grids[0].max, 0.25);
}

#[test]
fn write_vdb_reports_the_file_size() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/io-test");
    let path = dir.join("density.vdb");
    let grid = Grid {
        size: [32; 3],
        cell_size: 0.0675,
    };
    let volume = sphere_volume(grid);
    write_vdb_with_background(&path, &grid, &volume, 0.0).expect("write");
    let size = std::fs::metadata(&path).expect("metadata").len();
    assert!(size > 0);
    println!("wrote {} bytes to {}", size, path.display());
}
