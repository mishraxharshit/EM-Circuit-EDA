// Draws the Ez field straight from the simulation buffer (no copy back to the CPU).
//   red / orange: positive Ez        blue: negative Ez
//   greenish tint: dielectric        light grey: perfect conductor

struct View {
    grid: vec2<f32>,    // simulation size in cells
    window: vec2<f32>,  // target size in pixels
    gain: f32,
    pad0: f32,
    pad1: f32,
    pad2: f32,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> ez: array<f32>;
@group(0) @binding(2) var<storage, read> eps_inv: array<f32>;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    // One big triangle that covers the whole target.
    var corners = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    var out: VsOut;
    out.pos = vec4<f32>(corners[vi], 0.0, 1.0);
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    // Fit the grid into the window keeping its aspect ratio (same maths as window_to_grid).
    let scale = min(view.window.x / view.grid.x, view.window.y / view.grid.y);
    let size = view.grid * scale;
    let offset = (view.window - size) * 0.5;
    let g = (in.pos.xy - offset) / scale;
    if (g.x < 0.0 || g.y < 0.0 || g.x >= view.grid.x || g.y >= view.grid.y) {
        return vec4<f32>(0.02, 0.02, 0.03, 1.0);
    }
    let cell = vec2<u32>(g);
    let idx = cell.y * u32(view.grid.x) + cell.x;
    // Square-root compression: weak far-field ripples stay visible next to the strong source.
    let x = ez[idx] * view.gain;
    let v = sign(x) * sqrt(min(abs(x), 1.0));
    let e = eps_inv[idx];

    if (e == 0.0) {
        return vec4<f32>(0.78, 0.80, 0.84, 1.0);
    }
    var col = vec3<f32>(0.05, 0.05, 0.07);
    if (e < 0.999) {
        col = col + vec3<f32>(0.0, 0.07, 0.05) * min(1.0 / e - 1.0, 4.0);
    }
    let a = abs(v);
    if (v > 0.0) {
        col = mix(col, vec3<f32>(1.0, 0.45, 0.12), a);
    } else {
        col = mix(col, vec3<f32>(0.18, 0.55, 1.0), a);
    }
    return vec4<f32>(col, 1.0);
}
