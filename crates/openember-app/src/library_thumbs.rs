//! Background thumbnail rendering and the on-disk cache.
//!
//! A thumbnail is a still of the preset's own scene at 320 wide, taken at the
//! timeline start plus five frames. The cache file is named after a hash of
//! the scene, so an edited preset gets a new file. One device serves the whole
//! batch, so a cold cache costs one device start, not one per preset.

use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use openember_graph::Document;
use openember_library::ThumbnailRenderer;

use crate::background::Background;

/// Width of a card thumbnail in pixels.
const THUMB_WIDTH: u32 = 320;

/// One rendered thumbnail, ready for a texture.
pub struct Thumb {
    /// Cache key of the scene.
    pub key: String,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// RGBA8 pixels, row major.
    pub rgba: Vec<u8>,
}

/// A worker thread that renders thumbnails one after another on one device.
pub struct Worker {
    jobs: Sender<(String, Document)>,
    done: Receiver<Thumb>,
    /// Last, so the job channel closes first and the thread wakes up.
    _thread: Background,
}

impl Worker {
    /// Starts the thread. It stops when the worker is dropped.
    pub fn spawn() -> Self {
        let (jobs, incoming) = channel::<(String, Document)>();
        let (done, finished) = channel::<Thumb>();
        let thread = Background::spawn(move |stop| {
            let mut renderer: Option<ThumbnailRenderer> = None;
            let mut pending: Option<(String, Document)> = None;
            let mut batch_start: Option<Instant> = None;
            let mut batch_count = 0usize;
            while !stop.load(Ordering::Relaxed) {
                let (key, document) = match pending.take() {
                    Some(job) => job,
                    None => match incoming.recv() {
                        Ok(job) => job,
                        Err(_) => break,
                    },
                };
                if batch_start.is_none() {
                    batch_start = Some(Instant::now());
                }
                if renderer.is_none() {
                    match ThumbnailRenderer::new() {
                        Ok(ready) => renderer = Some(ready),
                        Err(error) => {
                            eprintln!("openember: thumbnail device failed: {error}");
                            continue;
                        }
                    }
                }
                let Some(ready) = renderer.as_mut() else {
                    continue;
                };
                match ready.render(&document, THUMB_WIDTH) {
                    Ok(rgba) => {
                        let height = (rgba.len() / 4 / THUMB_WIDTH as usize) as u32;
                        let path = openember_library::thumbnail_path(&key);
                        if let Some(parent) = path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let _ = openember_io::write_rgba_png(&path, THUMB_WIDTH, height, &rgba);
                        let _ = done.send(Thumb {
                            key,
                            width: THUMB_WIDTH,
                            height,
                            rgba,
                        });
                    }
                    Err(error) => eprintln!("openember: thumbnail failed: {error}"),
                }
                batch_count += 1;
                match incoming.try_recv() {
                    Ok(next) => pending = Some(next),
                    Err(_) => {
                        if let Some(start) = batch_start.take() {
                            eprintln!(
                                "openember: warmed {batch_count} thumbnails in {:.2}s",
                                start.elapsed().as_secs_f32()
                            );
                            batch_count = 0;
                        }
                    }
                }
            }
        });
        Self {
            jobs,
            done: finished,
            _thread: thread,
        }
    }

    /// Asks for one thumbnail. The key must be the scene hash.
    pub fn queue(&self, key: String, document: Document) {
        let _ = self.jobs.send((key, document));
    }

    /// Every thumbnail that finished since the last call.
    pub fn poll(&self) -> Vec<Thumb> {
        self.done.try_iter().collect()
    }
}

/// Reads a cached thumbnail. None when the file is missing or unreadable.
pub fn read_cached(path: &Path) -> Option<(Vec<u8>, u32, u32)> {
    let file = std::fs::File::open(path).ok()?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size().unwrap_or(0)];
    let info = reader.next_frame(&mut buffer).ok()?;
    buffer.truncate(info.buffer_size());
    let width = info.width;
    let height = info.height;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => buffer
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 255])
            .collect(),
        _ => return None,
    };
    Some((rgba, width, height))
}
