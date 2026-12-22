//! What the device already holds of a field that comes from the host.
//!
//! A collider or a mask is one value a cell and seldom changes, yet the caller
//! hands it over every frame. Main memory keeps a copy of what was last sent,
//! and comparing against it costs far less than sending the field again.

use std::sync::atomic::{AtomicBool, Ordering};

use openember_core::threads::{rows_per_thread, run_all};

/// The values last sent to one buffer slot. Empty before the first.
#[derive(Default)]
pub(crate) struct HostCopy {
    values: Vec<f32>,
}

impl HostCopy {
    /// Takes `values` and says whether the device needs them.
    pub(crate) fn replace(&mut self, values: &[f32]) -> bool {
        if self.holds(values) {
            return false;
        }
        self.values.clear();
        self.values.extend_from_slice(values);
        true
    }

    /// Compares bits, so a NaN equals itself and -0 differs from 0.
    fn holds(&self, values: &[f32]) -> bool {
        if self.values.len() != values.len() {
            return false;
        }
        if values.is_empty() {
            return true;
        }
        let part = rows_per_thread(values.len(), 1, 1 << 18);
        let same = AtomicBool::new(true);
        run_all(
            self.values.chunks(part).zip(values.chunks(part)),
            |(old, new)| {
                if bytemuck::cast_slice::<f32, u8>(old) != bytemuck::cast_slice::<f32, u8>(new) {
                    same.store(false, Ordering::Relaxed);
                }
            },
        );
        same.into_inner()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_change_is_sent() {
        let mut copy = HostCopy::default();
        let mut values = vec![1.0f32; 1 << 20];
        assert!(copy.replace(&values));
        assert!(!copy.replace(&values));
        // The last cell belongs to the last thread.
        *values.last_mut().unwrap() = 0.5;
        assert!(copy.replace(&values));
        assert!(!copy.replace(&values));
        assert!(copy.replace(&values[1..]));
    }
}
