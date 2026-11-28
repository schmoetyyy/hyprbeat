//! Instanced quad pipeline (D-05, phase 3) — the visualizer's and the
//! gameplay scene's draw path.
//!
//! One pipeline draws every colored shape the views need: each instance
//! carries its top-left corner, its extent, an RGBA color and a SHAPE
//! word, so theming is free per-quad (D-05: "colors as instance
//! attributes"). The shape word selects the fragment coverage model —
//! solid rectangle (the timeline view), SDF disc and SDF ring (the
//! phase-4 gameplay scene: circles and approach/judgement rings stay
//! SDF quads in this atlas-free pipeline, Δ-V — the texture-atlas half
//! of D-05 is deferred to skin support / phase 8).
//!
//! Discipline inherited from `render::Uniforms` (render/mod.rs): bytes
//! are packed manually with `to_ne_bytes` so no `bytemuck` dependency
//! enters the tree (it is only a transitive wgpu dep), and the
//! `#[repr(C)]` layout is pinned by a unit test against the WGSL
//! contract in `quad.wgsl`.
//!
//! Composition: the pass LOADS the previous contents (`LoadOp::Load` —
//! the gradient pass cleared), so draw order is the caller's painter's
//! order (band, kiai, events, playhead in `render::timeline`); the
//! caller submits the encoder and presents.

use std::sync::atomic::{AtomicBool, Ordering};

/// The instanced-quad shader (§3.5), committed beside this module.
pub const QUAD_SHADER: &str = include_str!("quad.wgsl");

/// Bytes per quad instance; must match `struct Instance` in `quad.wgsl`
/// (pos vec2 at 0, size vec2 at 8, color vec4 at 16, shape vec4 at 32).
pub const QUAD_SIZE: usize = 48;

/// Bytes of the screen uniform (`res_log: vec2<f32>`).
pub const SCREEN_UNIFORM_SIZE: usize = 8;

/// Instance-buffer capacity. The timeline view draws one quad per event
/// (~4k on a 10-minute marathon); the gameplay scene's worst case (see
/// `render::sprites`) is 3 quads per VISIBLE circle plus one live
/// judgement-feedback ring per recent hit/miss — even the widest
/// visible-pending window (AR0's preempt 1800 ms + OD0's w50 200 ms)
/// holds only 40 circles at 20 notes/s stream density, with at most 6
/// feedback rings alive in the 300 ms window → 175 quads with the HUD
/// and cursor (round 3: two pip rows × 10 slots, no partial overlays),
/// 8192/175 ≈ 46.8× headroom. Pathological same-time stacks can
/// exceed it; anything beyond this is TRUNCATED (the first
/// `MAX_INSTANCES` quads are drawn) with one warn — the wallpaper keeps
/// rendering (I-08 posture), it never dies on a pathological map.
pub const MAX_INSTANCES: usize = 8192;

/// Shape-kind codes (the `shape.x` word). Rectangles stay the exact
/// pass-through of the phase-3 pipeline (the timeline view's pixels are
/// unchanged); discs and rings are the phase-4 SDF coverage models
/// (Δ-V).
pub const KIND_RECT: f32 = 0.0;
pub const KIND_DISC: f32 = 1.0;
pub const KIND_RING: f32 = 2.0;

/// One colored shape in logical (compositor) pixels, y-down.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quad {
    /// Top-left corner (for every kind — discs and rings derive their
    /// centre as `pos + size/2`).
    pub pos: [f32; 2],
    /// Width and height (the SDF kinds want square quads; non-square
    /// quads render as the matching ellipse).
    pub size: [f32; 2],
    /// Straight (non-premultiplied) alpha; RGB already converted for
    /// the target format via [`crate::render::color_for_format`].
    pub color: [f32; 4],
    /// Shape parameters, packed for the WGSL instance layout:
    /// `[kind, inner_fraction, aa_px, unused]`. `kind` is one of
    /// [`KIND_RECT`]/[`KIND_DISC`]/[`KIND_RING`]; `inner_fraction` is
    /// the ring's inner radius as a fraction of the quad's half extent
    /// (discs ignore it); `aa_px` is the antialiasing feather in logical
    /// px. Build via [`Quad::rect`]/[`Quad::disc`]/[`Quad::ring`] — the
    /// packing (and its pins) live there.
    pub shape: [f32; 4],
}

impl Quad {
    /// A solid rectangle — the phase-3 timeline shape, pixel-identical
    /// to it (the fragment shader short-circuits to the instance
    /// color).
    pub fn rect(pos: [f32; 2], size: [f32; 2], color: [f32; 4]) -> Self {
        Self {
            pos,
            size,
            color,
            shape: [KIND_RECT, 0.0, 0.0, 0.0],
        }
    }

    /// A filled disc of radius `r` logical px centred on `center`,
    /// feathered over `aa` logical px at the rim.
    pub fn disc(center: [f32; 2], r: f32, aa: f32, color: [f32; 4]) -> Self {
        Self {
            pos: [center[0] - r, center[1] - r],
            size: [2.0 * r, 2.0 * r],
            color,
            shape: [KIND_DISC, 0.0, aa, 0.0],
        }
    }

    /// A ring of line thickness `t` logical px centred on `center` at
    /// mid-radius `r` logical px, feathered over `aa` logical px on
    /// both edges. The quad spans `r ± t/2`; the inner fraction is
    /// `(r − t/2)/(r + t/2)` in the quad's half-extent units, so a
    /// constant `t` in px keeps its visual thickness whatever the
    /// playfield scale.
    pub fn ring(center: [f32; 2], r: f32, t: f32, aa: f32, color: [f32; 4]) -> Self {
        let outer = (r + t * 0.5).max(0.0);
        let inner = (r - t * 0.5).max(0.0);
        let f = if outer > 0.0 {
            (inner / outer).clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            pos: [center[0] - outer, center[1] - outer],
            size: [2.0 * outer, 2.0 * outer],
            color,
            shape: [KIND_RING, f, aa, 0.0],
        }
    }

    /// Pack into the 48-byte WGSL instance layout. Manual packing in the
    /// `render::Uniforms` style (native endian — every supported target
    /// is little-endian; no bytemuck, §4).
    pub fn to_bytes(self) -> [u8; QUAD_SIZE] {
        let mut b = [0u8; QUAD_SIZE];
        for (off, v) in [
            (0usize, self.pos[0]),
            (4, self.pos[1]),
            (8, self.size[0]),
            (12, self.size[1]),
            (16, self.color[0]),
            (20, self.color[1]),
            (24, self.color[2]),
            (28, self.color[3]),
            (32, self.shape[0]),
            (36, self.shape[1]),
            (40, self.shape[2]),
            (44, self.shape[3]),
        ] {
            b[off..off + 4].copy_from_slice(&v.to_ne_bytes());
        }
        b
    }
}

/// The instanced-quad pipeline and its buffers for one output format.
/// Created once per surface beside `render::Renderer`; carries no
/// per-frame state except the warn-once truncation flag.
pub struct QuadPipeline {
    pipeline: wgpu::RenderPipeline,
    screen: wgpu::Buffer,
    instances: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// Whether the over-capacity warning already fired (once per
    /// pipeline, not per frame at 165 Hz).
    warned_truncate: AtomicBool,
}

impl QuadPipeline {
    /// Build the pipeline for a specific output format; the format must
    /// match the view later passed to [`QuadPipeline::draw`].
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("hyprbeat quad shader"),
            source: wgpu::ShaderSource::Wgsl(QUAD_SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hyprbeat quad screen uniform"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(SCREEN_UNIFORM_SIZE as u64),
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("hyprbeat quad pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let instance_layout = wgpu::VertexBufferLayout {
            array_stride: QUAD_SIZE as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 0,
                    shader_location: 0,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 8,
                    shader_location: 1,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 16,
                    shader_location: 2,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 32,
                    shader_location: 3,
                },
            ],
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("hyprbeat quad pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[Some(instance_layout)],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let screen = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hyprbeat quad screen uniform"),
            size: SCREEN_UNIFORM_SIZE as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hyprbeat quad instance buffer"),
            size: (QUAD_SIZE * MAX_INSTANCES) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hyprbeat quad screen bind group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: screen.as_entire_binding(),
            }],
        });
        Self {
            pipeline,
            screen,
            instances,
            bind_group,
            warned_truncate: AtomicBool::new(false),
        }
    }

    /// Record one instanced draw over the existing frame contents
    /// (`LoadOp::Load` — the gradient pass cleared; the caller submits
    /// the encoder and presents). `logical` is the surface size in
    /// compositor units; the quads are specified in the same space. An
    /// empty slice records nothing.
    pub fn draw(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        logical: (f32, f32),
        instances: &[Quad],
    ) {
        let n = instances.len().min(MAX_INSTANCES);
        if n == 0 {
            return;
        }
        if n < instances.len() && !self.warned_truncate.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                count = instances.len(),
                max = MAX_INSTANCES,
                "too many quads for one draw — drawing the first {n}, dropping the rest \
                 (I-08: keep rendering)"
            );
        }
        let instances = &instances[..n];

        let mut screen_bytes = [0u8; SCREEN_UNIFORM_SIZE];
        screen_bytes[0..4].copy_from_slice(&logical.0.to_ne_bytes());
        screen_bytes[4..8].copy_from_slice(&logical.1.to_ne_bytes());
        queue.write_buffer(&self.screen, 0, &screen_bytes);

        let mut bytes = Vec::with_capacity(n * QUAD_SIZE);
        for q in instances {
            bytes.extend_from_slice(&q.to_bytes());
        }
        queue.write_buffer(&self.instances, 0, &bytes);

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("hyprbeat quad pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.instances.slice(..));
        pass.draw(0..6, 0..n as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The WGSL contract: stride 48, attributes at offsets 0/8/16/32 —
    /// mirrors `uniform_layout_is_pinned` in render/mod.rs. The shape
    /// word's disc/ring packing is pinned by the constructor tests
    /// below.
    #[test]
    fn quad_instance_layout_is_pinned() {
        assert_eq!(std::mem::size_of::<Quad>(), QUAD_SIZE);
        assert_eq!(QUAD_SIZE, 48);
        let q = Quad::rect([1.0, 2.0], [3.0, 4.0], [5.0, 6.0, 7.0, 8.0]);
        let b = q.to_bytes();
        let f32_at = |off: usize| f32::from_ne_bytes(b[off..off + 4].try_into().unwrap());
        assert_eq!(f32_at(0), 1.0, "pos.x");
        assert_eq!(f32_at(4), 2.0, "pos.y");
        assert_eq!(f32_at(8), 3.0, "size.w");
        assert_eq!(f32_at(12), 4.0, "size.h");
        assert_eq!(f32_at(16), 5.0, "color.r");
        assert_eq!(f32_at(20), 6.0, "color.g");
        assert_eq!(f32_at(24), 7.0, "color.b");
        assert_eq!(f32_at(28), 8.0, "color.a");
        assert_eq!(f32_at(32), KIND_RECT, "shape.kind");
        assert_eq!(f32_at(36), 0.0, "shape.inner");
        assert_eq!(f32_at(40), 0.0, "shape.aa");
        assert_eq!(f32_at(44), 0.0, "shape.unused");
    }

    /// Hand-computed SDF constructor pins: a disc's quad hugs its
    /// radius, and a ring's box spans mid-radius ± half thickness with
    /// the inner fraction in half-extent units (r=50, t=10 → outer 55,
    /// inner 45, f = 45/55).
    #[test]
    fn quad_shape_constructors_are_pinned() {
        let d = Quad::disc([100.0, 200.0], 10.0, 1.5, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(d.pos, [90.0, 190.0]);
        assert_eq!(d.size, [20.0, 20.0]);
        assert_eq!(d.shape, [KIND_DISC, 0.0, 1.5, 0.0]);

        let r = Quad::ring([100.0, 200.0], 50.0, 10.0, 2.0, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(r.pos, [45.0, 145.0]);
        assert_eq!(r.size, [110.0, 110.0]);
        let f = 45.0 / 55.0;
        assert_eq!(r.shape, [KIND_RING, f, 2.0, 0.0]);

        // degenerate: thickness swallowing the radius collapses to a
        // full disc band (inner fraction 0), never a negative box
        let fat = Quad::ring([0.0, 0.0], 5.0, 20.0, 1.0, [1.0; 4]);
        assert_eq!(fat.shape, [KIND_RING, 0.0, 1.0, 0.0]);
        assert_eq!(fat.size, [30.0, 30.0]);
    }
}
