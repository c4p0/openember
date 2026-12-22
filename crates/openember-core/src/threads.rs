//! Splits per-cell work on the processor over its cores.

use std::sync::OnceLock;

/// Most threads one job takes. The jobs are short, and more threads than this
/// cost more to start than they save.
const MAX_THREADS: usize = 12;

fn cores() -> usize {
    static COUNT: OnceLock<usize> = OnceLock::new();
    *COUNT.get_or_init(|| std::thread::available_parallelism().map_or(1, |count| count.get()))
}

/// How many of `rows` one thread takes, so that each gets about `least` cells
/// or more. All of them when the job is too small to split.
pub fn rows_per_thread(rows: usize, cells_per_row: usize, least: usize) -> usize {
    let useful = (rows * cells_per_row / least.max(1)).max(1);
    rows.div_ceil(cores().min(MAX_THREADS).min(useful)).max(1)
}

/// Runs every job on a thread of its own, and one on this thread.
pub fn run_all<J: Send>(jobs: impl Iterator<Item = J>, body: impl Fn(J) + Sync) {
    let mut jobs = jobs;
    let Some(mine) = jobs.next() else {
        return;
    };
    std::thread::scope(|scope| {
        for job in jobs {
            let body = &body;
            scope.spawn(move || body(job));
        }
        body(mine);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_job_stays_on_one_thread() {
        assert_eq!(rows_per_thread(10, 10, 1000), 10);
        assert_eq!(rows_per_thread(0, 10, 1000), 1);
    }

    #[test]
    fn every_row_runs_once() {
        let mut rows = vec![0u32; 103 * 7];
        let per_thread = rows_per_thread(103, 7, 1);
        run_all(
            rows.chunks_mut(per_thread * 7).enumerate(),
            |(index, part)| {
                for (at, value) in part.iter_mut().enumerate() {
                    *value += (index * per_thread * 7 + at) as u32;
                }
            },
        );
        assert!(
            rows.iter()
                .enumerate()
                .all(|(at, value)| *value == at as u32)
        );
    }
}
