//! Bloom extraction and a separable five-tap gaussian at low resolution.

struct Params {
    value: vec4<f32>,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var image_sampler: sampler;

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

// Keeps only the part of each pixel above the threshold, with a soft knee.
@fragment
fn fs_extract(input: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSampleLevel(source, image_sampler, input.uv, 0.0).rgb;
    let luminance = dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
    let knee = 0.15;
    let threshold = params.value.x;
    let soft = clamp((luminance - threshold + knee) / (2.0 * knee), 0.0, 1.0);
    let weight = soft * max(luminance - threshold, 0.0) / max(luminance, 1.0e-4);
    return vec4<f32>(color * weight, 1.0);
}

@fragment
fn fs_blur(input: VertexOutput) -> @location(0) vec4<f32> {
    let step = params.value.xy;
    let uv = input.uv;
    var color = textureSampleLevel(source, image_sampler, uv, 0.0).rgb * 0.227;
    color = color + textureSampleLevel(source, image_sampler, uv + step, 0.0).rgb * 0.194;
    color = color + textureSampleLevel(source, image_sampler, uv - step, 0.0).rgb * 0.194;
    color = color + textureSampleLevel(source, image_sampler, uv + step * 2.0, 0.0).rgb * 0.121;
    color = color + textureSampleLevel(source, image_sampler, uv - step * 2.0, 0.0).rgb * 0.121;
    color = color + textureSampleLevel(source, image_sampler, uv + step * 3.0, 0.0).rgb * 0.054;
    color = color + textureSampleLevel(source, image_sampler, uv - step * 3.0, 0.0).rgb * 0.054;
    color = color + textureSampleLevel(source, image_sampler, uv + step * 4.0, 0.0).rgb * 0.016;
    color = color + textureSampleLevel(source, image_sampler, uv - step * 4.0, 0.0).rgb * 0.016;
    return vec4<f32>(color, 1.0);
}
