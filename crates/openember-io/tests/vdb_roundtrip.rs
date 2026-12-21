//! OpenVDB round-trip tests: a volume written as VDB and read back, and a
//! file written by the independent OpenVDB-rs writer read by our reader.

use std::path::{Path, PathBuf};

use OpenVDB_rs::grid::{FloatGrid, Int32Grid};
use OpenVDB_rs::math::Coord;
use openember_core::{Grid, Volume};
use openember_io::{decode_vdb, encode_vdb, read_vdb, write_vdb_with_background};

fn temp_path(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/io-test");
    std::fs::create_dir_all(&dir).expect("folder");
    dir.join(name)
}

fn plume(grid: Grid) -> Volume {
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
                let index = (x + nx * (y + ny * z)) as usize;
                let fx = x as f32 / nx as f32;
                let fy = y as f32 / ny as f32;
                let fz = z as f32 / nz as f32;
                let plume =
                    (1.0 - ((fx - 0.5).powi(2) + (fz - 0.5).powi(2)).sqrt() * 5.0).max(0.0) * fy;
                let wave = (fx * 7.0).fract() * 0.25 - 0.125;
                volume.density[index] = plume * 2.5 + wave;
                volume.temperature[index] = plume * 6.0 + wave * 2.0;
            }
        }
    }
    volume
}

#[test]
fn density_and_temperature_survive_a_write_and_read() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.16 / 32.0,
    };
    let volume = plume(grid);
    let bytes = encode_vdb(&grid, &volume, 0.0).expect("encode");
    let decoded = decode_vdb(&bytes).expect("decode");
    assert_eq!(decoded.grid.size, [32, 32, 32]);
    assert!((decoded.grid.cell_size - grid.cell_size).abs() < 1.0e-7);
    assert_eq!(decoded.volume.density, volume.density, "density cells");
    assert_eq!(
        decoded.volume.temperature, volume.temperature,
        "temperature cells"
    );
    assert_eq!(decoded.volume.velocity, vec![[0.0; 3]; grid.cell_count()]);
    assert_eq!(decoded.density.name, "density");
    assert_eq!(decoded.density.grid_class, "fog volume");
    assert_eq!(decoded.density.grid_type, "Tree_float_5_4_3");
    assert_eq!(decoded.density.background, 0.0);
    assert_eq!(decoded.density.bbox_min, [0, 0, 0]);
    assert_eq!(decoded.density.bbox_max, [31, 31, 31]);
    assert!(decoded.density.active_voxels > 0);
    let temperature = decoded.temperature.expect("temperature grid");
    assert_eq!(temperature.name, "temperature");
    assert_eq!(temperature.grid_class, "fog volume");
    assert_eq!(temperature.grid_type, "Tree_float_5_4_3");
    assert!(decoded.other_grids.is_empty());
}

#[test]
fn a_file_with_a_background_survives_a_round_trip() {
    let grid = Grid {
        size: [24, 16, 20],
        cell_size: 0.125,
    };
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.375; cells],
        temperature: vec![-0.5; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    volume.density[5 + 24 * (3 + 16 * 4)] = 2.25;
    volume.temperature[5 + 24 * (3 + 16 * 4)] = 9.5;
    let path = temp_path("vdb-roundtrip-background.vdb");
    write_vdb_with_background(&path, &grid, &volume, 0.25).expect("write");
    let decoded = read_vdb(&path).expect("read");
    assert_eq!(decoded.grid.size, [24, 16, 20]);
    assert!((decoded.grid.cell_size - 0.125).abs() < 1.0e-7);
    assert_eq!(decoded.volume.density, volume.density);
    assert_eq!(decoded.volume.temperature, volume.temperature);
    assert_eq!(decoded.density.background, 0.25);
    // The writer marks every voxel of a stored leaf active, including the
    // padding cells of leaves that cross the grid edge.
    assert_eq!(decoded.density.active_voxels, 18 * 512);
    assert_eq!(decoded.density.bbox_min, [0, 0, 0]);
    assert_eq!(decoded.density.bbox_max, [23, 15, 19]);
}

#[test]
fn a_uniform_background_grid_reads_back_at_its_full_size() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 0.1,
    };
    let cells = grid.cell_count();
    let volume = Volume {
        density: vec![0.25; cells],
        temperature: vec![0.25; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let path = temp_path("vdb-roundtrip-uniform.vdb");
    write_vdb_with_background(&path, &grid, &volume, 0.25).expect("write");
    let decoded = read_vdb(&path).expect("read");
    assert_eq!(decoded.grid.size, [32, 32, 32]);
    assert_eq!(decoded.volume.density, volume.density);
    assert_eq!(decoded.volume.temperature, volume.temperature);
    assert_eq!(decoded.density.active_voxels, 0);
}

#[test]
fn a_file_from_the_independent_openvdb_writer_is_read() {
    let mut density = FloatGrid::new(0.0).with_name("density");
    let mut temperature = FloatGrid::new(0.0).with_name("temperature");
    for z in 2..9 {
        for y in 3..11 {
            for x in 1..7 {
                let value = (x + 10 * y + 100 * z) as f32 / 97.0;
                density.set_value(&Coord::new(x, y, z), value);
                temperature.set_value(&Coord::new(x, y, z), value * 3.0);
            }
        }
    }
    let path = temp_path("vdb-openvdb-rs.vdb");
    OpenVDB_rs::io::write_file(
        &path,
        &[density.into(), temperature.into()],
        &OpenVDB_rs::metadata::MetaMap::new(),
    )
    .expect("OpenVDB-rs write");
    let decoded = read_vdb(&path).expect("read");
    assert_eq!(decoded.density.bbox_min, [1, 3, 2]);
    assert_eq!(decoded.density.bbox_max, [6, 10, 8]);
    assert_eq!(decoded.grid.size, [6, 8, 7]);
    let [nx, ny, nz] = decoded.grid.size;
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = (x + nx * (y + ny * z)) as usize;
                let expected = ((x + 1) + 10 * (y + 3) + 100 * (z + 2)) as f32 / 97.0;
                assert!((decoded.volume.density[index] - expected).abs() < 1.0e-6);
                assert!((decoded.volume.temperature[index] - expected * 3.0).abs() < 1.0e-5);
            }
        }
    }
    assert_eq!(decoded.density.active_voxels, (6 * 8 * 7) as u64);
}

#[test]
fn a_density_only_file_is_accepted_and_a_wrong_type_is_refused() {
    let mut density = FloatGrid::new(0.0).with_name("density");
    density.set_value(&Coord::new(1, 1, 1), 2.0);
    let path = temp_path("vdb-density-only.vdb");
    OpenVDB_rs::io::write_file(
        &path,
        &[density.into()],
        &OpenVDB_rs::metadata::MetaMap::new(),
    )
    .expect("write");
    let decoded = read_vdb(&path).expect("read density-only");
    assert!(decoded.temperature.is_none());
    assert!(decoded.volume.temperature.iter().all(|value| *value == 0.0));

    let mut wrong = Int32Grid::new(0).with_name("density");
    wrong.set_value(&Coord::new(0, 0, 0), 7);
    let path = temp_path("vdb-int-grid.vdb");
    OpenVDB_rs::io::write_file(
        &path,
        &[wrong.into()],
        &OpenVDB_rs::metadata::MetaMap::new(),
    )
    .expect("write");
    let error = read_vdb(&path).expect_err("int grid is unsupported");
    assert!(error.to_string().contains("32-bit float"), "{error}");

    let path = temp_path("vdb-no-density.vdb");
    let mut heat = FloatGrid::new(0.0).with_name("heat");
    heat.set_value(&Coord::new(0, 0, 0), 1.0);
    OpenVDB_rs::io::write_file(&path, &[heat.into()], &OpenVDB_rs::metadata::MetaMap::new())
        .expect("write");
    let error = read_vdb(&path).expect_err("no density");
    assert!(error.to_string().contains("density"), "{error}");

    let error = decode_vdb(b"not a vdb file at all").expect_err("garbage");
    assert!(error.to_string().contains("decode"), "{error}");
}
