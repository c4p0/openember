//! Exports a 12-frame PNG flipbook and one VDB from a real 32^3 run.
//!
//! Usage:
//!   cargo run -p openember-io --example flipbook -- --range 0..11 --out out/flipbook

use std::path::PathBuf;

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_io::{density_front, write_rgba_png, write_sheet_png, write_vdb};

const SIZE: u32 = 32;
const CELL_SIZE: f32 = 2.16 / SIZE as f32;
const TILE: u32 = 192;

fn main() {
    let mut range = (0u32, 11u32);
    let mut out = PathBuf::from("out/flipbook");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--range" => {
                let value = args.next().expect("--range needs start..end");
                let (start, end) = value.split_once("..").expect("range must be start..end");
                range = (start.parse().expect("start"), end.parse().expect("end"));
            }
            "--out" => out = PathBuf::from(args.next().expect("--out needs a path")),
            other => panic!("unknown argument {other}"),
        }
    }
    if range.1 < range.0 {
        panic!("range end is before start");
    }

    let grid = Grid {
        size: [SIZE; 3],
        cell_size: CELL_SIZE,
    };
    let params = SimParams {
        buoyancy: 2.0,
        vorticity: 0.8,
        cooling: 0.6,
        gravity: [0.0, 0.0, 0.0],
        turbulence: 1.2,
        pressure_iterations: 16,
        substeps: 2,
        ..SimParams::default()
    };
    let mut solver = CpuSolver::new(grid).expect("solver");
    let mut volume = empty(grid);
    for _ in 0..20 {
        inject(&mut volume, grid);
        solver.step(&mut volume, &params).expect("warmup step");
    }

    std::fs::create_dir_all(&out).expect("output directory");
    let mut tiles = Vec::new();
    for frame in range.0..=range.1 {
        inject(&mut volume, grid);
        solver.step(&mut volume, &params).expect("step");
        let rgba = density_front(&grid, &volume, TILE, TILE).expect("front view");
        let path = out.join(format!("frame_{frame:04}.png"));
        write_rgba_png(&path, TILE, TILE, &rgba).expect("frame");
        let bytes = std::fs::metadata(&path).expect("frame size").len();
        println!("{frame:04}: {} bytes -> {}", bytes, path.display());
        if frame == range.0 {
            let max = volume.density.iter().copied().fold(0.0f32, f32::max);
            let nonzero = volume.density.iter().filter(|&&v| v > 0.0).count();
            let corner = volume.density[0];
            let center = volume.density[(16 + 32 * (16 + 32 * 16)) as usize];
            let opaque = rgba
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|pixel| pixel[3] == 255)
                .count();
            let clear = rgba
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|pixel| pixel[3] == 0)
                .count();
            println!(
                "density: max {max:.3}, nonzero {nonzero}, corner {corner:.3}, centre {center:.3}; alpha opaque {opaque}, clear {clear}"
            );
        }
        tiles.push(rgba);
    }

    let sheet = out.join("sheet.png");
    write_sheet_png(&sheet, &tiles, TILE, TILE).expect("sheet");
    println!(
        "sheet: {} bytes, {} tiles -> {}",
        std::fs::metadata(&sheet).expect("sheet size").len(),
        tiles.len(),
        sheet.display()
    );

    let vdb = out.join("plume.vdb");
    write_vdb(&vdb, &grid, &volume).expect("VDB");
    println!(
        "vdb: {} bytes -> {}",
        std::fs::metadata(&vdb).expect("VDB size").len(),
        vdb.display()
    );
    let (_meta, grids) = OpenVDB_rs::io::read_file(&vdb).expect("OpenVDB-rs reads the run");
    println!(
        "vdb read back: {} ({} active), {} ({} active)",
        grids[0].name(),
        grids[0].active_voxel_count(),
        grids[1].name(),
        grids[1].active_voxel_count()
    );
    println!("wrote {} frames from {}^3", range.1 - range.0 + 1, SIZE);
}

fn empty(grid: Grid) -> Volume {
    Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    }
}

fn inject(volume: &mut Volume, grid: Grid) {
    let [nx, ny, nz] = grid.size;
    let center_x = nx as f32 * 0.5;
    let center_z = nz as f32 * 0.5;
    let radius_squared = 9.0;
    for z in 0..nz {
        for x in 0..nx {
            let dx = x as f32 - center_x;
            let dz = z as f32 - center_z;
            let distance = dx * dx + dz * dz;
            if distance >= radius_squared {
                continue;
            }
            let falloff = 1.0 - distance / radius_squared;
            for y in 0..3 {
                let i = (x + nx * (y + ny * z)) as usize;
                volume.density[i] = (volume.density[i] + 0.7 * falloff).min(2.8);
                volume.temperature[i] = volume.temperature[i].max(0.9 * (0.25 + 0.75 * falloff));
                volume.velocity[i][1] += 0.3 * falloff;
            }
        }
    }
}
