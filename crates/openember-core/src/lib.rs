// CORE-OWNED CRATE: only the Core agent may change the public interfaces here.
//!
//! Frozen data types and traits shared by the solver, renderer and exporter.
//! The field order of [`SimParams`] and the signatures of [`Solver`] and
//! [`Exporter`] are part of the contract for every later phase.

mod collider;
mod commands;
mod cpu;
mod error;
mod exporter;
mod grid;
mod multigrid;
mod params;
mod pressure_grid;
mod projection;
mod solver;
pub mod threads;
mod volume;

pub use collider::ColliderSolid;
pub use commands::{
    ArgKind, ArgSpec, COMMANDS, CommandSpec, FlagSpec, MAX_VOXELS, PARAMETERS, ParamSpec, command,
    help_text,
};
pub use cpu::{CpuSolver, MAX_SUBSTEPS};
pub use error::{IoError, SimError};
pub use exporter::Exporter;
pub use grid::Grid;
pub use multigrid::{GridPlan, GridRole, GridSpec, MAX_DIVISOR, MIN_AXIS};
pub use params::SimParams;
pub use pressure_grid::{OpenAxis, PressureGrid, pressure_grids};
pub use projection::{ProjectionPreset, level_sweeps};
pub use solver::Solver;
pub use volume::Volume;
