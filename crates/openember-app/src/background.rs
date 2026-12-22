//! A thread that ends before the process does.
//!
//! A thread that still draws while the process exits calls into a graphics
//! driver that is already shutting down, and the exit turns into a crash. The
//! owner of the work holds a `Background`, and dropping it stops the thread.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Longest wait for a thread to see that it was stopped. A window that never
/// closes is worse than a thread that is left behind.
const LONGEST_WAIT: Duration = Duration::from_secs(5);

/// One running thread and the flag that stops it.
pub struct Background {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Background {
    /// Runs `work` on a thread. The work reads the flag between its steps.
    pub fn spawn(work: impl FnOnce(Arc<AtomicBool>) + Send + 'static) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        Self {
            stop,
            thread: Some(std::thread::spawn(move || work(flag))),
        }
    }

    /// Asks the thread to stop and returns at once.
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for Background {
    fn drop(&mut self) {
        self.cancel();
        let Some(thread) = self.thread.take() else {
            return;
        };
        let start = Instant::now();
        while !thread.is_finished() {
            if start.elapsed() > LONGEST_WAIT {
                return;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let _ = thread.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropping_the_owner_stops_the_thread_and_waits_for_it() {
        let ended = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&ended);
        let work = Background::spawn(move |stop| {
            while !stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(1));
            }
            std::thread::sleep(Duration::from_millis(30));
            seen.store(true, Ordering::Relaxed);
        });
        drop(work);
        assert!(
            ended.load(Ordering::Relaxed),
            "the thread outlived its owner"
        );
    }
}
