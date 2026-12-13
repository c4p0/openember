//! Depth of field, bloom add, tone curve and ordered dither to an sRGB target.

@group(0) @binding(0) var hdr: texture_2d<f32>;
@group(0) @binding(1) var bloom_half: texture_2d<f32>;
@group(0) @binding(2) var bloom_quarter: texture_2d<f32>;
@group(0) @binding(3) var hdr_sampler: sampler;

struct Params {
    // exposure stops, white point, bloom strength, curve (0 aces, 1 filmic)
    value: vec4<f32>,
    // gamma, focus distance, blur amount, quality (0 low, 1 high)
    extra: vec4<f32>,
    // pass id, contrast, curve on, unused
    stage: vec4<f32>,
    // first two curve points, (x0, y0, x1, y1)
    curve_a: vec4<f32>,
    // last two curve points, (x2, y2, x3, y3)
    curve_b: vec4<f32>,
};

@group(0) @binding(4) var<uniform> params: Params;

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

// Stephen Hill's fitted ACES RRT and ODT.
const ACES_INPUT = mat3x3<f32>(
    vec3<f32>(0.59719, 0.07600, 0.02840),
    vec3<f32>(0.35458, 0.90834, 0.13383),
    vec3<f32>(0.04823, 0.01566, 0.83777),
);
const ACES_OUTPUT = mat3x3<f32>(
    vec3<f32>(1.60475, -0.10208, -0.00327),
    vec3<f32>(-0.53108, 1.10813, -0.00605),
    vec3<f32>(-0.07367, -0.07276, 1.07602),
);

fn rrt_odt_fit(v: vec3<f32>) -> vec3<f32> {
    let a = v * (v + 0.0245786) - 0.000090537;
    let b = v * (0.983729 * v + 0.4329510) + 0.238081;
    return a / b;
}

fn aces_fitted(color: vec3<f32>) -> vec3<f32> {
    let input = ACES_INPUT * color;
    return clamp(ACES_OUTPUT * rrt_odt_fit(input), vec3<f32>(0.0), vec3<f32>(1.0));
}

// The filmic curve of the look, the same as `LookSettings::grade`.
fn filmic(color: vec3<f32>) -> vec3<f32> {
    let x = max(color - vec3<f32>(0.004), vec3<f32>(0.0));
    return clamp(
        (x * (6.2 * x + 0.5)) / (x * (6.2 * x + 1.7) + 0.06),
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );
}

// The four point tone curve. It eases out of each point and into the next,
// so the reach is smooth instead of a straight line, and the ends are held.
fn tone_curve(x: f32) -> f32 {
    var points = array<vec2<f32>, 4>(
        params.curve_a.xy,
        params.curve_a.zw,
        params.curve_b.xy,
        params.curve_b.zw,
    );
    let at = clamp(x, 0.0, 1.0);
    if (at <= points[0].x) {
        return points[0].y;
    }
    for (var i = 1u; i < 4u; i = i + 1u) {
        if (at <= points[i].x) {
            let span = points[i].x - points[i - 1u].x;
            if (span <= 0.0) {
                return points[i].y;
            }
            let t = (at - points[i - 1u].x) / span;
            let eased = t * t * (3.0 - 2.0 * t);
            return mix(points[i - 1u].y, points[i].y, eased);
        }
    }
    return points[3].y;
}

// 4x4 Bayer matrix, used to hide banding in the dark gradient.
fn bayer(position: vec2<f32>) -> f32 {
    var table = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0,
    );
    let pixel = vec2<u32>(position) % 4u;
    return table[pixel.x + pixel.y * 4u] / 16.0;
}

// A ring of taps whose radius grows with the distance from the focus, so the
// near object stays sharp at its focus distance.
fn depth_of_field(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let radius = clamp(abs(depth - params.extra.y) * params.extra.z, 0.0, 1.0) * 0.014;
    if (radius < 0.0006) {
        return textureSampleLevel(hdr, hdr_sampler, uv, 0.0).rgb;
    }
    let taps = select(8u, 12u, params.extra.w > 0.5);
    var sum = textureSampleLevel(hdr, hdr_sampler, uv, 0.0).rgb;
    var weight = 1.0;
    for (var i = 0u; i < taps; i = i + 1u) {
        let angle = f32(i) * 6.2831853 / f32(taps);
        let offset = vec2<f32>(cos(angle), sin(angle)) * radius;
        sum = sum + textureSampleLevel(hdr, hdr_sampler, uv + offset, 0.0).rgb;
        weight = weight + 1.0;
    }
    return sum / weight;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let sample = textureSampleLevel(hdr, hdr_sampler, input.uv, 0.0);
    // A data pass skips exposure, curve and bloom. Matte and depth keep a
    // transparent background; density, temperature, velocity and pressure are
    // already opaque. Isosurface (7) and shaded (8) are look passes, so they
    // take the same exposure and curve as beauty.
    if (params.stage.x > 0.5 && params.stage.x < 6.5) {
        let keep_alpha = select(1.0, clamp(sample.a, 0.0, 1.0), params.stage.x > 4.5);
        return vec4<f32>(clamp(sample.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), keep_alpha);
    }
    var hdr_color = sample.rgb;
    if (params.extra.z > 0.0) {
        hdr_color = depth_of_field(input.uv, sample.a);
    }
    let half = textureSampleLevel(bloom_half, hdr_sampler, input.uv, 0.0).rgb;
    let quarter = textureSampleLevel(bloom_quarter, hdr_sampler, input.uv, 0.0).rgb;
    let bloom = half * 0.65 + quarter * 0.35;

    var color = (hdr_color + bloom * params.value.z) * exp2(params.value.x);
    color = color / params.value.y;

    var mapped = aces_fitted(color) / aces_fitted(vec3<f32>(1.0));
    if (params.value.w > 0.5) {
        mapped = filmic(color);
    }
    // Contrast around the middle grey, then the four point curve.
    if (params.stage.y != 1.0) {
        mapped = clamp((mapped - vec3<f32>(0.5)) * params.stage.y + vec3<f32>(0.5), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    if (params.stage.z > 0.5) {
        mapped = vec3<f32>(tone_curve(mapped.r), tone_curve(mapped.g), tone_curve(mapped.b));
    }
    // The target is sRGB, so gamma 2.2 is the identity here.
    let exponent = max(params.extra.x, 0.1) / 2.2;
    mapped = pow(clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(exponent));
    let dither = (bayer(input.position.xy) - 0.5) * (1.0 / 255.0);
    mapped = clamp(mapped + vec3<f32>(dither), vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(mapped, 1.0);
}
