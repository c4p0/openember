//! Solid colliders: a small OBJ reader and a voxeliser.
//!
//! The solver takes one solid mask per collider, 1.0 solid and 0.0 free, in
//! the same row-major order as every other field.

mod distance;
mod obj;
mod voxel;

pub use obj::{MAX_BYTES, MAX_TRIANGLES, load_obj, parse};
pub use voxel::voxelise;
