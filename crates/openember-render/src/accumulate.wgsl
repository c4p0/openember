//! Exponential history blend for a still camera.

struct Params {
    // sample count already in the history; 0 means replace it
    sample: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0) var history: texture_2d<f32>;
@group(0) @binding(1) var current: texture_2d<f32>;
@group(0) @binding(2) var image_sampler: sampler;
@group(0) @binding(3) var<uniform> params: Params;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let corner = corners[index];
    var output: VertexOutput;
    output.position = vec4<f32>(corner, 0.0, 1.0);
    output.uv = vec2<f32>(corner.x * 0.5 + 0.5, 0.5 - corner.y * 0.5);
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let now = textureSampleLevel(current, image_sampler, input.uv, 0.0);
    if params.sample < 0.5 {
        return now;
    }
    let before = textureSampleLevel(history, image_sampler, input.uv, 0.0);
    let weight = 1.0 / (params.sample + 1.0);
    // Alpha carries the first-hit depth for the depth of field pass.
    return mix(before, now, weight);
}
