//! The OpenEmber render look: a blackbody ramp, a tone curve, bloom, depth of
//! field, point lights and a background.
//!
//! Everything here is plain CPU maths with no GPU dependency, so the look can
//! be tested on its own and used to grade a still.
//!
//! ```
//! use openember_look::{BlackbodyRamp, Tonemap};
//!
//! let ramp = BlackbodyRamp::fire();
//! let soot = ramp.sample(300.0);
//! assert!(soot.iter().all(|&value| value < 0.06));
//! assert_eq!(Tonemap::default().apply([0.0; 3]), [0.0; 3]);
//! ```

pub mod background;
pub mod bloom;
pub mod dof;
pub mod grade;
pub mod light;
pub mod ramp;
pub mod settings;
pub mod tonemap;

pub use background::Background;
pub use bloom::Bloom;
pub use dof::Dof;
pub use grade::{grade, grade_with_world};
pub use light::{Light, MAX_LIGHTS, clamp_lights, glow};
pub use ramp::{BlackbodyRamp, RampPoint};
pub use settings::Look;
pub use tonemap::{Curve, Tonemap};
