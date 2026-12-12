//! Turns emitter geometry into the field the solver reads.

mod field;
mod inject;
pub mod mesh;
mod shape;

pub use field::emitter_field;
pub use inject::{EmitterFields, emitter_fields};
pub(crate) use shape::rotation_matrix;
pub use shape::{bounds, weight};
