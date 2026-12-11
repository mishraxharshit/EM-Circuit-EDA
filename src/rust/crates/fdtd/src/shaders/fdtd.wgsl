// 2D TMz FDTD (Yee scheme) compute shaders. Same arithmetic, in the same order, as cpu.rs.
//
// One simulation step = two dispatches:
//   update_h: Hx, Hy from the curl of Ez
//   update_e: Ez from the curl of H, then damping, then the soft sources
// Each pass only writes the fields it reads from the other pass, so no ping-pong buffers
// are needed. Dispatches inside one compute pass are executed in order.

struct Params {
    width: u32,
    height: u32,
    courant: f32,
    num_sources: u32,
    // x, y, value for this step, unused
    sources: array<vec4<f32>, 8>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read_write> ez: array<f32>;
@group(0) @binding(2) var<storage, read_write> hx: array<f32>;
@group(0) @binding(3) var<storage, read_write> hy: array<f32>;
@group(0) @binding(4) var<storage, read> eps_inv: array<f32>;
@group(0) @binding(5) var<storage, read> sigma: array<f32>;

@compute @workgroup_size(16, 16)
fn update_h(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    let w = params.width;
    if (x + 1u >= w || y + 1u >= params.height) {
        return;
    }
    let i = y * w + x;
    let damp = 1.0 - sigma[i];
    hx[i] = (hx[i] - params.courant * (ez[i + w] - ez[i])) * damp;
    hy[i] = (hy[i] + params.courant * (ez[i + 1u] - ez[i])) * damp;
}

@compute @workgroup_size(16, 16)
fn update_e(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    let w = params.width;
    if (x < 1u || y < 1u || x >= w || y >= params.height) {
        return;
    }
    let i = y * w + x;
    let curl = (hy[i] - hy[i - 1u]) - (hx[i] - hx[i - w]);
    var e = (ez[i] + params.courant * eps_inv[i] * curl) * (1.0 - sigma[i]);
    for (var k = 0u; k < params.num_sources; k = k + 1u) {
        let s = params.sources[k];
        if (u32(s.x) == x && u32(s.y) == y) {
            e = e + s.z;
        }
    }
    ez[i] = e;
}
