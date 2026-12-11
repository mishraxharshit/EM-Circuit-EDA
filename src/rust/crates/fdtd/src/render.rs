//! Draws the simulation on screen (or into an image) straight from GPU memory.

use bytemuck::{Pod, Zeroable};

use crate::gpu::{GpuContext, GpuSim};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct View {
    grid: [f32; 2],
    window: [f32; 2],
    gain: f32,
    pad: [f32; 3],
}

/// Fragment-shader renderer for a [`GpuSim`].
pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    view_buffer: wgpu::Buffer,
    bind_group: Option<wgpu::BindGroup>,
    format: wgpu::TextureFormat,
}

impl Renderer {
    /// Create a renderer that draws into targets of the given texture format.
    pub fn new(ctx: &GpuContext, format: wgpu::TextureFormat) -> Self {
        let device = &ctx.device;
        let read_only_storage = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("render layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                read_only_storage(1),
                read_only_storage(2),
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("render.wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/render.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("render pipeline layout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("render pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: "vs_main",
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: "fs_main",
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let view_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("view"),
            size: std::mem::size_of::<View>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Renderer {
            pipeline,
            layout,
            view_buffer,
            bind_group: None,
            format,
        }
    }

    /// Point the renderer at a simulation. Call again after creating a new `GpuSim`.
    pub fn bind(&mut self, ctx: &GpuContext, sim: &GpuSim) {
        self.bind_group = Some(ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("render bind group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.view_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: sim.ez_buffer().as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: sim.eps_inv_buffer().as_entire_binding(),
                },
            ],
        }));
    }

    /// Draw the bound simulation into `target`, whose size in pixels is `window`.
    /// `gain` scales the field before colouring (|Ez| * gain = 1 is full colour).
    pub fn render(
        &self,
        ctx: &GpuContext,
        target: &wgpu::TextureView,
        window: (u32, u32),
        grid: (usize, usize),
        gain: f32,
    ) {
        let bind_group = self
            .bind_group
            .as_ref()
            .expect("call bind() before render()");
        let view = View {
            grid: [grid.0 as f32, grid.1 as f32],
            window: [window.0 as f32, window.1 as f32],
            gain,
            pad: [0.0; 3],
        };
        ctx.queue
            .write_buffer(&self.view_buffer, 0, bytemuck::bytes_of(&view));
        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("render"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("render pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        ctx.queue.submit([encoder.finish()]);
    }

    /// Render into an off-screen image and return RGBA8 pixels (rows top to bottom).
    /// The renderer must have been created with `TextureFormat::Rgba8Unorm`.
    pub fn render_to_rgba(
        &self,
        ctx: &GpuContext,
        size: (u32, u32),
        grid: (usize, usize),
        gain: f32,
    ) -> Result<Vec<u8>, String> {
        if self.format != wgpu::TextureFormat::Rgba8Unorm {
            return Err("render_to_rgba needs a renderer created with Rgba8Unorm".into());
        }
        let (w, h) = size;
        let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.render(ctx, &view, size, grid, gain);

        let padded_row = (w * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let staging = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("image readback"),
            size: (padded_row * h) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("image copy"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &staging,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        ctx.queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        ctx.device.poll(wgpu::Maintain::Wait);
        rx.recv()
            .map_err(|_| "image readback was cancelled".to_string())?
            .map_err(|e| format!("image readback failed: {e}"))?;
        let data = slice.get_mapped_range();
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h as usize {
            let start = row * padded_row as usize;
            pixels.extend_from_slice(&data[start..start + (w * 4) as usize]);
        }
        drop(data);
        staging.unmap();
        Ok(pixels)
    }
}

/// Map a pixel position in the window to a grid cell, using the same fit-with-aspect-ratio
/// layout as the shader. Returns `None` outside the drawn grid.
pub fn window_to_grid(
    window: (f32, f32),
    grid: (usize, usize),
    pixel: (f32, f32),
) -> Option<(usize, usize)> {
    let scale = (window.0 / grid.0 as f32).min(window.1 / grid.1 as f32);
    let offset = (
        (window.0 - grid.0 as f32 * scale) / 2.0,
        (window.1 - grid.1 as f32 * scale) / 2.0,
    );
    let gx = (pixel.0 - offset.0) / scale;
    let gy = (pixel.1 - offset.1) / scale;
    if gx < 0.0 || gy < 0.0 || gx >= grid.0 as f32 || gy >= grid.1 as f32 {
        None
    } else {
        Some((gx as usize, gy as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::window_to_grid;

    #[test]
    fn square_window_maps_linearly() {
        assert_eq!(
            window_to_grid((800.0, 800.0), (400, 400), (0.5, 0.5)),
            Some((0, 0))
        );
        assert_eq!(
            window_to_grid((800.0, 800.0), (400, 400), (400.0, 200.0)),
            Some((200, 100))
        );
        assert_eq!(
            window_to_grid((800.0, 800.0), (400, 400), (799.9, 799.9)),
            Some((399, 399))
        );
    }

    #[test]
    fn wide_window_has_empty_bars_left_and_right() {
        // 1000x500 window, 100x100 grid: drawn 500x500, centred, starting at x = 250.
        assert_eq!(
            window_to_grid((1000.0, 500.0), (100, 100), (100.0, 250.0)),
            None
        );
        assert_eq!(
            window_to_grid((1000.0, 500.0), (100, 100), (250.1, 0.1)),
            Some((0, 0))
        );
        assert_eq!(
            window_to_grid((1000.0, 500.0), (100, 100), (500.0, 250.0)),
            Some((50, 50))
        );
        assert_eq!(
            window_to_grid((1000.0, 500.0), (100, 100), (760.0, 250.0)),
            None
        );
    }
}
