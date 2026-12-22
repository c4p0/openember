// Recursive multigrid building blocks. Group 0 carries this level's grid and
// the next coarser grid; group 1 carries the pressure, right-hand side and
// destination buffers. Every level uses the same three bindings.

struct Grid {
    nx: u32,
    ny: u32,
    nz: u32,
    // Stencil diagonal of the top row; six on the fine level.
    top: f32,
    // The level's slab: where it starts and how many planes it holds. A level
    // that fits in one buffer keeps 0 and the whole height, which is identity.
    slab_start: u32,
    slab_depth: u32,
    pad2: u32,
    // Relaxation per sweep, as bits: one is the plain sweep.
    relax: f32,
    // Open side walls: one when open, the last cell of x and z with a pressure
    // of its own, and what the edge cells add to their diagonal. The numbers
    // come from `OpenAxis` in the core crate.
    open: u32,
    last_x: u32,
    last_z: u32,
    low_x: f32,
    high_x: f32,
    low_z: f32,
    high_z: f32,
    pad: u32,
};

@group(0) @binding(0) var<uniform> u: Grid;
@group(0) @binding(1) var<uniform> coarse: Grid;

@group(1) @binding(0) var<storage, read> a: array<f32>;
@group(1) @binding(1) var<storage, read> b: array<f32>;
@group(1) @binding(2) var<storage, read_write> c: array<f32>;

// Maps a cell of a grid to its address in the bound slab, or to its halo plane
// at a seam. Mirrors `slab_address` in `passes.wgsl`.
fn slab_address(grid: vec3<u32>, slab_start: u32, slab_depth: u32, global: u32) -> u32 {
    // A level held in one buffer maps a cell to its own flat index.
    if (slab_start == 0u && slab_depth == grid.z) {
        return global;
    }
    let plane = grid.x * grid.y;
    let depth = select(grid.z, slab_depth, slab_depth > 0u);
    let z = global / plane;
    let in_plane = global - z * plane;
    if (z >= slab_start && z < slab_start + depth) {
        return (z - slab_start) * plane + in_plane;
    }
    let body = depth * plane;
    if (z < slab_start) {
        return body + (slab_start - 1u - z) * plane + in_plane;
    }
    return body + 2u * plane + (z - slab_start - depth) * plane + in_plane;
}

// The fine level of the pair: the grid this pass reads and writes.
fn level_address(global: u32) -> u32 {
    return slab_address(vec3<u32>(u.nx, u.ny, u.nz), u.slab_start, u.slab_depth, global);
}

// The coarse level of the pair, which the restriction writes and the
// prolongation reads. It has slabs of its own, so its cells map through its own
// bounds and not through the fine ones.
fn coarse_address(global: u32) -> u32 {
    return slab_address(
        vec3<u32>(coarse.nx, coarse.ny, coarse.nz),
        coarse.slab_start,
        coarse.slab_depth,
        global,
    );
}

// The coarse planes that belong to the fine slab this dispatch was handed.
// Coarse plane c holds fine planes 2c and 2c+1, so it belongs to the slab that
// holds its first fine plane. A restriction may only write these planes, so a
// coarse slab that holds a whole level is not written once for every fine slab.
fn coarse_range() -> vec2<u32> {
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    return vec2<u32>((u.slab_start + 1u) / 2u, (u.slab_start + depth + 1u) / 2u);
}

// True when a coarse plane belongs to the coarse slab this dispatch was handed.
fn in_coarse_slab(z: u32) -> bool {
    if (coarse.slab_start == 0u && coarse.slab_depth == coarse.nz) {
        return true;
    }
    let depth = select(coarse.nz, coarse.slab_depth, coarse.slab_depth > 0u);
    return z >= coarse.slab_start && z < coarse.slab_start + depth;
}

// Weight of one fine residual in its coarse cell: the mean of eight, times four
// for a cell twice as wide. Mirrors `RESTRICT_WEIGHT` in the CPU solver.
const RESTRICT_WEIGHT: f32 = 0.5;

// False for a cell on or over an open side, which holds zero pressure.
fn live(x: u32, z: u32) -> bool {
    return u.open == 0u || (x <= u.last_x && z <= u.last_z);
}

// Stencil diagonal of a cell of the fine level of the pair.
fn diagonal(at: vec3<u32>) -> f32 {
    var value = select(u.top, 6.0, at.y + 1u < u.ny);
    if (u.open != 0u) {
        value += select(0.0, u.low_x, at.x == 0u) + select(0.0, u.high_x, at.x == u.last_x)
            + select(0.0, u.low_z, at.z == 0u) + select(0.0, u.high_z, at.z == u.last_z);
    }
    return value;
}

// One for a neighbour inside the grid or behind a closed wall, where it is the
// cell itself, and zero for one behind an open wall. In order: x below, x
// above, z below, z above.
fn sides(at: vec3<u32>) -> vec4<f32> {
    if (u.open == 0u) {
        return vec4<f32>(1.0);
    }
    return vec4<f32>(
        select(0.0, 1.0, at.x > 0u),
        select(0.0, 1.0, at.x + 1u < u.nx),
        select(0.0, 1.0, at.z > 0u),
        select(0.0, 1.0, at.z + 1u < u.nz),
    );
}

fn finite(value: f32) -> bool {
    return value == value && abs(value) < 3.402823e38;
}

// True when a plane belongs to the slab this dispatch was handed. A level in
// one slab covers every plane, so the test is always true for it.
fn in_slab(z: u32) -> bool {
    if (u.slab_start == 0u && u.slab_depth == u.nz) {
        return true;
    }
    let depth = select(u.nz, u.slab_depth, u.slab_depth > 0u);
    return z >= u.slab_start && z < u.slab_start + depth;
}

fn smooth_all(gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz || !in_slab(gid.z)) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    let xm = select(i, i - 1u, gid.x > 0u);
    let xp = select(i, i + 1u, gid.x + 1u < u.nx);
    let ym = select(i, i - u.nx, gid.y > 0u);
    let zm = select(i, i - u.nx * u.ny, gid.z > 0u);
    let zp = select(i, i + u.nx * u.ny, gid.z + 1u < u.nz);
    // A level held in one buffer has no halo planes, so every neighbor is a
    // plain flat address; skip the slab mapping on all seven reads.
    let single = u.slab_start == 0u && u.slab_depth == u.nz;
    let open = sides(gid);
    let held = live(gid.x, gid.z);
    if (single) {
        var yp = 0.0;
        if (gid.y + 1u < u.ny) {
            yp = a[i + u.nx];
        }
        let sum = a[xm] * open.x + a[xp] * open.y + a[ym] + yp + a[zm] * open.z + a[zp] * open.w;
        var value = (sum - b[i]) / diagonal(gid);
        if (u.relax < 1.0) {
            let old = a[i];
            value = old + u.relax * (value - old);
        }
        c[i] = select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value) && held);
        return;
    }
    var yp = 0.0;
    if (gid.y + 1u < u.ny) {
        yp = a[level_address(i + u.nx)];
    }
    let sum = a[level_address(xm)] * open.x + a[level_address(xp)] * open.y
        + a[level_address(ym)] + yp
        + a[level_address(zm)] * open.z + a[level_address(zp)] * open.w;
    var value = (sum - b[level_address(i)]) / diagonal(gid);
    if (u.relax < 1.0) {
        let old = a[level_address(i)];
        value = old + u.relax * (value - old);
    }
    c[level_address(i)] = select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value) && held);
}

@compute @workgroup_size(8, 8, 2)
fn jacobi_smooth(@builtin(global_invocation_id) gid: vec3<u32>) {
    smooth_all(gid);
}

@compute @workgroup_size(8, 8, 2)
fn restrict_residual(@builtin(global_invocation_id) gid: vec3<u32>) {
    let range = coarse_range();
    if (gid.x >= coarse.nx || gid.y >= coarse.ny || gid.z >= coarse.nz
        || gid.z < range.x || gid.z >= range.y || !in_coarse_slab(gid.z)) {
        return;
    }
    let ci = gid.x + coarse.nx * (gid.y + coarse.ny * gid.z);
    var sum = 0.0;
    for (var dz = 0u; dz < 2u; dz += 1u) {
        let z = gid.z * 2u + dz;
        if (z >= u.nz) { continue; }
        for (var dy = 0u; dy < 2u; dy += 1u) {
            let y = gid.y * 2u + dy;
            if (y >= u.ny) { continue; }
            for (var dx = 0u; dx < 2u; dx += 1u) {
                let x = gid.x * 2u + dx;
                if (x >= u.nx || !live(x, z)) { continue; }
                let at = vec3<u32>(x, y, z);
                let open = sides(at);
                let i = x + u.nx * (y + u.ny * z);
                let xm = select(i, i - 1u, x > 0u);
                let xp = select(i, i + 1u, x + 1u < u.nx);
                let ym = select(i, i - u.nx, y > 0u);
                var yp = 0.0;
                if (y + 1u < u.ny) {
                    yp = a[level_address(i + u.nx)];
                }
                let zm = select(i, i - u.nx * u.ny, z > 0u);
                let zp = select(i, i + u.nx * u.ny, z + 1u < u.nz);
                let applied = diagonal(at) * a[level_address(i)]
                    - (a[level_address(xm)] * open.x + a[level_address(xp)] * open.y
                        + a[level_address(ym)] + yp
                        + a[level_address(zm)] * open.z + a[level_address(zp)] * open.w);
                // Jacobi solves `neighbours - 6 p = rhs`, and `applied` is that
                // left side negated.
                sum += b[level_address(i)] + applied;
            }
        }
    }
    let value = RESTRICT_WEIGHT * sum;
    c[coarse_address(ci)] = select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value));
}

fn axis(position: u32, size: u32) -> vec3<f32> {
    let g = f32(position) * 0.5 - 0.25;
    let low = floor(g);
    let high = low + 1.0;
    let t = clamp(g - low, 0.0, 1.0);
    let last = f32(size - 1u);
    return vec3<f32>(clamp(low, 0.0, last), clamp(high, 0.0, last), t);
}

// The weights of the two coarse cells `axis` gives. Past an open side the
// pressure runs through zero at the plane, as the stencil there does.
fn side_weights(position: u32, t: f32, last: u32, low: f32, high: f32) -> vec2<f32> {
    var near = 1.0 - t;
    var far = t;
    if (coarse.open != 0u) {
        if (position == 0u) {
            near = near * -low;
        }
        // The upper of the two cells is the one after `last`.
        if (position > 0u && (position - 1u) / 2u == last) {
            far = far * -high;
        }
    }
    return vec2<f32>(near, far);
}

fn sample(x: u32, y: u32, z: u32) -> f32 {
    return a[coarse_address(coarse.nx * (y + coarse.ny * z) + x)];
}

// The two terms of the coarse pressure at a fine cell, to be added in order.
fn prolonged(gid: vec3<u32>) -> vec2<f32> {
    if (!live(gid.x, gid.z)) {
        return vec2<f32>(0.0);
    }
    let wx = axis(gid.x, coarse.nx);
    let wy = axis(gid.y, coarse.ny);
    let wz = axis(gid.z, coarse.nz);
    let x0 = u32(wx.x);
    let x1 = select(u32(wx.y), min(u32(wx.y), coarse.last_x), coarse.open != 0u);
    let fx = side_weights(gid.x, wx.z, coarse.last_x, coarse.low_x, coarse.high_x);
    let y0 = u32(wy.x);
    let y1 = u32(wy.y);
    // Over the last coarse row the pressure runs through zero at the open top,
    // as the stencil there does.
    let ty = select(wy.z, wy.z * (6.0 - coarse.top), y0 == y1 && gid.y > 0u);
    let z0 = u32(wz.x);
    let z1 = select(u32(wz.y), min(u32(wz.y), coarse.last_z), coarse.open != 0u);
    let fz = side_weights(gid.z, wz.z, coarse.last_z, coarse.low_z, coarse.high_z);
    let c00 = sample(x0, y0, z0) * fx.x + sample(x1, y0, z0) * fx.y;
    let c10 = sample(x0, y1, z0) * fx.x + sample(x1, y1, z0) * fx.y;
    let c01 = sample(x0, y0, z1) * fx.x + sample(x1, y0, z1) * fx.y;
    let c11 = sample(x0, y1, z1) * fx.x + sample(x1, y1, z1) * fx.y;
    let c0 = c00 * (1.0 - wy.z) + c10 * ty;
    let c1 = c01 * (1.0 - wy.z) + c11 * ty;
    return vec2<f32>(c0 * fz.x, c1 * fz.y);
}

@compute @workgroup_size(8, 8, 2)
fn prolong_add(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz || !in_slab(gid.z)) {
        return;
    }
    let terms = prolonged(gid);
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    c[level_address(i)] = c[level_address(i)] + terms.x + terms.y;
}

// The three passes below take the place of a cleared pressure field. They run
// only on a level held in one buffer, and give the numbers the plain pass gives
// for a source or destination of zeros.

// `jacobi_smooth` from zero pressure.
@compute @workgroup_size(8, 8, 2)
fn smooth_from_zero(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let i = gid.x + u.nx * (gid.y + u.ny * gid.z);
    var value = (0.0 - b[i]) / diagonal(gid);
    if (u.relax < 1.0) {
        value = u.relax * value;
    }
    let held = live(gid.x, gid.z);
    c[i] = select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value) && held);
}

// `restrict_residual` from zero pressure: the weighted right-hand side.
@compute @workgroup_size(8, 8, 2)
fn restrict_source(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= coarse.nx || gid.y >= coarse.ny || gid.z >= coarse.nz) {
        return;
    }
    var sum = 0.0;
    for (var corner = 0u; corner < 8u; corner += 1u) {
        let at = gid * 2u + vec3<u32>(corner & 1u, (corner >> 1u) & 1u, corner >> 2u);
        if (at.x < u.nx && at.y < u.ny && at.z < u.nz && live(at.x, at.z)) {
            sum += b[at.x + u.nx * (at.y + u.ny * at.z)];
        }
    }
    let value = RESTRICT_WEIGHT * sum;
    c[gid.x + coarse.nx * (gid.y + coarse.ny * gid.z)] =
        select(0.0, clamp(value, -1.0e6, 1.0e6), finite(value));
}

// `prolong_add` into zero pressure.
@compute @workgroup_size(8, 8, 2)
fn prolong_set(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= u.nx || gid.y >= u.ny || gid.z >= u.nz) {
        return;
    }
    let terms = prolonged(gid);
    c[gid.x + u.nx * (gid.y + u.ny * gid.z)] = terms.x + terms.y;
}
