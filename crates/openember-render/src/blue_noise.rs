//! A small tileable blue-noise texture, built once on the host.

/// Returns a `size * size` tile of values in 0..255.
///
/// The points are chosen with Mitchell's best-candidate method on a torus,
/// then ranked by insertion order. That gives a high-frequency, low-clump
/// pattern that is good enough to jitter a ray march.
pub(crate) fn generate(size: usize) -> Vec<u8> {
    let count = size * size;
    let mut values = vec![0u8; count];
    let mut points: Vec<(f32, f32)> = Vec::with_capacity(count);
    let mut state = 0x1234_5678u32;

    for rank in 0..count {
        let mut best_distance = -1.0f32;
        let mut best = (0.0f32, 0.0f32);
        for _ in 0..8 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let candidate = (
                (state % size as u32) as f32,
                ((state / size as u32) % size as u32) as f32,
            );
            let mut nearest = size as f32;
            for &(x, y) in &points {
                let dx = (candidate.0 - x).abs();
                let dy = (candidate.1 - y).abs();
                let wrapped_x = dx.min(size as f32 - dx);
                let wrapped_y = dy.min(size as f32 - dy);
                nearest = nearest.min(wrapped_x * wrapped_x + wrapped_y * wrapped_y);
            }
            if nearest > best_distance {
                best_distance = nearest;
                best = candidate;
            }
        }
        points.push(best);
        let value = (rank * 255 / (count - 1).max(1)) as u8;
        values[best.1 as usize * size + best.0 as usize] = value;
    }

    values
}
