//! The egui interface for OpenEmber.
//!
//! Every control writes the real [`SimParams`] or render value that the app
//! passes to the solver and the renderer. `show` also owns the transport state,
//! the resolution presets and the camera view.

pub mod details;
pub mod fonts;
pub mod meridian;
pub mod theme;
pub mod theme_style;

use std::ops::RangeInclusive;

use egui::{Rect, Sense, Ui};
use openember_core::{Grid, ProjectionPreset, SimParams};

/// Width of the side panel in logical points.
pub const PANEL_WIDTH: f32 = 300.0;
/// Physical width of the simulation box in metres, at every resolution.
pub const DOMAIN_SIZE: f32 = 2.16;
/// Bytes one cell of a grid costs on the GPU.
///
/// The solver holds two copies of the velocity (three `f32` a cell) and of the
/// scalars (density, temperature, fuel and age), the curl and its magnitude,
/// the noise, the divergence, the pressure fields of every multigrid level, and
/// the three `R32Float` textures the renderer shows.
///
/// This is the figure the solver measured on the device at 128³ (see
/// `crates/openember-gpu/tests/memory.rs`). The app overrides it with its own
/// solver's count when it has one, so the list follows the build that runs.
pub const GRID_BYTES_PER_CELL: f64 = 108.7;

/// Bytes in words, such as `"512 MB"` or `"3.0 GB"`.
pub fn memory_text(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    const GIB: u64 = 1024 * MIB;
    if bytes >= GIB {
        format!("{:.1} GB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.0} KB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

/// The quality levels: label, cells on the longest axis, substeps, cost line.
///
/// The two numbers are what the Simulation node stores; a level is only the
/// shorthand the row offers.
pub const QUALITY_LEVELS: [(&str, u32, u32, &str); 4] = [
    ("Low", 48, 1, "Low: fastest, softest detail"),
    ("Medium", 64, 2, "Medium: balanced, twice the work of Low"),
    ("High", 96, 2, "High: crisper plumes, four times Low"),
    ("Ultra", 128, 4, "Ultra: slowest, finest detail"),
];

/// The grid presets, cheapest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// 32^3 cells.
    Draft,
    /// 48^3 cells.
    Small,
    /// 64^3 cells.
    Preview,
    /// 96^3 cells.
    Large,
    /// 128^3 cells.
    Final,
    /// 256^3 cells.
    Double,
    /// 512^3 cells.
    Quad,
    /// 768^3 cells.
    Heavy,
    /// 1024^3 cells.
    Max,
}

impl Resolution {
    /// Every preset in menu order.
    pub const ALL: [Self; 9] = [
        Self::Draft,
        Self::Small,
        Self::Preview,
        Self::Large,
        Self::Final,
        Self::Double,
        Self::Quad,
        Self::Heavy,
        Self::Max,
    ];

    /// Cells along one axis.
    pub fn size(self) -> u32 {
        match self {
            Self::Draft => 32,
            Self::Small => 48,
            Self::Preview => 64,
            Self::Large => 96,
            Self::Final => 128,
            Self::Double => 256,
            Self::Quad => 512,
            Self::Heavy => 768,
            Self::Max => 1024,
        }
    }

    /// Short name for the menu.
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Small => "Small",
            Self::Preview => "Preview",
            Self::Large => "Large",
            Self::Final => "Final",
            Self::Double => "Double",
            Self::Quad => "Huge",
            Self::Heavy => "Colossal",
            Self::Max => "Max",
        }
    }

    /// The preset with this many cells on one axis, if any.
    pub fn of_size(size: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.size() == size)
    }

    /// Total number of cells.
    pub fn cells(self) -> u64 {
        let n = self.size() as u64;
        n * n * n
    }

    /// The GPU memory a grid of this size needs, in bytes.
    ///
    /// A grid holds six `f32` fields a cell, so it costs
    /// [`GRID_BYTES_PER_CELL`] a cell. The solver cuts a grid that large into
    /// slabs, so this is the total and not the size of one buffer.
    pub fn memory_bytes(self) -> u64 {
        self.memory_bytes_at(GRID_BYTES_PER_CELL)
    }

    /// The same at a measured cost a cell, such as the one the solver reports.
    pub fn memory_bytes_at(self, bytes_per_cell: f64) -> u64 {
        let per_cell = if bytes_per_cell > 0.0 {
            bytes_per_cell
        } else {
            GRID_BYTES_PER_CELL
        };
        (self.cells() as f64 * per_cell) as u64
    }

    /// The same in words at a measured cost a cell.
    pub fn memory_text_at(self, bytes_per_cell: f64) -> String {
        memory_text(self.memory_bytes_at(bytes_per_cell))
    }

    /// The same in words, such as `"3.0 GB"`.
    pub fn memory_text(self) -> String {
        memory_text(self.memory_bytes())
    }

    /// Cell edge in metres, chosen so the box keeps the same physical size.
    pub fn cell_size(self) -> f32 {
        DOMAIN_SIZE / self.size() as f32
    }

    /// The grid for this preset.
    pub fn grid(self) -> Grid {
        Grid {
            size: [self.size(); 3],
            cell_size: self.cell_size(),
        }
    }
}

/// The four preset scenes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenePreset {
    /// Three small smoke holes in a ring at the bottom centre.
    Plume,
    /// A strong burst that becomes a shrinking fire.
    Explosion,
    /// A small steady flame with a thin smoke thread.
    Candle,
    /// A wide grey plume from a side wall opening.
    Chimney,
}

/// One frame of burner injection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SourceFrame {
    /// Temperature added at the holes.
    pub heat: f32,
    /// Noise strength.
    pub noise: f32,
    /// Hole radius in metres.
    pub radius: f32,
    /// Origin offset from the box centre in metres.
    pub origin: [f32; 3],
    /// 0 for an upward source, 1 for a source from the left wall.
    pub axis: u32,
}

impl ScenePreset {
    /// Every preset in menu order.
    pub const ALL: [Self; 4] = [Self::Plume, Self::Explosion, Self::Candle, Self::Chimney];

    /// Name shown in the menu.
    pub fn label(self) -> &'static str {
        match self {
            Self::Plume => "Plume",
            Self::Explosion => "Explosion in a box",
            Self::Candle => "Candle",
            Self::Chimney => "Chimney",
        }
    }

    /// Name of the matching scene file and menu entry.
    pub fn name(self) -> &'static str {
        match self {
            Self::Plume => "plume",
            Self::Explosion => "explosion",
            Self::Candle => "candle",
            Self::Chimney => "chimney",
        }
    }

    /// A second, smoke-only source above the candle flame.
    pub fn extra_source(self, _frame: u64) -> Option<SourceFrame> {
        match self {
            Self::Candle => Some(SourceFrame {
                heat: 0.15,
                noise: 0.05,
                radius: 0.025,
                origin: [0.0, -0.25, 0.0],
                axis: 0,
            }),
            _ => None,
        }
    }

    /// Burner values for a frame. The explosion is strong for eight frames,
    /// then its heat and radius shrink to a small burning remnant.
    pub fn source(self, frame: u64) -> SourceFrame {
        match self {
            Self::Plume => SourceFrame {
                heat: 0.5,
                noise: 0.65,
                radius: 0.07,
                origin: [0.0, -1.05, 0.0],
                axis: 0,
            },
            Self::Explosion => {
                if frame < 8 {
                    SourceFrame {
                        heat: 5.0,
                        noise: 1.25,
                        radius: 0.13,
                        origin: [0.0; 3],
                        axis: 0,
                    }
                } else {
                    let t = ((frame - 8) as f32 / 40.0).clamp(0.0, 1.0);
                    SourceFrame {
                        heat: 3.0 - 1.8 * t,
                        noise: 1.0 - 0.6 * t,
                        radius: 0.10 - 0.06 * t,
                        origin: [0.0; 3],
                        axis: 0,
                    }
                }
            }
            Self::Candle => SourceFrame {
                heat: 1.8,
                noise: 0.05,
                radius: 0.10,
                origin: [0.0, -0.62, 0.0],
                axis: 0,
            },
            Self::Chimney => SourceFrame {
                heat: 1.6,
                noise: 0.20,
                radius: 0.10,
                origin: [-0.72, -0.70, 0.0],
                axis: 1,
            },
        }
    }

    /// Real simulation values for this scene.
    pub fn params(self) -> SimParams {
        let base = SimParams::default();
        match self {
            Self::Plume => SimParams {
                // Two substeps apply the buoyancy force and move the density
                // inside one solver step, so a panel drag shows in one frame.
                substeps: 2,
                buoyancy: 1.6,
                vorticity: 1.5,
                cooling: 0.7,
                gravity: [0.0, 0.0, 0.0],
                turbulence: 2.5,
                pressure_iterations: 16,
                burner_holes: 3,
                burner_spacing: 0.18,
                confinement: 1.5,
                ..base
            },
            Self::Explosion => SimParams {
                substeps: 2,
                buoyancy: 0.4,
                vorticity: 3.5,
                cooling: 0.2,
                gravity: [0.0, 0.0, 0.0],
                turbulence: 5.0,
                velocity_damping: 0.9,
                pressure_iterations: 24,
                burner_holes: 12,
                burner_spacing: 0.12,
                confinement: 3.5,
                ..base
            },
            Self::Candle => SimParams {
                substeps: 2,
                buoyancy: 0.015,
                vorticity: 1.2,
                cooling: 1.0,
                gravity: [0.0, 0.0, 0.0],
                turbulence: 0.05,
                velocity_damping: 4.0,
                pressure_iterations: 20,
                burner_holes: 1,
                burner_spacing: 0.10,
                confinement: 0.5,
                turbulence_seed: 7,
                ..base
            },
            Self::Chimney => SimParams {
                substeps: 2,
                buoyancy: 2.0,
                vorticity: 1.5,
                cooling: 0.10,
                density_dissipation: 0.0,
                wind: [0.15, 0.0, -0.10],
                gravity: [0.0, 0.0, 0.0],
                turbulence: 1.0,
                velocity_damping: 0.1,
                pressure_iterations: 18,
                burner_holes: 1,
                burner_spacing: 0.50,
                confinement: 1.2,
                turbulence_seed: 12345,
                ..base
            },
        }
    }

    /// Real render values for this scene.
    pub fn render(self) -> RenderKnobs {
        match self {
            Self::Plume => RenderKnobs {
                exposure: 2.4,
                white_point: 6.0,
                bloom: 0.12,
                bloom_threshold: 1.0,
                smoke_sigma: 7.5,
                emission: 0.0,
                fire_threshold: 2.0,
                detail: 1.0,
                iso_threshold: 0.35,
            },
            Self::Explosion => RenderKnobs {
                exposure: 1.8,
                white_point: 6.0,
                bloom: 0.18,
                bloom_threshold: 0.8,
                smoke_sigma: 5.0,
                emission: 1.0,
                fire_threshold: 0.8,
                detail: 1.0,
                iso_threshold: 0.35,
            },
            Self::Candle => RenderKnobs {
                exposure: 2.0,
                white_point: 6.0,
                bloom: 0.25,
                bloom_threshold: 0.6,
                smoke_sigma: 8.0,
                emission: 2.2,
                fire_threshold: 0.4,
                detail: 1.0,
                iso_threshold: 0.35,
            },
            Self::Chimney => RenderKnobs {
                exposure: 2.0,
                white_point: 6.0,
                bloom: 0.10,
                bloom_threshold: 1.0,
                smoke_sigma: 5.5,
                emission: 0.0,
                fire_threshold: 2.0,
                detail: 1.0,
                iso_threshold: 0.35,
            },
        }
    }
}

/// Render values the panel owns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderKnobs {
    /// Exposure in stops before tone mapping.
    pub exposure: f32,
    /// Input value that maps to white.
    pub white_point: f32,
    /// Bloom strength added before tone mapping.
    pub bloom: f32,
    /// Luminance above which bloom starts.
    pub bloom_threshold: f32,
    /// Extinction per unit of density per metre.
    pub smoke_sigma: f32,
    /// Blackbody emission multiplier.
    pub emission: f32,
    /// Temperature at which emission starts.
    pub fire_threshold: f32,
    /// Multiplier on primary raymarch steps.
    pub detail: f32,
    /// Density threshold of the isosurface pass, 0 to 1.
    pub iso_threshold: f32,
}

impl Default for RenderKnobs {
    fn default() -> Self {
        ScenePreset::Plume.render()
    }
}

/// The state the panel edits and reads.
#[derive(Clone, Debug)]
pub struct UiState {
    /// Live solver values.
    pub sim: SimParams,
    /// Live render values.
    pub render: RenderKnobs,
    /// The graded look of the viewport. `LookSettings::legacy()` draws the old
    /// look.
    pub look: openember_render::LookSettings,
    /// Selected grid.
    pub resolution: Resolution,
    /// Selected scene.
    pub preset: ScenePreset,
    /// Name of the loaded graph document, shown instead of the preset name.
    pub scene_label: Option<String>,
    /// True while the simulation advances every frame.
    pub playing: bool,
    /// Steps taken since the scene was built.
    pub frame: u64,
    /// Simulated seconds since the scene was built.
    pub elapsed: f64,
    /// Camera yaw in radians.
    pub yaw: f32,
    /// Camera pitch in radians.
    pub pitch: f32,
    /// Camera distance multiplier.
    pub zoom: f32,
    /// Lens focal length in millimetres.
    pub focal_length: f32,
    /// Lens aperture. Zero is a pinhole, so nothing is blurred.
    pub aperture: f32,
    /// True while the preview camera circles the volume.
    pub auto_orbit: bool,
    /// Multiplier on primary raymarch steps.
    pub detail: f32,
    /// Accumulated render samples while paused.
    pub samples: u32,
    /// Substeps the solver chose on the last step.
    pub substeps: u32,
    /// Mean solver step time over the last 30 steps, in milliseconds.
    pub step_ms: f32,
    /// Largest grid memory the device can hold, in bytes. Zero means unknown,
    /// so no size is called out as too large.
    pub gpu_budget: u64,
    /// The bytes a cell the solver measured on the device. Zero means the
    /// solver has not counted yet, so the list uses [`GRID_BYTES_PER_CELL`].
    pub bytes_per_cell: f64,
    /// Slowest of those steps, in milliseconds.
    pub max_step_ms: f32,
    /// Wall time of the last whole frame, in milliseconds.
    pub frame_ms: f32,
    /// Cells the solver visits per second at the current step time.
    pub cells_per_s: f32,
    /// Where the details tab starts scrolled, in points. Zero keeps it at the
    /// top; a capture sets it to bring a lower row into the picture.
    pub details_scroll: f32,
    touched: Vec<&'static str>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            sim: SimParams::default(),
            render: RenderKnobs::default(),
            look: openember_render::LookSettings::legacy(),
            resolution: Resolution::Final,
            preset: ScenePreset::Plume,
            scene_label: None,
            playing: true,
            frame: 0,
            elapsed: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
            focal_length: 50.0,
            aperture: 0.5,
            auto_orbit: false,
            detail: 1.0,
            samples: 0,
            substeps: 1,
            gpu_budget: 0,
            bytes_per_cell: 0.0,
            step_ms: 0.0,
            max_step_ms: 0.0,
            frame_ms: 0.0,
            cells_per_s: 0.0,
            details_scroll: 0.0,
            touched: Vec::new(),
        }
    }
}

impl UiState {
    /// Controls built during the last `show` call. Used by the headless test
    /// that proves every parameter has a widget.
    pub fn touched(&self) -> &[&'static str] {
        &self.touched
    }

    fn touch(&mut self, id: &'static str) {
        self.touched.push(id);
    }

    fn reset_view(&mut self) {
        self.yaw = 0.0;
        self.pitch = 0.0;
        self.zoom = 1.0;
    }
}

/// What the app must do after one panel pass.
#[derive(Clone, Copy, Debug)]
pub struct UiOutput {
    /// Area left for the 3D viewport, in logical points.
    pub viewport: Rect,
    /// A single step was requested this frame.
    pub step: bool,
}

impl Default for UiOutput {
    fn default() -> Self {
        Self {
            viewport: Rect::NOTHING,
            step: false,
        }
    }
}

/// Keys to show on the transport buttons, filled from the app's key map, so a
/// button names the key that does the same thing.
#[derive(Clone, Debug, Default)]
pub struct KeyTips {
    /// Tip of the play and pause button.
    pub play: String,
    /// Tip of the step button.
    pub step: String,
}

/// Draws the panel and handles the viewport camera.
///
/// Keys are owned by the app's one key map, so this function reads none.
pub fn show(ui: &mut Ui, state: &mut UiState, adapter_name: &str, tips: &KeyTips) -> UiOutput {
    state.touched.clear();
    let mut output = UiOutput::default();

    let screen = ui.available_rect_before_wrap();
    let margin = theme::SPACE_8 as i8;
    let panel = egui::Panel::left("openember_panel")
        .exact_size(PANEL_WIDTH)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(theme::surface())
                .stroke(egui::Stroke::new(1.0, theme::PANEL_EDGE))
                .inner_margin(egui::Margin {
                    left: margin,
                    right: margin,
                    top: 0,
                    bottom: margin,
                }),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.heading("OpenEmber");
                    ui.label("Smoke, fire and explosions in a box.");
                    ui.separator();

                    preset_menu(ui, state);
                    transport(ui, state, &mut output, tips);
                    ui.separator();
                    inspector(ui, state);
                    ui.separator();
                    ui.label(egui::RichText::new(format!("GPU: {adapter_name}")).small());
                    ui.label(
                        egui::RichText::new(
                            "Space play · Z next frame · R reset · Settings ▸ Shortcuts",
                        )
                        .small(),
                    );
                    ui.add_space(6.0);
                });
        });

    let viewport = Rect::from_min_max(
        egui::pos2(panel.response.rect.max.x, screen.min.y),
        screen.max,
    );
    output.viewport = viewport;
    camera(ui, state, viewport);
    output
}

/// The parameter rows of the node info panel: every group, in order.
///
/// No scroll area and no header here, so both the old side panel and the node
/// info panel of the window can show the same rows.
pub fn inspector(ui: &mut Ui, state: &mut UiState) {
    simulation_group(ui, state);
    forces_group(ui, state);
    turbulence_group(ui, state);
    combustion_group(ui, state);
    fire_group(ui, state);
    advection_group(ui, state);
    projection_group(ui, state);
    render_group(ui, state);
}

/// The scrollable body of the node info panel.
pub fn node_info(ui: &mut Ui, state: &mut UiState) {
    egui::ScrollArea::vertical()
        .id_salt("openember_node_info")
        .auto_shrink([false, false])
        .vertical_scroll_offset(state.details_scroll)
        .show(ui, |ui| inspector(ui, state));
}

fn preset_menu(ui: &mut Ui, state: &mut UiState) {
    let previous = state.preset;
    let selected = state
        .scene_label
        .clone()
        .unwrap_or_else(|| state.preset.label().to_string());
    egui::ComboBox::from_label("Scene")
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for preset in ScenePreset::ALL {
                ui.selectable_value(&mut state.preset, preset, preset.label());
            }
        });
    if state.preset != previous {
        state.scene_label = None;
        state.sim = state.preset.params();
        state.render = state.preset.render();
        state.reset_view();
    }
    ui.add_space(4.0);
}

fn transport(ui: &mut Ui, state: &mut UiState, output: &mut UiOutput, tips: &KeyTips) {
    ui.horizontal(|ui| {
        let label = if state.playing { "Pause" } else { "Play" };
        let play = if tips.play.is_empty() {
            "start or stop the simulation".to_string()
        } else {
            tips.play.clone()
        };
        if ui.button(label).on_hover_text(play).clicked() {
            state.playing = !state.playing;
        }
        let step = if tips.step.is_empty() {
            "one frame".to_string()
        } else {
            tips.step.clone()
        };
        if ui.button("Step").on_hover_text(step).clicked() {
            output.step = true;
        }
    });
    ui.label(format!("Frame {} · {:.2} s", state.frame, state.elapsed));
    if state.playing {
        ui.label(egui::RichText::new(format!("{} substeps", state.substeps)).small());
    }
    if !state.playing {
        ui.label(egui::RichText::new(format!("{} / 256 samples", state.samples)).small());
    }
}

/// The quality row: four levels that set resolution and substeps together.
fn quality_row(ui: &mut Ui, state: &mut UiState) {
    ui.label("Quality");
    ui.horizontal_wrapped(|ui| {
        for (label, cells, substeps, _) in QUALITY_LEVELS {
            let active = state.resolution.size() == cells && state.sim.substeps == substeps;
            let text = format!("{label} {cells}/{substeps}");
            if ui.selectable_label(active, text).clicked() {
                if let Some(resolution) = Resolution::of_size(cells) {
                    state.resolution = resolution;
                }
                state.sim.substeps = substeps;
                state.touch("quality");
            }
        }
    });
    let caption = QUALITY_LEVELS
        .iter()
        .find(|(_, cells, substeps, _)| {
            state.resolution.size() == *cells && state.sim.substeps == *substeps
        })
        .map(|(_, _, _, cost)| *cost)
        .unwrap_or("Custom: your own resolution and substeps");
    ui.label(
        egui::RichText::new(caption)
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
}

/// One line of measured timings, or dashes before the first step.
fn timing_line(state: &UiState) -> String {
    if state.step_ms <= 0.0 || !state.step_ms.is_finite() {
        return "step — ms · frame — ms · — Mcell/s".to_string();
    }
    let rate = state.cells_per_s;
    let cells = if rate >= 1.0e6 {
        format!("{:.1} Mcell/s", rate / 1.0e6)
    } else {
        format!("{:.0} kcell/s", rate / 1.0e3)
    };
    format!(
        "step {:.1} ms · frame {:.1} ms · {cells}",
        state.step_ms, state.frame_ms
    )
}

fn simulation_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Timing Control");
    let defaults = SimParams::default();
    drag_f32(
        ui,
        "dt (s)",
        &mut state.sim.dt,
        0.0005,
        0.001..=0.05,
        defaults.dt,
    );
    state.touch("dt");
    drag_u32(
        ui,
        "Substeps",
        &mut state.sim.substeps,
        1.0,
        1..=4,
        defaults.substeps,
    );
    state.touch("substeps");
    ui.checkbox(&mut state.sim.adaptive_substeps, "Adaptive (CFL)");
    state.touch("adaptive_substeps");
    quality_row(ui, state);
    ui.label("Grid size");
    for resolution in Resolution::ALL {
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut state.resolution,
                resolution,
                format!("{} {}³", resolution.label(), resolution.size()),
            );
            ui.label(
                egui::RichText::new(format!(
                    "{} cells · {}",
                    thousands(resolution.cells()),
                    resolution.memory_text()
                ))
                .small(),
            );
        });
    }
    // A size that needs more memory than the device allows says so before it
    // is picked, so a run that cannot start is not a surprise.
    if state.gpu_budget > 0
        && state.resolution.memory_bytes_at(state.bytes_per_cell) > state.gpu_budget
    {
        ui.label(
            egui::RichText::new(format!(
                "does not fit: needs {}, this device allows {}",
                state.resolution.memory_text_at(state.bytes_per_cell),
                memory_text(state.gpu_budget)
            ))
            .size(theme::FONT_SMALL)
            .color(theme::danger()),
        );
    }
    state.touch("resolution");
    ui.label(
        egui::RichText::new(timing_line(state))
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
    );
    if reset {
        let defaults = SimParams::default();
        state.sim.dt = defaults.dt;
        state.sim.substeps = defaults.substeps;
        state.sim.adaptive_substeps = defaults.adaptive_substeps;
        state.resolution = Resolution::Final;
    }
    ui.add_space(4.0);
}

fn forces_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Forces");
    let defaults = SimParams::default();
    drag_f32(
        ui,
        "Buoyancy",
        &mut state.sim.buoyancy,
        0.02,
        -10.0..=10.0,
        defaults.buoyancy,
    );
    state.touch("buoyancy");
    drag_f32(
        ui,
        "Vorticity",
        &mut state.sim.vorticity,
        0.02,
        0.0..=5.0,
        defaults.vorticity,
    );
    state.touch("vorticity");
    let gravity_defaults = defaults.gravity;
    for (index, axis) in ["x", "y", "z"].into_iter().enumerate() {
        drag_f32(
            ui,
            &format!("Gravity {axis}"),
            &mut state.sim.gravity[index],
            0.05,
            -20.0..=20.0,
            gravity_defaults[index],
        );
    }
    state.touch("gravity");
    let wind_defaults = defaults.wind;
    for (index, axis) in ["x", "y", "z"].into_iter().enumerate() {
        drag_f32(
            ui,
            &format!("Wind {axis}"),
            &mut state.sim.wind[index],
            0.02,
            -5.0..=5.0,
            wind_defaults[index],
        );
    }
    state.touch("wind");
    if reset {
        let defaults = SimParams::default();
        state.sim.buoyancy = defaults.buoyancy;
        state.sim.vorticity = defaults.vorticity;
        state.sim.gravity = defaults.gravity;
        state.sim.wind = defaults.wind;
    }
    ui.add_space(4.0);
}

fn turbulence_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Turbulence");
    let defaults = SimParams::default();
    drag_f32(
        ui,
        "Strength",
        &mut state.sim.turbulence,
        0.02,
        0.0..=10.0,
        defaults.turbulence,
    );
    state.touch("turbulence");
    drag_u32(
        ui,
        "Seed",
        &mut state.sim.turbulence_seed,
        1.0,
        0..=u32::MAX,
        defaults.turbulence_seed,
    );
    state.touch("turbulence_seed");
    // The eddies the grid cannot hold, applied after advection. Zero strength
    // leaves a project exactly as it was.
    drag_f32(
        ui,
        "Sub-grid strength",
        &mut state.sim.subgrid_strength,
        0.02,
        0.0..=10.0,
        defaults.subgrid_strength,
    );
    state.touch("subgrid_strength");
    drag_f32(
        ui,
        "Sub-grid scale (cells)",
        &mut state.sim.subgrid_scale,
        0.1,
        1.0..=64.0,
        defaults.subgrid_scale,
    );
    state.touch("subgrid_scale");
    if reset {
        let defaults = SimParams::default();
        state.sim.turbulence = defaults.turbulence;
        state.sim.turbulence_seed = defaults.turbulence_seed;
        state.sim.subgrid_strength = defaults.subgrid_strength;
        state.sim.subgrid_scale = defaults.subgrid_scale;
    }
    ui.add_space(4.0);
}

fn combustion_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Combustion and cooling");
    let defaults = SimParams::default();
    drag_f32(
        ui,
        "Ignition",
        &mut state.sim.ignition_temperature,
        0.02,
        0.0..=10.0,
        defaults.ignition_temperature,
    );
    state.touch("ignition_temperature");
    drag_f32(
        ui,
        "Cooling",
        &mut state.sim.cooling,
        0.02,
        0.0..=5.0,
        defaults.cooling,
    );
    state.touch("cooling");
    drag_f32(
        ui,
        "Ambient",
        &mut state.sim.ambient_temperature,
        0.02,
        -1.0..=5.0,
        defaults.ambient_temperature,
    );
    state.touch("ambient_temperature");
    drag_f32(
        ui,
        "Density loss",
        &mut state.sim.density_dissipation,
        0.01,
        0.0..=5.0,
        defaults.density_dissipation,
    );
    state.touch("density_dissipation");
    drag_f32(
        ui,
        "Velocity damping",
        &mut state.sim.velocity_damping,
        0.01,
        0.0..=5.0,
        defaults.velocity_damping,
    );
    state.touch("velocity_damping");
    if reset {
        let defaults = SimParams::default();
        state.sim.ignition_temperature = defaults.ignition_temperature;
        state.sim.cooling = defaults.cooling;
        state.sim.ambient_temperature = defaults.ambient_temperature;
        state.sim.density_dissipation = defaults.density_dissipation;
        state.sim.velocity_damping = defaults.velocity_damping;
    }
    ui.add_space(4.0);
}

fn fire_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Fire");
    let preset = state.preset.params();
    drag_u32(
        ui,
        "Burner holes",
        &mut state.sim.burner_holes,
        0.2,
        1..=12,
        preset.burner_holes,
    );
    state.touch("burner_holes");
    drag_f32(
        ui,
        "Hole spacing (m)",
        &mut state.sim.burner_spacing,
        0.005,
        0.05..=0.60,
        preset.burner_spacing,
    );
    state.touch("burner_spacing");
    drag_f32(
        ui,
        "Confinement",
        &mut state.sim.confinement,
        0.05,
        0.0..=10.0,
        preset.confinement,
    );
    state.touch("confinement");
    if reset {
        let defaults = state.preset.params();
        state.sim.burner_holes = defaults.burner_holes;
        state.sim.burner_spacing = defaults.burner_spacing;
        state.sim.confinement = defaults.confinement;
    }
    ui.add_space(4.0);
}

fn advection_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Advection");
    ui.checkbox(&mut state.sim.mac_cormack, "MacCormack correction");
    state.touch("mac_cormack");
    if reset {
        state.sim.mac_cormack = SimParams::default().mac_cormack;
    }
    ui.add_space(4.0);
}

fn projection_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Projection");
    let defaults = SimParams::default();
    drag_u32(
        ui,
        "Jacobi iterations",
        &mut state.sim.pressure_iterations,
        1.0,
        1..=100,
        defaults.pressure_iterations,
    );
    state.touch("pressure_iterations");
    // The three named choices, on the row beside the count they write. A pair
    // of numbers no preset names lights none of them, so a project with its own
    // count still reads as its own.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let width = ui.max_rect().width();
        let label_width = (width * 0.22).clamp(70.0, 140.0);
        ui.add_sized(
            [label_width, 18.0],
            egui::Label::new(
                egui::RichText::new("Preset")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            )
            .truncate(),
        );
        let named = ProjectionPreset::from_settings(
            state.sim.pressure_iterations,
            state.sim.projection_relax,
        );
        for preset in ProjectionPreset::ALL {
            let active = named == Some(preset);
            if ui
                .selectable_label(active, preset.label())
                .on_hover_text(preset.summary())
                .clicked()
                && !active
            {
                preset.apply(&mut state.sim);
                state.touch("pressure_iterations");
                state.touch("projection_relax");
            }
        }
    });
    drag_f32(
        ui,
        "Relaxation",
        &mut state.sim.projection_relax,
        0.01,
        0.1..=1.0,
        defaults.projection_relax,
    );
    state.touch("projection_relax");
    if reset {
        state.sim.pressure_iterations = defaults.pressure_iterations;
        state.sim.projection_relax = defaults.projection_relax;
    }
    ui.add_space(4.0);
}

fn render_group(ui: &mut Ui, state: &mut UiState) {
    let reset = group_header(ui, "Color");
    let defaults = state.preset.render();
    slider(
        ui,
        "Exposure (stops)",
        &mut state.render.exposure,
        -2.0..=4.0,
        defaults.exposure,
    );
    state.touch("exposure");
    slider(
        ui,
        "Focal length (mm)",
        &mut state.focal_length,
        24.0..=120.0,
        50.0,
    );
    state.touch("focal_length");
    slider(ui, "Aperture", &mut state.aperture, 0.0..=1.0, 0.5);
    state.touch("aperture");
    slider(
        ui,
        "Iso threshold",
        &mut state.render.iso_threshold,
        0.0..=1.0,
        defaults.iso_threshold,
    );
    state.look.iso_threshold = state.render.iso_threshold;
    state.touch("iso_threshold");
    slider(
        ui,
        "White point",
        &mut state.render.white_point,
        1.0..=16.0,
        defaults.white_point,
    );
    state.touch("white_point");
    slider(
        ui,
        "Bloom",
        &mut state.render.bloom,
        0.0..=0.6,
        defaults.bloom,
    );
    state.touch("bloom");
    slider(
        ui,
        "Bloom threshold",
        &mut state.render.bloom_threshold,
        0.0..=4.0,
        defaults.bloom_threshold,
    );
    state.touch("bloom_threshold");
    slider(
        ui,
        "Smoke sigma",
        &mut state.render.smoke_sigma,
        0.0..=20.0,
        defaults.smoke_sigma,
    );
    state.touch("smoke_sigma");
    slider(
        ui,
        "Emission",
        &mut state.render.emission,
        0.0..=4.0,
        defaults.emission,
    );
    state.touch("emission");
    slider(
        ui,
        "Fire threshold",
        &mut state.render.fire_threshold,
        0.0..=5.0,
        defaults.fire_threshold,
    );
    state.touch("fire_threshold");
    slider(
        ui,
        "Detail",
        &mut state.render.detail,
        0.5..=2.0,
        defaults.detail,
    );
    state.touch("detail");
    let mut legacy = !state.look.enabled;
    if ui.checkbox(&mut legacy, "Legacy look").changed() {
        state.look.enabled = !legacy;
    }
    state.touch("legacy_look");
    let mut low = state.look.quality == 0;
    if ui.checkbox(&mut low, "Low quality").changed() {
        state.look.quality = u32::from(low);
    }
    state.touch("look_quality");
    if reset {
        state.render = state.preset.render();
        state.look = openember_render::LookSettings::legacy();
    }
    ui.add_space(4.0);
}

fn camera(ui: &mut Ui, state: &mut UiState, viewport: Rect) {
    if viewport.width() < 1.0 || viewport.height() < 1.0 {
        return;
    }
    let response = ui.interact(
        viewport,
        egui::Id::unique("openember_viewport"),
        Sense::drag(),
    );
    // The left button alone orbits. Alt pans, Ctrl zooms and Shift tilts, and
    // those three live in the app so they can move the camera target too.
    let plain = ui.input(|input| {
        !input.modifiers.alt
            && !input.modifiers.ctrl
            && !input.modifiers.command
            && !input.modifiers.shift
    });
    if response.dragged() && plain {
        let delta = response.drag_delta();
        state.yaw -= delta.x * 0.006;
        state.pitch = (state.pitch - delta.y * 0.006).clamp(-1.2, 1.2);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        ui.ctx().request_repaint();
    }
}

fn group_header(ui: &mut Ui, title: &str) -> bool {
    let mut reset = false;
    let spectrum = !theme::current(ui.ctx()).is_legacy();
    ui.horizontal(|ui| {
        if spectrum {
            ui.label(
                egui::RichText::new(title.to_uppercase())
                    .size(theme::FONT_LABEL)
                    .strong()
                    .color(theme::muted()),
            );
        } else {
            ui.strong(title);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            reset = ui.small_button("Reset").clicked();
        });
    });
    if spectrum {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
        ui.painter().hline(
            rect.x_range(),
            rect.center().y,
            egui::Stroke::new(1.0, theme::line()),
        );
    }
    reset
}

/// One inspector row: the label, a small slider, a number field, and the
/// reset and randomise icons.
#[allow(clippy::too_many_arguments)]
fn value_row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: RangeInclusive<f32>,
    default: f32,
) {
    if !details::row_visible(ui, label) {
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let width = ui.max_rect().width();
        let label_width = (width * 0.22).clamp(70.0, 140.0);
        ui.add_sized(
            [label_width, 18.0],
            egui::Label::new(
                egui::RichText::new(label)
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            )
            .truncate(),
        );
        let icons = 46.0;
        let middle = (width - label_width - icons - 8.0).max(60.0);
        let number = (middle * 0.34).clamp(44.0, 66.0);
        let slider_width = (middle - number - 4.0).max(30.0);
        ui.add_sized(
            [slider_width, 18.0],
            egui::Slider::new(value, range.clone()).show_value(false),
        );
        ui.add_sized(
            [number, 18.0],
            egui::DragValue::new(value)
                .speed(speed)
                .range(range.clone()),
        );
        if ui
            .small_button("↺")
            .on_hover_text("reset this value")
            .clicked()
        {
            *value = default;
        }
        if ui
            .small_button("⚄")
            .on_hover_text("randomise this value")
            .clicked()
        {
            *value = random_in(&range, label, ui);
        }
        details::chip(ui, label);
        details::arrived(ui, label);
    });
}

fn drag_f32(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: RangeInclusive<f32>,
    default: f32,
) {
    value_row(ui, label, value, speed, range, default);
}

fn drag_u32(
    ui: &mut Ui,
    label: &str,
    value: &mut u32,
    speed: f32,
    range: RangeInclusive<u32>,
    default: u32,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let width = ui.max_rect().width();
        let label_width = (width * 0.22).clamp(70.0, 140.0);
        ui.add_sized(
            [label_width, 18.0],
            egui::Label::new(
                egui::RichText::new(label)
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            )
            .truncate(),
        );
        ui.add(
            egui::DragValue::new(value)
                .speed(speed)
                .range(range.clone()),
        );
        if ui
            .small_button("↺")
            .on_hover_text("reset this value")
            .clicked()
        {
            *value = default;
        }
        if ui
            .small_button("⚄")
            .on_hover_text("randomise this value")
            .clicked()
        {
            let span = range.end().saturating_sub(*range.start());
            *value = *range.start() + (random_unit(label, ui) * span as f32) as u32;
        }
    });
}

fn slider(ui: &mut Ui, label: &str, value: &mut f32, range: RangeInclusive<f32>, default: f32) {
    value_row(ui, label, value, 0.01, range, default);
}

/// A number between 0 and 1, the same for one frame and one label.
fn random_unit(label: &str, ui: &Ui) -> f32 {
    let time = ui.input(|input| input.time);
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in label.bytes().chain(time.to_bits().to_ne_bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    ((hash >> 40) as f32) / 16_777_216.0
}

/// A random value inside a range.
fn random_in(range: &RangeInclusive<f32>, label: &str, ui: &Ui) -> f32 {
    let unit = random_unit(label, ui);
    range.start() + unit * (range.end() - range.start())
}

fn thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
