// Periodic 3-torus (T^3) geodesic SDF raymarcher for the Torus Soap room (#551).
// Phase selection (Ball / Tube / Slab) and exact characteristic dimensions are
// driven solely by numinous-core::rooms::torus_isoperimetric via uniforms so CPU
// and GPU never duplicate domain transition thresholds.

struct TorusSdfUniforms {
    width: u32,
    height: u32,
    phase_id: u32,
    _pad0: u32,
    volume: f32,
    radius_or_half: f32,
    phase_t: f32,
    _pad1: f32,
};

@group(0) @binding(0) var<uniform> params: TorusSdfUniforms;
@group(0) @binding(1) var<storage, read_write> output: array<u32>;

fn periodic_sdf(p: vec3<f32>) -> f32 {
    let q = fract(p + vec3<f32>(0.5, 0.5, 0.5)) - vec3<f32>(0.5, 0.5, 0.5);
    if (params.phase_id == 0u) {
        return length(q) - params.radius_or_half;
    }
    if (params.phase_id == 1u) {
        return length(q.xy) - params.radius_or_half;
    }
    return abs(q.z) - params.radius_or_half;
}

fn estimate_normal(p: vec3<f32>) -> vec3<f32> {
    let eps = 0.0025;
    let dx = periodic_sdf(p + vec3<f32>(eps, 0.0, 0.0)) - periodic_sdf(p - vec3<f32>(eps, 0.0, 0.0));
    let dy = periodic_sdf(p + vec3<f32>(0.0, eps, 0.0)) - periodic_sdf(p - vec3<f32>(0.0, eps, 0.0));
    let dz = periodic_sdf(p + vec3<f32>(0.0, 0.0, eps)) - periodic_sdf(p - vec3<f32>(0.0, 0.0, eps));
    return normalize(vec3<f32>(dx, dy, dz));
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.width || gid.y >= params.height) {
        return;
    }
    let aspect = f32(params.width) / f32(params.height);
    let sx = ((f32(gid.x) + 0.5) / f32(params.width) - 0.5) * 2.0 * aspect;
    let sy = (0.5 - (f32(gid.y) + 0.5) / f32(params.height)) * 2.0;

    let yaw = 0.08 * sin(6.2831855 * params.phase_t);
    let cy = cos(yaw);
    let syw = sin(yaw);

    let ro = vec3<f32>(-1.35 * syw, 0.14, -1.35 * cy);
    let base_rd = normalize(vec3<f32>(sx, sy, 1.75));
    let rd = normalize(vec3<f32>(
        base_rd.x * cy - base_rd.z * syw,
        base_rd.y,
        base_rd.x * syw + base_rd.z * cy,
    ));

    var t = 0.0;
    var hit = false;
    for (var step = 0u; step < 36u; step = step + 1u) {
        let p = ro + rd * t;
        let d = periodic_sdf(p);
        if (d < 0.003) {
            hit = true;
            break;
        }
        t = t + max(d * 0.85, 0.004);
        if (t > 4.5) {
            break;
        }
    }

    var color = vec3<f32>(12.0, 16.0, 28.0) / 255.0;
    if (hit) {
        let n = estimate_normal(ro + rd * t);
        let light = normalize(vec3<f32>(0.45, 0.72, -0.52));
        let diff = max(dot(n, light), 0.0);
        var albedo = vec3<f32>(0.28, 0.74, 0.86);
        if (params.phase_id == 1u) {
            albedo = vec3<f32>(0.84, 0.70, 0.34);
        } else if (params.phase_id == 2u) {
            albedo = vec3<f32>(0.54, 0.82, 0.58);
        }
        let fog = exp(-0.18 * t);
        color = mix(color, albedo * (0.28 + 0.72 * diff), fog);
    }

    let r = u32(round(clamp(color.x, 0.0, 1.0) * 255.0));
    let g = u32(round(clamp(color.y, 0.0, 1.0) * 255.0));
    let b = u32(round(clamp(color.z, 0.0, 1.0) * 255.0));
    output[gid.y * params.width + gid.x] = r | (g << 8u) | (b << 16u) | (255u << 24u);
}
