//! Modulators: small nodes that make a number move over the timeline.
//!
//! One modulator reads no volume data. It gives a number for a frame, and a
//! link from its Mod output into a Force, an Emitter or a Shape makes that
//! number move the parameter there.
//!
//! The value of a modulator is the number the target adds to its own typed
//! value, so an Oscillator that swings between -1 and 1 makes a force of 3
//! swing between 2 and 4 when the depth is 1.

use serde::{Deserialize, Serialize};

use crate::Graph;
use crate::pin::{Pin, PinKind};
use crate::{NodeId, NodeKind, PinRef};

/// Which modulator this is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModulatorKind {
    /// One number, the same every frame.
    #[default]
    Constant,
    /// A repeating wave.
    Oscillator,
    /// A ramp that restarts every `period` frames.
    Cycle,
    /// Two modulators combined with an operation.
    Math,
    /// Another modulator, moved by some frames.
    TimeShift,
    /// Two modulators blended with a weight.
    Combine,
    /// An envelope: attack, decay, sustain and release, in frames.
    Adsr,
}

impl ModulatorKind {
    /// Word used in the UI and in the chip.
    pub fn label(self) -> &'static str {
        match self {
            Self::Constant => "constant",
            Self::Oscillator => "oscillator",
            Self::Cycle => "cycle",
            Self::Math => "math",
            Self::TimeShift => "time shift",
            Self::Combine => "combine",
            Self::Adsr => "adsr",
        }
    }

    /// Every kind, in menu order.
    pub const ALL: [ModulatorKind; 7] = [
        ModulatorKind::Constant,
        ModulatorKind::Oscillator,
        ModulatorKind::Cycle,
        ModulatorKind::Math,
        ModulatorKind::TimeShift,
        ModulatorKind::Combine,
        ModulatorKind::Adsr,
    ];

    /// True when the node reads one modulator input.
    pub fn has_inputs(self) -> bool {
        matches!(
            self,
            Self::Math | Self::TimeShift | Self::Combine | Self::Cycle
        )
    }

    /// True when the node reads two modulator inputs.
    pub fn needs_two(self) -> bool {
        matches!(self, Self::Math | Self::Combine)
    }
}

/// The wave an oscillator repeats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaveShape {
    /// Smooth, from -1 up to 1 and back.
    #[default]
    Sine,
    /// Straight lines.
    Triangle,
    /// A ramp that drops back every cycle.
    Saw,
    /// Full on, then full off.
    Square,
}

impl WaveShape {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sine => "sine",
            Self::Triangle => "triangle",
            Self::Saw => "saw",
            Self::Square => "square",
        }
    }

    /// Every wave, in menu order.
    pub const ALL: [WaveShape; 4] = [
        WaveShape::Sine,
        WaveShape::Triangle,
        WaveShape::Saw,
        WaveShape::Square,
    ];
}

/// What a math modulator does with its two inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MathOp {
    /// First plus second.
    #[default]
    Add,
    /// First minus second.
    Subtract,
    /// First times second.
    Multiply,
    /// First divided by the second; zero below keeps the first.
    Divide,
    /// The smaller of the two.
    Min,
    /// The larger of the two.
    Max,
    /// First raised to the second.
    Power,
}

impl MathOp {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Subtract => "subtract",
            Self::Multiply => "multiply",
            Self::Divide => "divide",
            Self::Min => "min",
            Self::Max => "max",
            Self::Power => "power",
        }
    }

    /// Every operation, in menu order.
    pub const ALL: [MathOp; 7] = [
        MathOp::Add,
        MathOp::Subtract,
        MathOp::Multiply,
        MathOp::Divide,
        MathOp::Min,
        MathOp::Max,
        MathOp::Power,
    ];

    /// The result of the operation.
    pub fn apply(self, a: f32, b: f32) -> f32 {
        match self {
            Self::Add => a + b,
            Self::Subtract => a - b,
            Self::Multiply => a * b,
            Self::Divide => {
                if b.abs() < 1.0e-6 {
                    a
                } else {
                    a / b
                }
            }
            Self::Min => a.min(b),
            Self::Max => a.max(b),
            Self::Power => a.abs().powf(b.clamp(-8.0, 8.0)).copysign(a.signum()),
        }
    }
}

/// How a combine modulator blends its two inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendKind {
    /// A straight mix, `weight` of the second.
    #[default]
    Mix,
    /// First plus second times `weight`.
    Add,
    /// First times second.
    Multiply,
    /// The larger of the two.
    Max,
}

impl BlendKind {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Mix => "mix",
            Self::Add => "add",
            Self::Multiply => "multiply",
            Self::Max => "max",
        }
    }

    /// Every blend, in menu order.
    pub const ALL: [BlendKind; 4] = [
        BlendKind::Mix,
        BlendKind::Add,
        BlendKind::Multiply,
        BlendKind::Max,
    ];
}

/// A numeric parameter of another node that a modulator can write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WritePath {
    /// Strength of a Force node.
    ForceStrength,
    /// Fuel of an Emitter node.
    EmitterFuel,
    /// Rate multiplier of an Emitter node.
    EmitterRate,
    /// Temperature of an Emitter node.
    EmitterTemperature,
    /// Birth rate of a Particles node.
    ParticleRate,
    /// Fuel of a Particles node.
    ParticleFuel,
    /// Heat of a Particles node.
    ParticleHeat,
}

impl WritePath {
    /// Word used in the panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::ForceStrength => "force strength",
            Self::EmitterFuel => "emitter fuel",
            Self::EmitterRate => "emitter rate",
            Self::EmitterTemperature => "emitter temperature",
            Self::ParticleRate => "particle rate",
            Self::ParticleFuel => "particle fuel",
            Self::ParticleHeat => "particle heat",
        }
    }

    /// Every path, in menu order.
    pub const ALL: [WritePath; 7] = [
        WritePath::ForceStrength,
        WritePath::EmitterFuel,
        WritePath::EmitterRate,
        WritePath::EmitterTemperature,
        WritePath::ParticleRate,
        WritePath::ParticleFuel,
        WritePath::ParticleHeat,
    ];

    /// The field of `kind` behind this path, when the kind owns it.
    pub fn field(self, kind: &mut NodeKind) -> Option<&mut f32> {
        match (self, kind) {
            (Self::ForceStrength, NodeKind::Force(params)) => Some(&mut params.strength),
            (Self::EmitterFuel, NodeKind::Emitter(params)) => Some(&mut params.fuel),
            (Self::EmitterRate, NodeKind::Emitter(params)) => Some(&mut params.rate),
            (Self::EmitterTemperature, NodeKind::Emitter(params)) => Some(&mut params.temperature),
            (Self::ParticleRate, NodeKind::ParticleEmitter(params)) => Some(&mut params.rate),
            (Self::ParticleFuel, NodeKind::ParticleEmitter(params)) => Some(&mut params.fuel),
            (Self::ParticleHeat, NodeKind::ParticleEmitter(params)) => Some(&mut params.heat),
            _ => None,
        }
    }

    /// The value of this path in `kind`, when the kind owns it.
    pub fn read(self, kind: &NodeKind) -> Option<f32> {
        match (self, kind) {
            (Self::ForceStrength, NodeKind::Force(params)) => Some(params.strength),
            (Self::EmitterFuel, NodeKind::Emitter(params)) => Some(params.fuel),
            (Self::EmitterRate, NodeKind::Emitter(params)) => Some(params.rate),
            (Self::EmitterTemperature, NodeKind::Emitter(params)) => Some(params.temperature),
            (Self::ParticleRate, NodeKind::ParticleEmitter(params)) => Some(params.rate),
            (Self::ParticleFuel, NodeKind::ParticleEmitter(params)) => Some(params.fuel),
            (Self::ParticleHeat, NodeKind::ParticleEmitter(params)) => Some(params.heat),
            _ => None,
        }
    }
}

/// The parameter of another node that a modulator writes onto.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WriteTarget {
    /// The node that holds the parameter.
    pub node: NodeId,
    /// The parameter itself.
    pub path: WritePath,
}

impl Default for WriteTarget {
    fn default() -> Self {
        Self {
            node: NodeId(0),
            path: WritePath::ForceStrength,
        }
    }
}

/// One value a modulator wrote onto a parameter of another node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Write {
    /// The node that holds the parameter.
    pub node: NodeId,
    /// The parameter itself.
    pub path: WritePath,
    /// The value the parameter takes this frame.
    pub value: f32,
}

/// One modulator node.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModulatorParams {
    /// Which modulator this is.
    pub kind: ModulatorKind,
    /// The number a constant gives, and the depth every other kind uses.
    pub value: f32,
    /// The parameter of another node this modulator writes onto, when one is
    /// chosen. The write is `base + output * amount`, where the base is the
    /// value the node holds.
    pub target: Option<WriteTarget>,
    /// How much of the output is added to the target.
    pub amount: f32,
    /// Wave of an oscillator.
    pub shape: WaveShape,
    /// Cycles per second of an oscillator.
    pub rate: f32,
    /// Where the wave starts, 0 to 1.
    pub phase: f32,
    /// Frames a cycle takes before it restarts.
    pub period: f32,
    /// Operation of a math node.
    pub operation: MathOp,
    /// Frames a time shift moves its input by.
    pub offset: f32,
    /// Blend of a combine node.
    pub blend: BlendKind,
    /// Weight of the second input, 0 to 1.
    pub weight: f32,
    /// ADSR: frames to reach full.
    pub attack: f32,
    /// ADSR: frames to fall to the sustain level.
    pub decay: f32,
    /// ADSR: level held after the decay, 0 to 1.
    pub sustain: f32,
    /// ADSR: frames to fall from the sustain level to zero.
    pub release: f32,
    /// Cycle mode for X, Y and Z: 0 none, 1 normal, 2 inverted.
    pub cycle_modes: [u8; 3],
    /// Cycle frequency in hertz; 0 uses the old `period` in frames.
    pub frequency: f32,
    /// Low end of the output range.
    pub range_min: f32,
    /// High end of the output range.
    pub range_max: f32,
}

impl Default for ModulatorParams {
    fn default() -> Self {
        Self {
            kind: ModulatorKind::Oscillator,
            value: 1.0,
            target: None,
            amount: 1.0,
            shape: WaveShape::Sine,
            rate: 0.5,
            phase: 0.0,
            period: 60.0,
            operation: MathOp::Add,
            offset: 0.0,
            blend: BlendKind::Mix,
            weight: 0.5,
            attack: 20.0,
            decay: 30.0,
            sustain: 0.4,
            release: 40.0,
            cycle_modes: [1, 0, 0],
            frequency: 0.0,
            range_min: -100.0,
            range_max: 100.0,
        }
    }
}

impl ModulatorParams {
    /// A constant of `value`.
    pub fn constant(value: f32) -> Self {
        Self {
            kind: ModulatorKind::Constant,
            value,
            ..Self::default()
        }
    }

    /// An oscillator of `shape` at `rate` cycles per second, with `depth`.
    pub fn oscillator(shape: WaveShape, rate: f32, phase: f32, depth: f32) -> Self {
        Self {
            kind: ModulatorKind::Oscillator,
            shape,
            rate,
            phase,
            value: depth,
            ..Self::default()
        }
    }

    /// One line for the node card.
    pub fn summary(&self) -> String {
        match self.kind {
            ModulatorKind::Constant => format!("constant {:.2}", self.value),
            ModulatorKind::Oscillator => format!(
                "{} {:.2} Hz, depth {:.2}",
                self.shape.label(),
                self.rate,
                self.value
            ),
            ModulatorKind::Cycle => format!("{:.0} frames, depth {:.2}", self.period, self.value),
            ModulatorKind::Math => self.operation.label().to_string(),
            ModulatorKind::TimeShift => format!("{:.0} frames", self.offset),
            ModulatorKind::Combine => format!("{} {:.2}", self.blend.label(), self.weight),
            ModulatorKind::Adsr => format!(
                "a {:.0} d {:.0} s {:.2} r {:.0}",
                self.attack, self.decay, self.sustain, self.release
            ),
        }
    }
}

/// The wave `shape` at `t` cycles, in -1 to 1.
pub fn wave(shape: WaveShape, t: f32) -> f32 {
    let f = t - t.floor();
    match shape {
        WaveShape::Sine => (f * std::f32::consts::TAU).sin(),
        WaveShape::Triangle => 4.0 * (f - 0.5).abs() - 1.0,
        WaveShape::Saw => 2.0 * f - 1.0,
        WaveShape::Square => {
            if f < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
    }
}

/// The modulator inputs of a node, in node order.
fn inputs(graph: &Graph, id: NodeId) -> Vec<NodeId> {
    let pin = PinRef::new(id, Pin::input(PinKind::Modulator));
    let mut ids: Vec<NodeId> = graph
        .links_into(pin)
        .iter()
        .map(|link| link.from.node)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// The value of the modulator node `id` at `frame`.
///
/// A modulator that reads a missing input gives its own value, so a half built
/// graph still draws something. A cycle cannot be stored in a file, and the
/// depth guard stops one that was made by hand.
pub fn value(graph: &Graph, id: NodeId, frame: f32, fps: f32) -> f32 {
    let raw = value_depth(graph, id, frame, fps, 0);
    let range = graph
        .node(id)
        .and_then(|node| node.kind.modulator_params())
        .map(|p| {
            let low = p.range_min.min(p.range_max);
            let high = p.range_min.max(p.range_max);
            (low, high)
        });
    match range {
        Some((low, high)) => raw.clamp(low, high),
        None => raw,
    }
}

fn value_depth(graph: &Graph, id: NodeId, frame: f32, fps: f32, depth: u32) -> f32 {
    if depth > 16 {
        return 0.0;
    }
    let Some(node) = graph.node(id) else {
        return 0.0;
    };
    let seconds = frame / fps.max(1.0e-3);
    // An oscillator node is a wave with its own rate and amplitude, so it
    // gives its value without a kind or an input.
    let params = match &node.kind {
        NodeKind::Modulator(params)
        | NodeKind::ModConstant(params)
        | NodeKind::ModCycle(params)
        | NodeKind::ModCombine(params)
        | NodeKind::ModAdsr(params) => params,
        NodeKind::Oscillator(oscillator) => return oscillator.value(seconds),
        _ => return 0.0,
    };
    let kind = match &node.kind {
        NodeKind::ModConstant(_) => ModulatorKind::Constant,
        NodeKind::ModCycle(_) => ModulatorKind::Cycle,
        NodeKind::ModCombine(_) => ModulatorKind::Combine,
        NodeKind::ModAdsr(_) => ModulatorKind::Adsr,
        _ => params.kind,
    };
    let read = |slot: usize| -> f32 {
        inputs(graph, id)
            .get(slot)
            .copied()
            .map(|child| value_depth(graph, child, frame, fps, depth + 1))
            .unwrap_or(params.value)
    };
    match kind {
        ModulatorKind::Constant => params.value,
        ModulatorKind::Oscillator => {
            wave(params.shape, seconds * params.rate + params.phase) * params.value
        }
        ModulatorKind::Cycle => {
            let mode = params.cycle_modes[0];
            if mode == 0 {
                0.0
            } else {
                let f = if params.frequency > 0.0 {
                    (seconds * params.frequency).fract()
                } else {
                    (frame / params.period.max(1.0)).fract()
                };
                let wave = if mode == 1 {
                    f * 2.0 - 1.0
                } else {
                    1.0 - f * 2.0
                };
                wave * params.value
            }
        }
        ModulatorKind::Math => params
            .operation
            .apply(read(0), read(1))
            .clamp(-10_000.0, 10_000.0),
        ModulatorKind::TimeShift => {
            let child = inputs(graph, id).first().copied();
            match child {
                Some(child) => value_depth(graph, child, frame - params.offset, fps, depth + 1),
                None => params.value,
            }
        }
        ModulatorKind::Combine => {
            let (a, b) = (read(0), read(1));
            match params.blend {
                BlendKind::Mix => a + (b - a) * params.weight.clamp(0.0, 1.0),
                BlendKind::Add => a + b * params.weight,
                BlendKind::Multiply => a * b,
                BlendKind::Max => a.max(b),
            }
        }
        ModulatorKind::Adsr => {
            let at = frame.max(0.0);
            let attack = params.attack.max(0.0);
            let decay = params.decay.max(0.0);
            let release = params.release.max(0.0);
            let sustain = params.sustain.clamp(0.0, 1.0);
            if at < attack {
                return if attack <= 0.0 { 1.0 } else { at / attack };
            }
            if at < attack + decay {
                let f = if decay <= 0.0 {
                    1.0
                } else {
                    (at - attack) / decay
                };
                return 1.0 + (sustain - 1.0) * f;
            }
            // The sustain level is held for `release` frames, then it falls
            // over `release` frames to zero. With no gate in the graph, this
            // gives the envelope a body to sit on.
            let held = (attack + decay).max(1.0);
            if at < held + release {
                return sustain;
            }
            if at < held + release * 2.0 {
                let f = (at - held - release) / release.max(1.0e-3);
                return sustain * (1.0 - f);
            }
            0.0
        }
    }
}

/// Every value the modulators of `graph` write onto another node at `frame`.
///
/// A modulator with no target writes nothing. The base is read from the node
/// itself, so the write does not build up over the frames: the same frame
/// always gives the same value, and the document keeps its typed value.
pub fn writes(graph: &Graph, frame: f32, fps: f32) -> Vec<Write> {
    let mut out = Vec::new();
    for node in graph.nodes() {
        let Some(params) = node.kind.modulator_params() else {
            continue;
        };
        let Some(target) = params.target else {
            continue;
        };
        if target.node == node.id {
            continue;
        }
        let Some(target_node) = graph.node(target.node) else {
            continue;
        };
        let Some(base) = target.path.read(&target_node.kind) else {
            continue;
        };
        let output = value(graph, node.id, frame, fps);
        out.push(Write {
            node: target.node,
            path: target.path,
            value: base + output * params.amount,
        });
    }
    out
}

/// The modulator's value sampled across a frame range, for a small plot.
pub fn curve(graph: &Graph, id: NodeId, start: f32, end: f32, samples: usize) -> Vec<f32> {
    let count = samples.max(2);
    let span = (end - start).max(1.0);
    (0..count)
        .map(|index| {
            let frame = start + span * index as f32 / (count - 1) as f32;
            value(graph, id, frame, 60.0)
        })
        .collect()
}
