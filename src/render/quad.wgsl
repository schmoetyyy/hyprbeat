// hyprbeat instanced-quad shader (D-05 — the geometry + per-instance-color
// half; the texture-atlas half is deferred to skin support / phase 8, Δ-V:
// the gameplay scene's circles/rings are SDF quads in this atlas-free
// pipeline). One screen uniform, one instance buffer, one draw call per
// layer batch (§3.5).
//
// The instance layout MUST match `render::pipeline::Quad` (see
// render/pipeline.rs):
//   0   pos    vec2  top-left corner in logical px (y-down)
//   8   size   vec2  extent in logical px
//   16  color  vec4  straight (non-premultiplied) alpha; RGB already
//                    converted for the target format on the CPU
//                    (render::color_for_format — the phase-1 discipline)
//   32  shape  vec4  [kind, inner_fraction, aa_px, unused]:
//                    kind 0 = solid rectangle (the phase-3 timeline shape,
//                    returned untouched — the timeline view's pixels are
//                    unchanged), 1 = SDF disc, 2 = SDF ring

struct Screen {
    res_log: vec2<f32>,
};

@group(0) @binding(0) var<uniform> screen: Screen;

struct Instance {
    @location(0) pos: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) shape: vec4<f32>,
};

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    // local coordinates in logical px, centred on the quad
    @location(1) local: vec2<f32>,
    // the quad's extent in logical px
    @location(2) extent: vec2<f32>,
    @location(3) shape: vec4<f32>,
};

@vertex
fn vs(@builtin(vertex_index) vi: u32, inst: Instance) -> VOut {
    // unit square as a 6-vertex triangle list
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );
    let c = corners[vi];
    let px = inst.pos + c * inst.size;
    // logical px (y-down from the top-left) -> NDC (y-up); the max()
    // guards a zero-size surface the same way the phase-1 shader does
    let r = max(screen.res_log, vec2<f32>(1.0, 1.0));
    let ndc = vec2<f32>(px.x / r.x * 2.0 - 1.0, 1.0 - px.y / r.y * 2.0);
    var o: VOut;
    o.pos = vec4<f32>(ndc, 0.0, 1.0);
    o.color = inst.color;
    o.local = c * inst.size - inst.size * 0.5;
    o.extent = inst.size;
    o.shape = inst.shape;
    return o;
}

@fragment
fn fs(v: VOut) -> @location(0) vec4<f32> {
    // blending (src: alpha, dst: 1-src-alpha) is set on the pipeline;
    // the shader only scales the instance color's alpha by coverage.
    //
    // "Unit space": the pixel divided by the quad's half extent per
    // axis, so length(p) = 1 at the quad edge and a non-square quad
    // renders as the matching ellipse (the SDF callers use square
    // quads). The shape's logical-px feather becomes unit space via the
    // pixel radius; the 0.0039 floor keeps smoothstep's interval
    // non-empty for arbitrarily large quads.
    if (v.shape.x < 0.5) {
        return v.color; // rectangle — the phase-3 pass-through
    }
    let half = max(v.extent * 0.5, vec2<f32>(0.5));
    let p = v.local / half;
    let d = length(p);
    let r_px = max(min(half.x, half.y), 1.0);
    let aa = clamp(v.shape.z / r_px, 0.0039, 0.5);
    if (v.shape.x < 1.5) {
        // disc: fully covered inside, feathered across ±aa at the rim
        let t = 1.0 - smoothstep(1.0 - aa, 1.0 + aa, d);
        return vec4<f32>(v.color.rgb, v.color.a * t);
    }
    // ring: the band [inner, 1.0] in unit space, feathered on both
    // edges — `dd` is the (signed-negative) distance out of the band
    let inner = clamp(v.shape.y, 0.0, 1.0);
    let dd = max(inner - d, d - 1.0);
    let t = 1.0 - smoothstep(-aa, aa, dd);
    return vec4<f32>(v.color.rgb, v.color.a * t);
}
