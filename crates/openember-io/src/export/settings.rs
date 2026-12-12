//! What a run writes: format, frame range, size, names and folder.

use std::path::PathBuf;

use super::frames::ExportFailure;
use super::naming;

/// What a run writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    /// One 8-bit PNG per frame.
    #[default]
    Png,
    /// One linear 32-bit float EXR per frame, with no tone map.
    Exr,
    /// One OpenVDB file per frame, from the density and temperature grids.
    Vdb,
    /// One PNG atlas of every frame, plus a JSON sidecar.
    Flipbook,
}

impl Format {
    /// Stable name used in the manifest.
    pub fn name(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Exr => "exr",
            Self::Vdb => "vdb",
            Self::Flipbook => "flipbook",
        }
    }

    /// Name shown in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG sequence",
            Self::Exr => "EXR sequence",
            Self::Vdb => "VDB sequence",
            Self::Flipbook => "Flipbook",
        }
    }

    /// Parses [`Format::name`].
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.name() == name)
    }

    /// Every format, in menu order.
    pub const ALL: [Self; 4] = [Self::Png, Self::Exr, Self::Vdb, Self::Flipbook];
}

/// Every setting of one run.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportSettings {
    /// Scene name, used by the `{name}` token.
    pub name: String,
    /// First frame.
    pub start: u32,
    /// Last frame.
    pub end: u32,
    /// Frames to skip between two written frames. At least one.
    pub step: u32,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Render pass name, recorded in the manifest.
    pub pass: String,
    /// Quality name, recorded in the manifest.
    pub quality: String,
    /// Frames per second of the simulated scene.
    pub fps: u32,
    /// What to write.
    pub format: Format,
    /// File name pattern with `{name}`, `{frame}`, `{frame:04}` and `{ext}`.
    pub pattern: String,
    /// Parent folder of the run folder.
    pub folder: PathBuf,
    /// Flipbook columns.
    pub columns: u32,
    /// Flipbook rows.
    pub rows: u32,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            name: "plume".to_string(),
            start: 0,
            end: 7,
            step: 1,
            width: 512,
            height: 512,
            pass: "beauty".to_string(),
            quality: "high".to_string(),
            fps: 60,
            format: Format::Png,
            pattern: naming::DEFAULT_PATTERN.to_string(),
            folder: PathBuf::from("exports"),
            columns: 4,
            rows: 4,
        }
    }
}

impl ExportSettings {
    /// Numbers of the frames this run writes.
    pub fn frame_numbers(&self) -> Vec<u32> {
        if self.end < self.start {
            return Vec::new();
        }
        (self.start..=self.end)
            .step_by(self.step.max(1) as usize)
            .collect()
    }

    /// How many frames this run writes.
    pub fn frames(&self) -> u32 {
        self.frame_numbers().len() as u32
    }

    /// Checks the settings before anything is written.
    pub fn validate(&self) -> Result<(), ExportFailure> {
        if self.pattern.trim().is_empty() {
            return Err(ExportFailure::Settings("the file pattern is empty".into()));
        }
        if self.end < self.start {
            return Err(ExportFailure::Settings(format!(
                "the end frame {} is before the start frame {}",
                self.end, self.start
            )));
        }
        if self.width == 0 || self.height == 0 {
            return Err(ExportFailure::Settings(
                "the image size has a zero side".into(),
            ));
        }
        if self.step == 0 {
            return Err(ExportFailure::Settings("the frame step is zero".into()));
        }
        if self.format == Format::Flipbook && (self.columns == 0 || self.rows == 0) {
            return Err(ExportFailure::Settings(
                "a flipbook needs at least one column and one row".into(),
            ));
        }
        if self.format == Format::Flipbook && self.columns * self.rows < self.frames() {
            return Err(ExportFailure::Settings(format!(
                "{} frames do not fit a {}x{} flipbook",
                self.frames(),
                self.columns,
                self.rows
            )));
        }
        Ok(())
    }

    /// The run folder: the output folder plus the scene name.
    pub fn run_folder(&self) -> PathBuf {
        self.folder.join(&self.name)
    }
}
