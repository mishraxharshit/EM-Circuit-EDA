//! GPU solver: the same 2D TMz FDTD scheme as `cpu.rs`, as wgpu compute shaders.
//!
//! wgpu runs on Vulkan, DirectX 12 and Metal, so the same code uses an NVIDIA, AMD or Intel
//! GPU. [`GpuContext::is_software`] tells you if the "GPU" is really a CPU emulation.

use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::scene::{self, Scene, Source, COURANT, MAX_SOURCES};

/// Steps recorded into one command buffer. Per-step parameters live in one uniform buffer
/// and are selected with a dynamic offset, so a batch needs only one upload.
const MAX_BATCH: usize = 64;

/// An open GPU device.
pub struct GpuContext {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter_info: wgpu::AdapterInfo,
}

impl GpuContext {
    /// A wgpu instance. Set the environment variable `WGPU_BACKEND` to `vulkan`, `dx12`,
    /// `metal` or `gl` to force one graphics API; by default all are allowed.
    pub fn new_instance() -> wgpu::Instance {
        wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::util::backend_bits_from_env().unwrap_or_else(wgpu::Backends::all),
            ..Default::default()
        })
    }

    /// Open the best available adapter without a window (tests, screenshots).
    pub fn new_headless() -> Result<Self, String> {
        let instance = Self::new_instance();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .ok_or_else(|| {
            "no GPU adapter found (no Vulkan, DirectX 12 or Metal device)".to_string()
        })?;
        Self::from_adapter(&adapter)
    }

    /// Open a device on an adapter that the caller already chose (for example one that can
    /// draw to a given window).
    pub fn from_adapter(adapter: &wgpu::Adapter) -> Result<Self, String> {
        let request = |limits: wgpu::Limits| {
            pollster::block_on(adapter.request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("em_circuit_eda"),
                    required_features: wgpu::Features::empty(),
                    required_limits: limits,
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            ))
        };
        let (device, queue) = request(wgpu::Limits::default())
            .or_else(|_| request(wgpu::Limits::downlevel_defaults()))
            .map_err(|e| format!("cannot open the GPU: {e}"))?;
        Ok(GpuContext {
            device,
            queue,
            adapter_info: adapter.get_info(),
        })
    }

    /// True when the adapter is a CPU emulation (for example llvmpipe), not a real GPU.
    pub fn is_software(&self) -> bool {
        self.adapter_info.device_type == wgpu::DeviceType::Cpu
    }

    /// One line describing the adapter, for logs and window titles.
    pub fn describe(&self) -> String {
        format!(
            "{} [{:?}, {:?}]",
            self.adapter_info.name, self.adapter_info.device_type, self.adapter_info.backend
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    width: u32,
    height: u32,
    courant: f32,
    num_sources: u32,
    /// x, y, value for this step, unused.
    sources: [[f32; 4]; MAX_SOURCES],
}

fn align_up(value: u64, alignment: u64) -> u64 {
    value.div_ceil(alignment) * alignment
}

/// The simulation state on the GPU.
pub struct GpuSim {
    pub width: usize,
    pub height: usize,
    ez: wgpu::Buffer,
    hx: wgpu::Buffer,
    hy: wgpu::Buffer,
    eps_inv: wgpu::Buffer,
    params: wgpu::Buffer,
    param_stride: u64,
    bind_group: wgpu::BindGroup,
    pipeline_h: wgpu::ComputePipeline,
    pipeline_e: wgpu::ComputePipeline,
    initial_sources: Vec<Source>,
    sources: Vec<Source>,
    /// Number of steps recorded so far.
    pub step: u64,
}

impl GpuSim {
    pub fn new(ctx: &GpuContext, scene: &Scene) -> Self {
        for s in &scene.sources {
            assert!(
                s.x >= 1 && s.x < scene.width && s.y >= 1 && s.y < scene.height,
                "sources must lie inside the grid, not on its first row or column"
            );
        }
        assert!(scene.sources.len() <= MAX_SOURCES, "too many sources");
        let device = &ctx.device;
        let cells = (scene.width * scene.height) as u64;
        let field = |label: &str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: cells * 4,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let constant = |label: &str, data: &[f32]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: bytemuck::cast_slice(data),
                usage: wgpu::BufferUsages::STORAGE,
            })
        };
        let (ez, hx, hy) = (field("ez"), field("hx"), field("hy"));
        let eps_inv = constant("eps_inv", &scene.eps_inv);
        let sigma = constant("sigma", &scene.sigma);

        let params_size = std::mem::size_of::<Params>() as u64;
        let alignment = device.limits().min_uniform_buffer_offset_alignment as u64;
        let param_stride = align_up(params_size, alignment);
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("params"),
            size: param_stride * MAX_BATCH as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let storage = |binding: u32, read_only: bool| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fdtd layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: NonZeroU64::new(params_size),
                    },
                    count: None,
                },
                storage(1, false),
                storage(2, false),
                storage(3, false),
                storage(4, true),
                storage(5, true),
            ],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fdtd bind group"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &params,
                        offset: 0,
                        size: NonZeroU64::new(params_size),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: ez.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: hx.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: hy.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: eps_inv.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: sigma.as_entire_binding(),
                },
            ],
        });

        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fdtd.wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/fdtd.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("fdtd pipeline layout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let make_pipeline = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                module: &module,
                entry_point: entry,
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            })
        };

        GpuSim {
            width: scene.width,
            height: scene.height,
            ez,
            hx,
            hy,
            eps_inv,
            params,
            param_stride,
            bind_group,
            pipeline_h: make_pipeline("update_h"),
            pipeline_e: make_pipeline("update_e"),
            initial_sources: scene.sources.clone(),
            sources: scene.sources.clone(),
            step: 0,
        }
    }

    /// Buffer holding Ez (read by the renderer).
    pub fn ez_buffer(&self) -> &wgpu::Buffer {
        &self.ez
    }

    /// Buffer holding 1 / permittivity (read by the renderer).
    pub fn eps_inv_buffer(&self) -> &wgpu::Buffer {
        &self.eps_inv
    }

    /// Advance by `n` steps. Work is queued on the GPU; this returns without waiting.
    pub fn step(&mut self, ctx: &GpuContext, n: usize) {
        let mut remaining = n;
        while remaining > 0 {
            let batch = remaining.min(MAX_BATCH);
            self.step_batch(ctx, batch);
            remaining -= batch;
        }
    }

    fn step_batch(&mut self, ctx: &GpuContext, batch: usize) {
        let stride = self.param_stride as usize;
        let mut bytes = vec![0u8; stride * batch];
        for j in 0..batch {
            let step = self.step + j as u64;
            let mut p = Params::zeroed();
            p.width = self.width as u32;
            p.height = self.height as u32;
            p.courant = COURANT;
            for (k, src) in self.sources.iter().enumerate() {
                p.sources[k] = [src.x as f32, src.y as f32, src.value(step), 0.0];
            }
            p.num_sources = self.sources.len() as u32;
            let size = std::mem::size_of::<Params>();
            bytes[j * stride..j * stride + size].copy_from_slice(bytemuck::bytes_of(&p));
        }
        ctx.queue.write_buffer(&self.params, 0, &bytes);

        let groups_x = (self.width as u32).div_ceil(16);
        let groups_y = (self.height as u32).div_ceil(16);
        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("fdtd steps"),
            });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            for j in 0..batch {
                let offset = (j as u64 * self.param_stride) as u32;
                pass.set_pipeline(&self.pipeline_h);
                pass.set_bind_group(0, &self.bind_group, &[offset]);
                pass.dispatch_workgroups(groups_x, groups_y, 1);
                pass.set_pipeline(&self.pipeline_e);
                pass.set_bind_group(0, &self.bind_group, &[offset]);
                pass.dispatch_workgroups(groups_x, groups_y, 1);
            }
        }
        ctx.queue.submit([encoder.finish()]);
        self.step += batch as u64;
        let now = self.step;
        self.sources.retain(|s| !s.finished(now));
    }

    /// Start a Ricker pulse at a cell, now (for example where the user clicked).
    pub fn add_pulse(&mut self, x: usize, y: usize, period: f32) {
        let x = x.clamp(1, self.width - 1);
        let y = y.clamp(1, self.height - 1);
        scene::add_pulse(&mut self.sources, x, y, period, self.step);
    }

    /// Set all fields to zero and restore the scene's own sources.
    pub fn reset(&mut self, ctx: &GpuContext) {
        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("reset"),
            });
        for buffer in [&self.ez, &self.hx, &self.hy] {
            encoder.clear_buffer(buffer, 0, None);
        }
        ctx.queue.submit([encoder.finish()]);
        self.step = 0;
        self.sources = self.initial_sources.clone();
    }

    /// Copy Ez back to the CPU (waits for the GPU to finish).
    pub fn read_ez(&self, ctx: &GpuContext) -> Result<Vec<f32>, String> {
        let size = (self.width * self.height * 4) as u64;
        let staging = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ez readback"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("readback"),
            });
        encoder.copy_buffer_to_buffer(&self.ez, 0, &staging, 0, size);
        ctx.queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        ctx.device.poll(wgpu::Maintain::Wait);
        rx.recv()
            .map_err(|_| "GPU readback was cancelled".to_string())?
            .map_err(|e| format!("GPU readback failed: {e}"))?;
        let data = slice.get_mapped_range();
        let values = bytemuck::cast_slice::<u8, f32>(&data).to_vec();
        drop(data);
        staging.unmap();
        Ok(values)
    }
}
