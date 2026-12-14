//! One keyboard map for the whole app, with the EmberGen bindings.
//!
//! Every command in [`Command`] has a default key, and [`KeyMap`] keeps the
//! binding of each one, so a rebound key is used by every part of the app that
//! asks this map. The map is saved with the app settings: one line a rebound
//! command, written as key text, for example `undo = Ctrl+Z`.
//!
//! The viewport mouse controls live in `camera::view_controls`, and the
//! Shortcuts window is [`window`].

use std::collections::BTreeMap;

use egui::Key;

/// One thing a key can ask the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Command {
    // Timeline
    PlayPause,
    Reset,
    NextFrame,
    PrevKey,
    NextKey,
    Loop,
    FramesSeconds,
    // Viewport views
    Unlit,
    SimulationView,
    BoundingBox,
    ShapesView,
    ParticlesView,
    Backplates,
    Manipulators,
    MoveTool,
    RotateTool,
    ScaleTool,
    QualityLow,
    QualityMedium,
    QualityHigh,
    // Camera
    FrameShape,
    Front,
    Right,
    Top,
    OrbitUp,
    OrbitDown,
    OrbitLeft,
    OrbitRight,
    PanUp,
    PanDown,
    PanLeft,
    PanRight,
    ZoomIn,
    ZoomOut,
    Roll,
    // Node graph and node details
    FitGraph,
    SearchGraph,
    ShowTree,
    SearchDetails,
    KeyFilter,
    RandomSeeds,
    // Palettes
    OpenCommands,
    OpenParameters,
    OpenProjects,
    // Project files
    NewProject,
    OpenProject,
    SaveProject,
    SaveProjectAs,
    // Edit and app
    Undo,
    Redo,
    RedoAlt,
    Delete,
    DeleteBack,
    Quit,
}

/// A group of commands, in the order the Shortcuts window lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// Transport and the timeline.
    Timeline,
    /// What the viewport shows.
    Viewport,
    /// The camera.
    Camera,
    /// The node graph and the node details.
    Graph,
    /// The project file.
    Project,
    /// Editing and the app.
    Edit,
}

impl Section {
    /// The sections in display order.
    pub const ALL: [Section; 6] = [
        Self::Timeline,
        Self::Viewport,
        Self::Camera,
        Self::Graph,
        Self::Project,
        Self::Edit,
    ];

    /// The heading of the section.
    pub fn label(self) -> &'static str {
        match self {
            Self::Timeline => "Timeline",
            Self::Viewport => "Viewport",
            Self::Camera => "Camera",
            Self::Graph => "Node graph",
            Self::Project => "Project",
            Self::Edit => "Edit",
        }
    }
}

impl Command {
    /// Every command, in list order.
    pub const ALL: [Command; 54] = [
        Self::PlayPause,
        Self::Reset,
        Self::NextFrame,
        Self::PrevKey,
        Self::NextKey,
        Self::Loop,
        Self::FramesSeconds,
        Self::Unlit,
        Self::SimulationView,
        Self::BoundingBox,
        Self::ShapesView,
        Self::ParticlesView,
        Self::Backplates,
        Self::Manipulators,
        Self::MoveTool,
        Self::RotateTool,
        Self::ScaleTool,
        Self::QualityLow,
        Self::QualityMedium,
        Self::QualityHigh,
        Self::FrameShape,
        Self::Front,
        Self::Right,
        Self::Top,
        Self::OrbitUp,
        Self::OrbitDown,
        Self::OrbitLeft,
        Self::OrbitRight,
        Self::PanUp,
        Self::PanDown,
        Self::PanLeft,
        Self::PanRight,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Roll,
        Self::FitGraph,
        Self::SearchGraph,
        Self::ShowTree,
        Self::SearchDetails,
        Self::KeyFilter,
        Self::RandomSeeds,
        Self::OpenCommands,
        Self::OpenParameters,
        Self::OpenProjects,
        Self::NewProject,
        Self::OpenProject,
        Self::SaveProject,
        Self::SaveProjectAs,
        Self::Undo,
        Self::Redo,
        Self::RedoAlt,
        Self::Delete,
        Self::DeleteBack,
        Self::Quit,
    ];

    /// The name the command is saved under. It never changes.
    pub fn id(self) -> &'static str {
        match self {
            Self::PlayPause => "play_pause",
            Self::Reset => "reset",
            Self::NextFrame => "next_frame",
            Self::PrevKey => "prev_key",
            Self::NextKey => "next_key",
            Self::Loop => "loop",
            Self::FramesSeconds => "frames_seconds",
            Self::Unlit => "unlit",
            Self::SimulationView => "simulation_view",
            Self::BoundingBox => "bounding_box",
            Self::ShapesView => "shapes",
            Self::ParticlesView => "particles",
            Self::Backplates => "backplates",
            Self::Manipulators => "manipulators",
            Self::MoveTool => "move_tool",
            Self::RotateTool => "rotate_tool",
            Self::ScaleTool => "scale_tool",
            Self::QualityLow => "quality_low",
            Self::QualityMedium => "quality_medium",
            Self::QualityHigh => "quality_high",
            Self::FrameShape => "frame_shape",
            Self::Front => "front_view",
            Self::Right => "right_view",
            Self::Top => "top_view",
            Self::OrbitUp => "orbit_up",
            Self::OrbitDown => "orbit_down",
            Self::OrbitLeft => "orbit_left",
            Self::OrbitRight => "orbit_right",
            Self::PanUp => "pan_up",
            Self::PanDown => "pan_down",
            Self::PanLeft => "pan_left",
            Self::PanRight => "pan_right",
            Self::ZoomIn => "zoom_in",
            Self::ZoomOut => "zoom_out",
            Self::Roll => "roll",
            Self::FitGraph => "fit_graph",
            Self::SearchGraph => "search_graph",
            Self::ShowTree => "show_tree",
            Self::SearchDetails => "search_details",
            Self::KeyFilter => "key_filter",
            Self::RandomSeeds => "random_seeds",
            Self::OpenCommands => "command_palette",
            Self::OpenParameters => "parameter_palette",
            Self::OpenProjects => "project_palette",
            Self::NewProject => "new_project",
            Self::OpenProject => "open_project",
            Self::SaveProject => "save_project",
            Self::SaveProjectAs => "save_project_as",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::RedoAlt => "redo_alt",
            Self::Delete => "delete",
            Self::DeleteBack => "delete_back",
            Self::Quit => "quit",
        }
    }

    /// The command name in the Shortcuts window, in EmberGen's wording.
    pub fn label(self) -> &'static str {
        match self {
            Self::PlayPause => "Play / Pause",
            Self::Reset => "Reset",
            Self::NextFrame => "Next frame",
            Self::PrevKey => "Previous key",
            Self::NextKey => "Next key",
            Self::Loop => "Toggle loop",
            Self::FramesSeconds => "Frames / seconds",
            Self::Unlit => "Unlit",
            Self::SimulationView => "Simulation",
            Self::BoundingBox => "Bounding box",
            Self::ShapesView => "Shapes",
            Self::ParticlesView => "Particles",
            Self::Backplates => "Backplates",
            Self::Manipulators => "Manipulators",
            Self::MoveTool => "Move",
            Self::RotateTool => "Rotate",
            Self::ScaleTool => "Scale",
            Self::QualityLow => "Low quality",
            Self::QualityMedium => "Medium quality",
            Self::QualityHigh => "High quality",
            Self::FrameShape => "Frame active shape",
            Self::Front => "Front view",
            Self::Right => "Right view",
            Self::Top => "Top view",
            Self::OrbitUp => "Orbit up",
            Self::OrbitDown => "Orbit down",
            Self::OrbitLeft => "Orbit left",
            Self::OrbitRight => "Orbit right",
            Self::PanUp => "Pan up",
            Self::PanDown => "Pan down",
            Self::PanLeft => "Pan left",
            Self::PanRight => "Pan right",
            Self::ZoomIn => "Zoom in",
            Self::ZoomOut => "Zoom out",
            Self::Roll => "Roll",
            Self::FitGraph => "Fit graph to view",
            Self::SearchGraph => "Search the node graph",
            Self::ShowTree => "Toggle the node tree",
            Self::SearchDetails => "Search the node details",
            Self::KeyFilter => "Keyed rows only",
            Self::RandomSeeds => "Randomize seeds",
            Self::OpenCommands => "Command palette",
            Self::OpenParameters => "Parameter palette",
            Self::OpenProjects => "Project palette",
            Self::NewProject => "New project",
            Self::OpenProject => "Open project",
            Self::SaveProject => "Save project",
            Self::SaveProjectAs => "Save project as",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::RedoAlt => "Redo (second key)",
            Self::Delete => "Delete",
            Self::DeleteBack => "Delete (Backspace)",
            Self::Quit => "Quit",
        }
    }

    /// One line on what the command does, for the palette search and the row
    /// under the name.
    pub fn purpose(self) -> &'static str {
        match self {
            Self::PlayPause => "play or pause the simulation timeline",
            Self::Reset => "jump back to frame zero",
            Self::NextFrame => "step the simulation one frame",
            Self::PrevKey => "jump to the previous keyframe",
            Self::NextKey => "jump to the next keyframe",
            Self::Loop => "loop the playback range",
            Self::FramesSeconds => "switch the timeline between frames and seconds",
            Self::Unlit => "draw the volume without lighting",
            Self::SimulationView => "show the simulated density",
            Self::BoundingBox => "show the bounds of the simulation",
            Self::ShapesView => "show the shape outlines",
            Self::ParticlesView => "show the particle puffs in the viewport",
            Self::Backplates => "show the backplate images",
            Self::Manipulators => "show the transform gizmos",
            Self::MoveTool => "switch to the move tool",
            Self::RotateTool => "switch to the rotate tool",
            Self::ScaleTool => "switch to the scale tool",
            Self::QualityLow => "render at low quality",
            Self::QualityMedium => "render at medium quality",
            Self::QualityHigh => "render at high quality",
            Self::FrameShape => "frame the active shape in the camera",
            Self::Front => "look at the scene from the front",
            Self::Right => "look at the scene from the right",
            Self::Top => "look at the scene from the top",
            Self::OrbitUp => "orbit the camera up",
            Self::OrbitDown => "orbit the camera down",
            Self::OrbitLeft => "orbit the camera left",
            Self::OrbitRight => "orbit the camera right",
            Self::PanUp => "pan the camera up",
            Self::PanDown => "pan the camera down",
            Self::PanLeft => "pan the camera left",
            Self::PanRight => "pan the camera right",
            Self::ZoomIn => "zoom the camera in",
            Self::ZoomOut => "zoom the camera out",
            Self::Roll => "roll the camera",
            Self::FitGraph => "fit the node graph to the panel",
            Self::SearchGraph => "put the cursor in the node graph search",
            Self::ShowTree => "show or hide the node tree",
            Self::SearchDetails => "put the cursor in the node details search",
            Self::KeyFilter => "show only the keyed rows in the node details",
            Self::RandomSeeds => "randomize the seeds of every node",
            Self::OpenCommands => "search and run any command",
            Self::OpenParameters => "search a parameter on any node",
            Self::OpenProjects => "search and open a preset",
            Self::NewProject => "start a new project",
            Self::OpenProject => "open a .ember project file",
            Self::SaveProject => "save the project, with every setting in it",
            Self::SaveProjectAs => "save the project to another file",
            Self::Undo => "undo the last graph change",
            Self::Redo | Self::RedoAlt => "redo the last graph change",
            Self::Delete | Self::DeleteBack => "delete the selected nodes",
            Self::Quit => "close OpenEmber",
        }
    }

    /// The section the command is listed under.
    pub fn section(self) -> Section {
        match self {
            Self::PlayPause
            | Self::Reset
            | Self::NextFrame
            | Self::PrevKey
            | Self::NextKey
            | Self::Loop
            | Self::FramesSeconds => Section::Timeline,
            Self::Unlit
            | Self::SimulationView
            | Self::BoundingBox
            | Self::ShapesView
            | Self::ParticlesView
            | Self::Backplates
            | Self::Manipulators
            | Self::MoveTool
            | Self::RotateTool
            | Self::ScaleTool
            | Self::QualityLow
            | Self::QualityMedium
            | Self::QualityHigh => Section::Viewport,
            Self::FrameShape
            | Self::Front
            | Self::Right
            | Self::Top
            | Self::OrbitUp
            | Self::OrbitDown
            | Self::OrbitLeft
            | Self::OrbitRight
            | Self::PanUp
            | Self::PanDown
            | Self::PanLeft
            | Self::PanRight
            | Self::ZoomIn
            | Self::ZoomOut
            | Self::Roll => Section::Camera,
            Self::FitGraph
            | Self::SearchGraph
            | Self::ShowTree
            | Self::SearchDetails
            | Self::KeyFilter
            | Self::RandomSeeds => Section::Graph,
            Self::OpenCommands | Self::OpenParameters | Self::OpenProjects => Section::Graph,
            Self::NewProject | Self::OpenProject | Self::SaveProject | Self::SaveProjectAs => {
                Section::Project
            }
            Self::Undo
            | Self::Redo
            | Self::RedoAlt
            | Self::Delete
            | Self::DeleteBack
            | Self::Quit => Section::Edit,
        }
    }

    /// The EmberGen key of the command.
    pub fn default_binding(self) -> Binding {
        let plain = |key| Binding {
            key,
            ctrl: false,
            shift: false,
            alt: false,
        };
        let ctrl = |key| Binding {
            ctrl: true,
            ..plain(key)
        };
        let shift = |key| Binding {
            shift: true,
            ..plain(key)
        };
        let ctrl_shift = |key| Binding {
            ctrl: true,
            shift: true,
            ..plain(key)
        };
        match self {
            Self::PlayPause => plain(Key::Space),
            Self::Reset => plain(Key::R),
            Self::NextFrame => plain(Key::Z),
            Self::PrevKey => plain(Key::ArrowLeft),
            Self::NextKey => plain(Key::ArrowRight),
            Self::Loop => plain(Key::L),
            Self::FramesSeconds => shift(Key::F),
            Self::Unlit => plain(Key::U),
            Self::SimulationView => plain(Key::M),
            Self::BoundingBox => plain(Key::B),
            Self::ShapesView => plain(Key::H),
            Self::ParticlesView => plain(Key::P),
            Self::Backplates => shift(Key::B),
            Self::Manipulators => shift(Key::Q),
            // egui reads the number row and the numpad as the same key, so the
            // three transform tools take Shift and the numpad block keeps 1 to
            // 9 for the camera, as EmberGen does.
            Self::MoveTool => shift(Key::Num8),
            Self::RotateTool => shift(Key::Num9),
            Self::ScaleTool => shift(Key::Num0),
            Self::QualityLow => ctrl(Key::Num1),
            Self::QualityMedium => ctrl(Key::Num2),
            Self::QualityHigh => ctrl(Key::Num3),
            Self::FrameShape => plain(Key::T),
            Self::Front => plain(Key::Num1),
            Self::Right => plain(Key::Num3),
            Self::Top => plain(Key::Num7),
            Self::OrbitUp => plain(Key::Num8),
            Self::OrbitDown => plain(Key::Num2),
            Self::OrbitLeft => plain(Key::Num4),
            Self::OrbitRight => plain(Key::Num6),
            // Ctrl+1 to Ctrl+3 pick the render quality, which EmberGen puts on
            // the numpad. The numpad cannot be told from the number row here,
            // so pan takes Ctrl+Shift instead, next to the other camera keys.
            Self::PanUp => ctrl_shift(Key::Num8),
            Self::PanDown => ctrl_shift(Key::Num2),
            Self::PanLeft => ctrl_shift(Key::Num4),
            Self::PanRight => ctrl_shift(Key::Num6),
            Self::ZoomIn => plain(Key::Plus),
            Self::ZoomOut => plain(Key::Minus),
            Self::Roll => plain(Key::Num9),
            // EmberGen frames the selection in the node graph with F, and
            // keeps the search boxes on Ctrl+F, as every other tool does.
            Self::FitGraph => plain(Key::F),
            Self::SearchGraph => ctrl(Key::F),
            Self::ShowTree => ctrl(Key::B),
            Self::SearchDetails => Binding {
                key: Key::F,
                ctrl: true,
                shift: true,
                alt: false,
            },
            Self::KeyFilter => ctrl(Key::K),
            // EmberGen saves a project with Ctrl+S, so the random seeds moved
            // to Ctrl+Shift+R, next to Redo.
            Self::RandomSeeds => Binding {
                key: Key::R,
                ctrl: true,
                shift: true,
                alt: false,
            },
            // The three palettes use the EmberGen keys.
            Self::OpenCommands => ctrl(Key::Enter),
            Self::OpenParameters => ctrl(Key::P),
            Self::OpenProjects => Binding {
                key: Key::O,
                ctrl: true,
                shift: true,
                alt: false,
            },
            // The project keys, as EmberGen binds them.
            Self::NewProject => ctrl_shift(Key::N),
            Self::OpenProject => ctrl(Key::O),
            Self::SaveProject => ctrl(Key::S),
            Self::SaveProjectAs => ctrl_shift(Key::S),
            Self::Undo => ctrl(Key::Z),
            Self::Redo => ctrl(Key::Y),
            Self::RedoAlt => Binding {
                key: Key::Z,
                ctrl: true,
                shift: true,
                alt: false,
            },
            Self::Delete => plain(Key::Delete),
            Self::DeleteBack => plain(Key::Backspace),
            Self::Quit => ctrl(Key::Q),
        }
    }
}

/// One key with the modifiers it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    /// The key itself.
    pub key: Key,
    /// Ctrl, or Command on a Mac.
    pub ctrl: bool,
    /// Shift.
    pub shift: bool,
    /// Alt.
    pub alt: bool,
}

impl Binding {
    /// The binding as text, for example `Ctrl+Shift+Z`.
    pub fn label(self) -> String {
        let mut text = String::new();
        if self.ctrl {
            text.push_str("Ctrl+");
        }
        if self.shift {
            text.push_str("Shift+");
        }
        if self.alt {
            text.push_str("Alt+");
        }
        text.push_str(key_label(self.key));
        text
    }
}

/// Every key the settings file can name, with its text.
const NAMED_KEYS: &[(Key, &str)] = &[
    (Key::Space, "Space"),
    (Key::Enter, "Enter"),
    (Key::Tab, "Tab"),
    (Key::Escape, "Escape"),
    (Key::Backspace, "Backspace"),
    (Key::Delete, "Delete"),
    (Key::Insert, "Insert"),
    (Key::Home, "Home"),
    (Key::End, "End"),
    (Key::PageUp, "PageUp"),
    (Key::PageDown, "PageDown"),
    (Key::ArrowUp, "Up"),
    (Key::ArrowDown, "Down"),
    (Key::ArrowLeft, "Left"),
    (Key::ArrowRight, "Right"),
    (Key::Num0, "0"),
    (Key::Num1, "1"),
    (Key::Num2, "2"),
    (Key::Num3, "3"),
    (Key::Num4, "4"),
    (Key::Num5, "5"),
    (Key::Num6, "6"),
    (Key::Num7, "7"),
    (Key::Num8, "8"),
    (Key::Num9, "9"),
    (Key::Plus, "+"),
    (Key::Minus, "-"),
    (Key::Equals, "="),
    (Key::Period, "."),
    (Key::Comma, ","),
    (Key::Slash, "/"),
    (Key::Backslash, "\\"),
    (Key::Colon, ":"),
    (Key::Semicolon, ";"),
    (Key::Quote, "'"),
    (Key::OpenBracket, "["),
    (Key::CloseBracket, "]"),
    (Key::Backtick, "`"),
    (Key::A, "A"),
    (Key::B, "B"),
    (Key::C, "C"),
    (Key::D, "D"),
    (Key::E, "E"),
    (Key::F, "F"),
    (Key::G, "G"),
    (Key::H, "H"),
    (Key::I, "I"),
    (Key::J, "J"),
    (Key::K, "K"),
    (Key::L, "L"),
    (Key::M, "M"),
    (Key::N, "N"),
    (Key::O, "O"),
    (Key::P, "P"),
    (Key::Q, "Q"),
    (Key::R, "R"),
    (Key::S, "S"),
    (Key::T, "T"),
    (Key::U, "U"),
    (Key::V, "V"),
    (Key::W, "W"),
    (Key::X, "X"),
    (Key::Y, "Y"),
    (Key::Z, "Z"),
    (Key::F1, "F1"),
    (Key::F2, "F2"),
    (Key::F3, "F3"),
    (Key::F4, "F4"),
    (Key::F5, "F5"),
    (Key::F6, "F6"),
    (Key::F7, "F7"),
    (Key::F8, "F8"),
    (Key::F9, "F9"),
    (Key::F10, "F10"),
    (Key::F11, "F11"),
    (Key::F12, "F12"),
];

/// The name of a key in a tip or in the settings file.
pub fn key_label(key: Key) -> &'static str {
    NAMED_KEYS
        .iter()
        .find(|(named, _)| *named == key)
        .map(|(_, text)| *text)
        .unwrap_or("Key")
}

/// A key from the text in the settings file.
fn key_from_label(text: &str) -> Option<Key> {
    NAMED_KEYS
        .iter()
        .find(|(_, name)| name.eq_ignore_ascii_case(text))
        .map(|(key, _)| *key)
}

/// Text like `Ctrl+Shift+Z` to a binding.
pub fn parse_binding(text: &str) -> Option<Binding> {
    let mut binding = Binding {
        key: Key::Space,
        ctrl: false,
        shift: false,
        alt: false,
    };
    let mut rest = text.trim();
    loop {
        if let Some((head, tail)) = rest.split_once('+') {
            if tail.is_empty() {
                // A trailing `+` is the plus key itself.
                binding.key = Key::Plus;
                return Some(binding);
            }
            match head.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "cmd" | "command" => binding.ctrl = true,
                "shift" => binding.shift = true,
                "alt" | "option" => binding.alt = true,
                _ => return None,
            }
            rest = tail;
            continue;
        }
        binding.key = key_from_label(rest)?;
        return Some(binding);
    }
}

/// One row of the map: a command and the key it answers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// What the key does.
    pub command: Command,
    /// The key itself.
    pub binding: Binding,
}

/// The key of every command, with the EmberGen defaults until someone rebinds
/// one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyMap {
    rows: Vec<Row>,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            rows: Command::ALL
                .iter()
                .map(|command| Row {
                    command: *command,
                    binding: command.default_binding(),
                })
                .collect(),
        }
    }
}

impl KeyMap {
    /// Every row, in command order. The tests read it; the window draws the
    /// commands in their own order.
    #[cfg(test)]
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The key a command answers to.
    pub fn binding(&self, command: Command) -> Option<Binding> {
        self.rows
            .iter()
            .find(|row| row.command == command)
            .map(|row| row.binding)
    }

    /// The command a binding runs, if any.
    #[cfg(test)]
    pub fn command_for(&self, binding: Binding) -> Option<Command> {
        self.rows
            .iter()
            .find(|row| row.binding == binding)
            .map(|row| row.command)
    }

    /// Gives a command a new key. When another command already holds it, the
    /// two swap, so no command is left without a key.
    pub fn set(&mut self, command: Command, binding: Binding) {
        let Some(index) = self.rows.iter().position(|row| row.command == command) else {
            return;
        };
        let previous = self.rows[index].binding;
        if let Some(other) = self.rows.iter().position(|row| row.binding == binding) {
            self.rows[other].binding = previous;
        }
        self.rows[index].binding = binding;
    }

    /// Puts one command back on its EmberGen key.
    pub fn reset(&mut self, command: Command) {
        self.set(command, command.default_binding());
    }

    /// Puts every command back on its EmberGen key.
    pub fn reset_all(&mut self) {
        *self = Self::default();
    }

    /// True when the map is the EmberGen default.
    #[cfg(test)]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The commands whose key was pressed this frame.
    pub fn pressed(&self, ctx: &egui::Context) -> Vec<Command> {
        let mut commands = Vec::new();
        ctx.input(|input| {
            let ctrl = input.modifiers.ctrl || input.modifiers.command;
            let shift = input.modifiers.shift;
            let alt = input.modifiers.alt;
            for row in &self.rows {
                if (row.binding.ctrl == ctrl
                    && row.binding.shift == shift
                    && row.binding.alt == alt)
                    && input.key_pressed(row.binding.key)
                {
                    commands.push(row.command);
                }
            }
        });
        commands
    }

    /// The lines the settings file keeps: command id to key text. Only the
    /// commands that differ from the EmberGen default are written.
    pub fn to_settings(&self) -> BTreeMap<String, String> {
        self.rows
            .iter()
            .filter(|row| row.binding != row.command.default_binding())
            .map(|row| (row.command.id().to_string(), row.binding.label()))
            .collect()
    }

    /// Reads the saved lines over the defaults. An unknown command or a key
    /// this build cannot name keeps the default.
    pub fn from_settings(saved: &BTreeMap<String, String>) -> Self {
        let mut map = Self::default();
        for (id, text) in saved {
            let Some(command) = Command::ALL
                .iter()
                .find(|command| command.id() == id)
                .copied()
            else {
                continue;
            };
            if let Some(binding) = parse_binding(text) {
                map.set(command, binding);
            }
        }
        map
    }
}

/// The hover text of a button: what it does and the key that does it too.
pub fn tip(keys: &KeyMap, command: Command, action: &str) -> String {
    match keys.binding(command) {
        Some(binding) => format!("{action}  ({})", binding.label()),
        None => action.to_string(),
    }
}

/// What the Shortcuts window keeps between frames.
#[derive(Default)]
pub struct ShortcutsUi {
    /// True while the window is shown.
    pub open: bool,
    /// The search text.
    pub query: String,
    /// The command waiting for a new key.
    pub capture: Option<Command>,
}

/// Draws the Shortcuts window. Returns true when a key changed.
pub fn window(ctx: &egui::Context, state: &mut ShortcutsUi, keys: &mut KeyMap) -> bool {
    let mut changed = false;
    let mut open = state.open;
    egui::Window::new("Shortcuts")
        .open(&mut open)
        .default_size([560.0, 640.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.query)
                        .hint_text("search commands")
                        .desired_width(260.0),
                );
                if ui.button("Reset all to defaults").clicked() {
                    keys.reset_all();
                    changed = true;
                }
            });
            if state.capture.is_some() {
                ui.label(
                    egui::RichText::new("Press a key for the command, or Escape to cancel")
                        .color(openember_ui::theme::accent()),
                );
            }
            let query = state.query.to_lowercase();
            let list_height = (ui.available_height() - 8.0).max(120.0);
            egui::ScrollArea::vertical()
                .max_height(list_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for section in Section::ALL {
                        let rows: Vec<Command> = Command::ALL
                            .iter()
                            .copied()
                            .filter(|command| command.section() == section)
                            .filter(|command| {
                                query.is_empty()
                                    || command.label().to_lowercase().contains(&query)
                                    || keys.binding(*command).is_some_and(|binding| {
                                        binding.label().to_lowercase().contains(&query)
                                    })
                            })
                            .collect();
                        if rows.is_empty() {
                            continue;
                        }
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(section.label().to_uppercase())
                                .size(openember_ui::theme::FONT_LABEL)
                                .strong()
                                .color(openember_ui::theme::muted()),
                        );
                        for command in rows {
                            ui.horizontal(|ui| {
                                // A fixed column, so every key sits in line.
                                let (label_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(230.0, 20.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().text(
                                    label_rect.left_center(),
                                    egui::Align2::LEFT_CENTER,
                                    command.label(),
                                    egui::TextStyle::Body.resolve(ui.style()),
                                    openember_ui::theme::text(),
                                );
                                let text = if state.capture == Some(command) {
                                    "press a key…".to_string()
                                } else {
                                    keys.binding(command)
                                        .map(|binding| binding.label())
                                        .unwrap_or_else(|| "unset".to_string())
                                };
                                if ui
                                    .add_sized([120.0, 20.0], egui::Button::new(text))
                                    .on_hover_text("click, then press the new key")
                                    .clicked()
                                {
                                    state.capture = Some(command);
                                }
                                if ui.small_button("Reset").clicked() {
                                    keys.reset(command);
                                    state.capture = None;
                                    changed = true;
                                }
                            });
                        }
                    }
                });
        });
    state.open = open;
    if let Some(command) = state.capture {
        if let Some(binding) = captured_binding(ctx) {
            keys.set(command, binding);
            state.capture = None;
            changed = true;
        } else if ctx.input(|input| input.key_pressed(Key::Escape)) {
            state.capture = None;
        }
    }
    changed
}

/// The key the user pressed while the window waits for one.
fn captured_binding(ctx: &egui::Context) -> Option<Binding> {
    let mut found = None;
    ctx.input(|input| {
        for event in &input.events {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            {
                found = Some(Binding {
                    key: *key,
                    ctrl: modifiers.ctrl || modifiers.command,
                    shift: modifiers.shift,
                    alt: modifiers.alt,
                });
            }
        }
    });
    found
}

impl crate::app::State {
    /// Runs the commands of the keys pressed this frame. Every key of the app
    /// comes through here, so a rebound key works everywhere at once.
    pub(crate) fn handle_shortcuts(&mut self) {
        if self.shortcuts.capture.is_some() || self.egui_ctx.egui_wants_keyboard_input() {
            return;
        }
        // A delete that waits for an answer takes the keys, not the canvas.
        if self.project_manager.confirming() {
            return;
        }
        let commands = self.keys.pressed(&self.egui_ctx);
        for command in commands {
            self.run_shortcut(command);
        }
    }

    /// Writes the key map into the settings file.
    pub(crate) fn save_keys(&mut self) {
        self.library.settings.keys = self.keys.to_settings();
        self.library.save_settings();
    }

    pub(crate) fn run_shortcut(&mut self, command: Command) {
        match command {
            Command::PlayPause => self.ui.playing = !self.ui.playing,
            Command::Reset => self.seek(0),
            Command::NextFrame => {
                if let Err(error) = self.step_once() {
                    self.menu.message = Some(error.to_string());
                }
            }
            Command::PrevKey => self.jump_key(false),
            Command::NextKey => self.jump_key(true),
            Command::Loop => self.document.timeline.looping = !self.document.timeline.looping,
            Command::FramesSeconds => {
                self.timeline_ui.show_seconds = !self.timeline_ui.show_seconds;
            }
            Command::Undo => {
                let changed = self.canvas.undo(&mut self.document);
                self.canvas.status = if changed {
                    "undo".into()
                } else {
                    "nothing to undo".into()
                };
                self.canvas.edited |= changed;
                self.graph_dirty |= changed;
            }
            Command::Redo | Command::RedoAlt => {
                let changed = self.canvas.redo(&mut self.document);
                self.canvas.status = if changed {
                    "redo".into()
                } else {
                    "nothing to redo".into()
                };
                self.canvas.edited |= changed;
                self.graph_dirty |= changed;
            }
            Command::Delete | Command::DeleteBack => {
                if self.mode == crate::app::ViewMode::Graph {
                    crate::graph_canvas::keys::delete_selection(
                        &mut self.canvas,
                        &mut self.document,
                    );
                    self.graph_dirty |= self.canvas.edited;
                } else {
                    self.menu.message = Some("delete works on the node graph".into());
                }
            }
            Command::FitGraph => {
                self.mode = crate::app::ViewMode::Graph;
                if self.canvas.selection.is_empty() {
                    self.canvas_needs_fit = true;
                    self.canvas.status = "fit to view".into();
                } else {
                    crate::graph_toolbar::focus(&mut self.canvas, &self.document, self.graph_area);
                }
            }
            Command::SearchGraph => {
                self.mode = crate::app::ViewMode::Graph;
                self.graph_search_focus = true;
            }
            Command::ShowTree => {
                self.graph_tree_open = !self.graph_tree_open;
                let state = if self.graph_tree_open { "on" } else { "off" };
                self.canvas.status = format!("node tree {state}");
            }
            Command::SearchDetails => self.details_search_focus = true,
            Command::KeyFilter => {
                self.details_keys_only = !self.details_keys_only;
            }
            Command::RandomSeeds => {
                let values = crate::graph_toolbar::random_values();
                let changed = crate::graph_tree::randomise_seeds(&mut self.document.graph, &values);
                self.canvas.snapshot(&self.document);
                self.graph_dirty |= changed > 0;
                self.canvas.edited |= changed > 0;
                self.canvas.status = format!("{changed} seed(s) changed");
            }
            Command::OpenCommands => self.palette.open(crate::palette::Kind::Command),
            Command::OpenParameters => self.palette.open(crate::palette::Kind::Parameter),
            Command::OpenProjects => self.palette.open(crate::palette::Kind::Project),
            Command::NewProject => match self.new_project() {
                Ok(line) => self.menu.message = Some(line),
                Err(error) => self.menu.message = Some(error),
            },
            Command::SaveProject => match self.document_path.clone() {
                Some(path) => match self.save_project(&path) {
                    Ok(line) => {
                        self.recents.touch(&path, &self.document.name, "project");
                        self.save_recents();
                        self.menu.message = Some(line);
                    }
                    Err(error) => self.menu.message = Some(error),
                },
                // No file behind the project yet: the dialog asks for one.
                None => self.menu.open(crate::app::DialogKind::SaveProject),
            },
            Command::SaveProjectAs => self.menu.open(crate::app::DialogKind::SaveProject),
            Command::OpenProject => self.menu.open(crate::app::DialogKind::OpenProject),
            Command::Quit => self
                .egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Close),
            Command::FrameShape => {
                self.ui.zoom = crate::camera::frame_zoom(self.grid, 16.0 / 9.0);
            }
            Command::Front | Command::Right | Command::Top => {
                let button = match command {
                    Command::Front => crate::camera::ViewButton::Front,
                    Command::Right => crate::camera::ViewButton::Right,
                    _ => crate::camera::ViewButton::Top,
                };
                let (yaw, pitch, zoom) = crate::camera::view(button, self.grid, 16.0 / 9.0);
                self.ui.yaw = yaw;
                self.ui.pitch = pitch;
                self.ui.zoom = zoom;
            }
            Command::OrbitUp => self.ui.pitch = (self.ui.pitch + 0.08).clamp(-1.2, 1.2),
            Command::OrbitDown => self.ui.pitch = (self.ui.pitch - 0.08).clamp(-1.2, 1.2),
            Command::OrbitLeft => self.ui.yaw -= 0.08,
            Command::OrbitRight => self.ui.yaw += 0.08,
            Command::PanUp => self.pan_step(0.0, 40.0),
            Command::PanDown => self.pan_step(0.0, -40.0),
            Command::PanLeft => self.pan_step(-40.0, 0.0),
            Command::PanRight => self.pan_step(40.0, 0.0),
            Command::ZoomIn => self.zoom_by(0.9),
            Command::ZoomOut => self.zoom_by(1.1),
            Command::Roll => {
                self.menu.message = Some("roll is not built yet".into());
            }
            Command::Unlit
            | Command::SimulationView
            | Command::BoundingBox
            | Command::ShapesView
            | Command::ParticlesView
            | Command::Backplates
            | Command::Manipulators
            | Command::MoveTool
            | Command::RotateTool
            | Command::ScaleTool
            | Command::QualityLow
            | Command::QualityMedium
            | Command::QualityHigh => {
                let view = &mut self.library.settings.view;
                if crate::scene_view::apply(view, command) {
                    self.menu.message = Some(match command {
                        Command::SimulationView => state_line("simulation", view.simulation),
                        Command::Unlit => state_line("unlit view", view.unlit),
                        Command::BoundingBox => state_line("bounding box", view.bounds),
                        Command::ShapesView => state_line("shapes", view.shapes),
                        Command::ParticlesView => state_line("particles", view.particles),
                        Command::Manipulators => state_line("manipulators", view.manipulators),
                        Command::Backplates => state_line("backplates", view.backplates),
                        _ => command.label().to_string(),
                    });
                    self.save_view();
                } else {
                    self.menu.message = Some("there is no backplate to draw yet".into());
                }
            }
        }
    }

    /// Writes the Scene view options into the settings file.
    pub(crate) fn save_view(&mut self) {
        self.library.save_settings();
    }

    /// Moves the camera target by a step of the numpad pan keys.
    fn pan_step(&mut self, dx: f32, dy: f32) {
        let extent = self.grid.cell_size * self.grid.size[0] as f32;
        self.document.camera.target = crate::camera::pan_target(
            self.document.camera.target,
            egui::vec2(dx, dy),
            self.ui.yaw,
            extent,
        );
    }

    /// Moves to the key before or after the playhead, or one frame when the
    /// timeline has no key on that side.
    fn jump_key(&mut self, forward: bool) {
        let mut frames: Vec<u32> = self
            .document
            .timeline
            .keys
            .iter()
            .map(|key| key.frame)
            .collect();
        frames.sort_unstable();
        frames.dedup();
        let here = self.ui.frame as u32;
        let target = if forward {
            frames.into_iter().find(|frame| *frame > here)
        } else {
            frames.into_iter().rev().find(|frame| *frame < here)
        };
        match target {
            Some(frame) => self.seek(frame),
            None => {
                let step = if forward { 1 } else { -1 };
                self.seek(here.saturating_add_signed(step));
            }
        }
    }
}

/// The menu line of a switch, with the state it now has.
fn state_line(what: &str, on: bool) -> String {
    format!("{what} {}", if on { "on" } else { "off" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_binding_that_points_back_at_it() {
        let keys = KeyMap::default();
        for command in Command::ALL {
            let binding = keys
                .binding(command)
                .unwrap_or_else(|| panic!("{} has no key", command.label()));
            assert_eq!(
                keys.command_for(binding),
                Some(command),
                "{} at {}",
                command.label(),
                binding.label()
            );
        }
    }

    #[test]
    fn no_two_commands_share_a_binding() {
        let keys = KeyMap::default();
        let mut seen: BTreeMap<String, Command> = BTreeMap::new();
        for row in keys.rows() {
            let text = row.binding.label();
            if let Some(other) = seen.insert(text.clone(), row.command) {
                panic!(
                    "{} and {} both answer to {text}",
                    other.label(),
                    row.command.label()
                );
            }
        }
        assert_eq!(seen.len(), Command::ALL.len());
    }

    #[test]
    fn the_project_keys_are_the_embergen_ones() {
        let keys = KeyMap::default();
        let text = |command: Command| {
            keys.binding(command)
                .map(|binding| binding.label())
                .unwrap_or_default()
        };
        assert_eq!(text(Command::SaveProject), "Ctrl+S");
        assert_eq!(text(Command::SaveProjectAs), "Ctrl+Shift+S");
        assert_eq!(text(Command::OpenProject), "Ctrl+O");
        assert_eq!(text(Command::NewProject), "Ctrl+Shift+N");
        assert_eq!(text(Command::OpenProjects), "Ctrl+Shift+O");
        // Random seeds gave Ctrl+Shift+S up to Save project as.
        assert_eq!(text(Command::RandomSeeds), "Ctrl+Shift+R");
        for command in [
            Command::NewProject,
            Command::OpenProject,
            Command::SaveProject,
            Command::SaveProjectAs,
        ] {
            assert_eq!(command.section(), Section::Project, "{}", command.label());
        }
        // The Shortcuts window lists the section.
        assert!(Section::ALL.contains(&Section::Project));
    }

    #[test]
    fn every_binding_is_written_and_read_back_as_text() {
        let keys = KeyMap::default();
        for row in keys.rows() {
            let text = row.binding.label();
            let back = parse_binding(&text).unwrap_or_else(|| panic!("cannot read {text}"));
            assert_eq!(back, row.binding, "{text}");
        }
    }

    #[test]
    fn the_map_survives_a_save_and_a_load() {
        let mut keys = KeyMap::default();
        keys.set(
            Command::PlayPause,
            parse_binding("Ctrl+Space").expect("a key"),
        );
        keys.set(
            Command::Front,
            Binding {
                key: Key::F2,
                ctrl: false,
                shift: false,
                alt: false,
            },
        );
        let saved = keys.to_settings();
        let back = KeyMap::from_settings(&saved);
        assert_eq!(keys, back, "the rebound map comes back as it went out");
        assert_eq!(
            back.binding(Command::PlayPause),
            parse_binding("Ctrl+Space"),
            "the play key is the rebound one"
        );
        assert_eq!(
            back.binding(Command::Front).map(|binding| binding.label()),
            Some("F2".to_string())
        );

        // A file that names a command this build does not know, and a key it
        // cannot read, keeps the defaults.
        let mut odd = BTreeMap::new();
        odd.insert("does_not_exist".to_string(), "Ctrl+Alt+X".to_string());
        odd.insert(Command::Undo.id().to_string(), "NonsenseKey".to_string());
        assert_eq!(KeyMap::from_settings(&odd), KeyMap::default());
        // A file written before the key map existed has no key lines at all.
        let mut old = openember_library::Settings::default();
        old.keys.clear();
        assert_eq!(KeyMap::from_settings(&old.keys), KeyMap::default());
    }

    #[test]
    fn the_key_map_survives_the_settings_file() {
        let mut keys = KeyMap::default();
        keys.set(Command::Quit, parse_binding("Ctrl+Alt+Q").expect("a key"));
        keys.set(Command::Top, parse_binding("Ctrl+7").expect("a key"));
        let settings = openember_library::Settings {
            keys: keys.to_settings(),
            ..Default::default()
        };
        let path = std::env::temp_dir().join(format!(
            "openember-keys-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        settings.save(&path).expect("the settings file is written");
        let back = openember_library::Settings::load(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            KeyMap::from_settings(&back.keys),
            keys,
            "the rebound keys come back from the file"
        );
    }

    #[test]
    fn a_rebound_key_swaps_with_the_command_that_held_it() {
        let mut keys = KeyMap::default();
        keys.set(Command::MoveTool, Command::PlayPause.default_binding());
        assert_eq!(
            keys.binding(Command::MoveTool),
            Some(Command::PlayPause.default_binding())
        );
        assert_eq!(
            keys.binding(Command::PlayPause),
            Some(Command::MoveTool.default_binding()),
            "the two commands swap, so none is left without a key"
        );
        assert_eq!(keys.to_settings().len(), 2, "both swaps are saved");
    }

    #[test]
    fn the_embergen_keys_are_the_defaults() {
        let keys = KeyMap::default();
        for (command, text) in [
            (Command::PlayPause, "Space"),
            (Command::Reset, "R"),
            (Command::NextFrame, "Z"),
            (Command::PrevKey, "Left"),
            (Command::NextKey, "Right"),
            (Command::Loop, "L"),
            (Command::FramesSeconds, "Shift+F"),
            (Command::Unlit, "U"),
            (Command::SimulationView, "M"),
            (Command::BoundingBox, "B"),
            (Command::ShapesView, "H"),
            (Command::ParticlesView, "P"),
            (Command::Backplates, "Shift+B"),
            (Command::Manipulators, "Shift+Q"),
            (Command::FrameShape, "T"),
            (Command::Front, "1"),
            (Command::Right, "3"),
            (Command::Top, "7"),
            (Command::OrbitUp, "8"),
            (Command::OrbitDown, "2"),
            (Command::OrbitLeft, "4"),
            (Command::OrbitRight, "6"),
            (Command::PanUp, "Ctrl+Shift+8"),
            (Command::ZoomIn, "+"),
            (Command::ZoomOut, "-"),
            (Command::Roll, "9"),
            (Command::Undo, "Ctrl+Z"),
            (Command::Redo, "Ctrl+Y"),
            (Command::RedoAlt, "Ctrl+Shift+Z"),
            (Command::Delete, "Delete"),
            (Command::DeleteBack, "Backspace"),
            (Command::Quit, "Ctrl+Q"),
        ] {
            assert_eq!(
                keys.binding(command).map(|binding| binding.label()),
                Some(text.to_string()),
                "{}",
                command.label()
            );
        }
    }

    #[test]
    fn resetting_one_command_leaves_the_others_alone() {
        let mut keys = KeyMap::default();
        keys.set(Command::Loop, parse_binding("Ctrl+L").expect("a key"));
        keys.reset(Command::Loop);
        assert_eq!(keys, KeyMap::default());
        assert!(keys.is_default());
    }

    #[test]
    fn a_tip_names_the_key() {
        let keys = KeyMap::default();
        assert_eq!(
            tip(&keys, Command::PlayPause, "play the timeline"),
            "play the timeline  (Space)"
        );
    }
}
