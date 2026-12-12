//! Reads the exported file with an independent OpenVDB implementation.

use std::path::Path;

use OpenVDB_rs::io::read_file;
use openember_core::{Grid, Volume};
use openember_io::write_vdb;

#[test]
fn an_independent_openvdb_reader_accepts_the_file() {
    let grid = Grid {
        size: [32; 3],
        cell_size: 0.0675,
    };
    let mut volume = Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    };
    for z in 0..32 {
        for y in 0..32 {
            for x in 0..32 {
                if x > 4 && x < 27 && y < 24 && z > 6 && z < 25 {
                    let index = (x + 32 * (y + 32 * z)) as usize;
                    volume.density[index] = 1.0;
                    volume.temperature[index] = 2.5;
                }
            }
        }
    }
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/io-test/openvdb-reader.vdb");
    write_vdb(&path, &grid, &volume).expect("write");

    let (_file_meta, grids) = read_file(&path).expect("OpenVDB-rs reads the file");
    assert_eq!(grids.len(), 2);
    assert_eq!(grids[0].name(), "density");
    assert_eq!(grids[1].name(), "temperature");
    assert!(grids[0].active_voxel_count() > 0);
    println!(
        "OpenVDB-rs: {} and {}, {} / {} active voxels, class {:?}",
        grids[0].name(),
        grids[1].name(),
        grids[0].active_voxel_count(),
        grids[1].active_voxel_count(),
        grids[0].grid_class()
    );
}
