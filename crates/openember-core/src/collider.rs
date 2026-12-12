//! Solids for the CPU solver: a mask, and the feel of a hit.
//!
//! The mask is the same one the GPU solver takes: one value per cell,
//! row-major with x fastest, 1.0 solid and 0.0 free.

/// One collider as the CPU solver takes it.
#[derive(Clone, Debug, PartialEq)]
pub struct ColliderSolid {
    /// 1.0 for a solid cell, 0.0 for a free one.
    pub solid: Vec<f32>,
    /// Share of the normal velocity a hit gives back, 0 to 1.
    pub bounce: f32,
    /// Share of the tangential velocity the surface removes, 0 to 1.
    pub friction: f32,
    /// Clear smoke and heat in every cell that touches the solid.
    pub kill_on_contact: bool,
}

impl ColliderSolid {
    /// A solid mask that swallows flow: no bounce, a little friction, no kill.
    pub fn new(solid: Vec<f32>) -> Self {
        Self {
            solid,
            bounce: 0.0,
            friction: 0.2,
            kill_on_contact: false,
        }
    }

    /// The same solid, with the feel of a hit.
    pub fn with_feel(mut self, bounce: f32, friction: f32, kill_on_contact: bool) -> Self {
        self.bounce = bounce.clamp(0.0, 1.0);
        self.friction = friction.clamp(0.0, 1.0);
        self.kill_on_contact = kill_on_contact;
        self
    }
}
