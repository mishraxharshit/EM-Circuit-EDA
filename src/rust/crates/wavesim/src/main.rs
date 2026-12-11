//! wavesim: a live 2D electromagnetic wave simulation that runs on the GPU.
//!
//! Window mode:   cargo run -p wavesim --release
//! Screenshot:    cargo run -p wavesim --release -- --headless --scene 1 --steps 600 --out lens.png

use std::sync::Arc;
use std::time::{Duration, Instant};

use em_circuit_eda_fdtd::gpu::{GpuContext, GpuSim};
use em_circuit_eda_fdtd::render::{window_to_grid, Renderer};
use em_circuit_eda_fdtd::scene::{scene_by_index, SCENE_NAMES};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

const USAGE: &str = "wavesim: live GPU electromagnetic wave simulation (2D, TMz)

USAGE:
    wavesim [--scene N] [--grid N]
    wavesim --headless [--scene N] [--grid N] [--steps S] [--out FILE.png]

OPTIONS:
    --scene N    start scene, 1-4 (1 double slit, 2 lens, 3 cavity, 4 free space)  [default 1]
    --grid N     grid is N x N cells, 128-4096                                       [default 1024]
    --headless   no window: run S steps, save the picture as a PNG and exit
    --steps S    steps to run in headless mode                                       [default 600]
    --out FILE   PNG file for headless mode                                          [default wavesim.png]
    -h, --help   show this text

WINDOW KEYS:
    Space pause    R reset    1-4 scene    Up/Down steps per frame    [ ] brightness    Esc quit
    Left mouse button: fire a pulse at the cursor

Environment: WGPU_BACKEND=vulkan|dx12|metal|gl forces a graphics API.";

struct Options {
    scene: usize,
    grid: usize,
    headless: bool,
    steps: usize,
    out: String,
}

fn parse_args() -> Result<Option<Options>, String> {
    let mut o = Options {
        scene: 0,
        grid: 1024,
        headless: false,
        steps: 600,
        out: "wavesim.png".into(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--headless" => o.headless = true,
            "--scene" => {
                let n: usize = value("--scene")?
                    .parse()
                    .map_err(|_| "--scene must be a number 1-4".to_string())?;
                if !(1..=SCENE_NAMES.len()).contains(&n) {
                    return Err(format!(
                        "--scene must be between 1 and {}",
                        SCENE_NAMES.len()
                    ));
                }
                o.scene = n - 1;
            }
            "--grid" => {
                o.grid = value("--grid")?
                    .parse()
                    .map_err(|_| "--grid must be a number".to_string())?;
                if !(128..=4096).contains(&o.grid) {
                    return Err("--grid must be between 128 and 4096".into());
                }
            }
            "--steps" => {
                o.steps = value("--steps")?
                    .parse()
                    .map_err(|_| "--steps must be a number".to_string())?
            }
            "--out" => o.out = value("--out")?,
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(Some(o))
}

fn main() {
    match parse_args() {
        Ok(Some(options)) => {
            let result = if options.headless {
                run_headless(&options)
            } else {
                run_window(&options)
            };
            if let Err(e) = result {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
        Ok(None) => println!("{USAGE}"),
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            std::process::exit(2);
        }
    }
}

fn warn_if_software(ctx: &GpuContext) {
    println!("GPU: {}", ctx.describe());
    if ctx.is_software() {
        eprintln!(
            "WARNING: this adapter is a CPU emulation, not a real GPU. It works but will be slow.\n\
             On WSL this usually means the NVIDIA GPU is not visible to Vulkan; build and run on\n\
             native Windows instead (see crates/wavesim/README.md)."
        );
    }
}

fn run_headless(o: &Options) -> Result<(), String> {
    let ctx = GpuContext::new_headless()?;
    warn_if_software(&ctx);
    let scene = scene_by_index(o.scene, o.grid, o.grid);
    let gain = scene.gain;
    let mut sim = GpuSim::new(&ctx, &scene);
    let started = Instant::now();
    sim.step(&ctx, o.steps);
    // Reading the field back waits for the GPU, so the timing below is honest.
    sim.read_ez(&ctx)?;
    let secs = started.elapsed().as_secs_f64();
    println!(
        "{}: {} steps on {}x{} in {:.2} s ({:.1} Mcell-updates/s)",
        SCENE_NAMES[o.scene],
        o.steps,
        o.grid,
        o.grid,
        secs,
        (o.steps * o.grid * o.grid) as f64 / secs / 1e6
    );

    let mut renderer = Renderer::new(&ctx, wgpu::TextureFormat::Rgba8Unorm);
    renderer.bind(&ctx, &sim);
    let size = o.grid as u32;
    let pixels = renderer.render_to_rgba(&ctx, (size, size), (o.grid, o.grid), gain)?;
    let file =
        std::fs::File::create(&o.out).map_err(|e| format!("cannot create {}: {e}", o.out))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), size, size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&pixels)
        .map_err(|e| e.to_string())?;
    println!("wrote {}", o.out);
    Ok(())
}

fn run_window(o: &Options) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| format!("cannot create the event loop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        scene_index: o.scene,
        grid: o.grid,
        state: None,
        error: None,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("event loop failed: {e}"))?;
    match app.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

struct Gfx {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    ctx: GpuContext,
    sim: GpuSim,
    renderer: Renderer,
    gain: f32,
    paused: bool,
    steps_per_frame: usize,
    cursor: (f32, f32),
    frames: u32,
    stepped: u64,
    last_report: Instant,
    rate: (f64, f64),
}

struct App {
    scene_index: usize,
    grid: usize,
    state: Option<Gfx>,
    error: Option<String>,
}

impl App {
    fn init(&self, event_loop: &ActiveEventLoop) -> Result<Gfx, String> {
        let attributes = Window::default_attributes()
            .with_title("wavesim")
            .with_inner_size(winit::dpi::LogicalSize::new(900.0, 900.0));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .map_err(|e| format!("cannot create the window: {e}"))?,
        );
        let instance = GpuContext::new_instance();
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| format!("cannot create the drawing surface: {e}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .ok_or("no GPU adapter can draw to this window")?;
        let ctx = GpuContext::from_adapter(&adapter)?;
        warn_if_software(&ctx);

        let caps = surface.get_capabilities(&adapter);
        // A non-sRGB format keeps the colours exactly as the shader writes them.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .unwrap_or(caps.formats[0]);
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&ctx.device, &config);

        let scene = scene_by_index(self.scene_index, self.grid, self.grid);
        let gain = scene.gain;
        let sim = GpuSim::new(&ctx, &scene);
        let mut renderer = Renderer::new(&ctx, format);
        renderer.bind(&ctx, &sim);
        Ok(Gfx {
            window,
            surface,
            config,
            ctx,
            sim,
            renderer,
            gain,
            paused: false,
            steps_per_frame: 4,
            cursor: (0.0, 0.0),
            frames: 0,
            stepped: 0,
            last_report: Instant::now(),
            rate: (0.0, 0.0),
        })
    }
}

impl Gfx {
    fn load_scene(&mut self, index: usize, grid: usize) {
        let scene = scene_by_index(index, grid, grid);
        self.gain = scene.gain;
        self.sim = GpuSim::new(&self.ctx, &scene);
        self.renderer.bind(&self.ctx, &self.sim);
        self.update_title(index);
    }

    fn update_title(&self, scene_index: usize) {
        self.window.set_title(&format!(
            "wavesim | {} | {} | {}x{} | {} steps/frame | {:.0} steps/s | {:.0} Mcell/s{}",
            self.ctx.adapter_info.name,
            SCENE_NAMES[scene_index],
            self.sim.width,
            self.sim.height,
            self.steps_per_frame,
            self.rate.0,
            self.rate.1,
            if self.paused { " | PAUSED" } else { "" }
        ));
    }

    fn redraw(&mut self, scene_index: usize) {
        if !self.paused {
            self.sim.step(&self.ctx, self.steps_per_frame);
            self.stepped += self.steps_per_frame as u64;
        }
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.ctx.device, &self.config);
                return;
            }
            Err(wgpu::SurfaceError::Timeout) => return,
            Err(e) => {
                eprintln!("drawing failed: {e}");
                return;
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.renderer.render(
            &self.ctx,
            &view,
            (self.config.width, self.config.height),
            (self.sim.width, self.sim.height),
            self.gain,
        );
        frame.present();

        self.frames += 1;
        let elapsed = self.last_report.elapsed();
        if elapsed >= Duration::from_millis(500) {
            let secs = elapsed.as_secs_f64();
            let steps_per_s = self.stepped as f64 / secs;
            self.rate = (
                steps_per_s,
                steps_per_s * (self.sim.width * self.sim.height) as f64 / 1e6,
            );
            self.frames = 0;
            self.stepped = 0;
            self.last_report = Instant::now();
            self.update_title(scene_index);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        match self.init(event_loop) {
            Ok(gfx) => {
                gfx.update_title(self.scene_index);
                gfx.window.request_redraw();
                self.state = Some(gfx);
            }
            Err(e) => {
                self.error = Some(e);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(gfx) = self.state.as_mut() else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if size.width > 0 && size.height > 0 {
                    gfx.config.width = size.width;
                    gfx.config.height = size.height;
                    gfx.surface.configure(&gfx.ctx.device, &gfx.config);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                gfx.cursor = (position.x as f32, position.y as f32)
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let window = (gfx.config.width as f32, gfx.config.height as f32);
                let grid = (gfx.sim.width, gfx.sim.height);
                if let Some((x, y)) = window_to_grid(window, grid, gfx.cursor) {
                    gfx.sim.add_pulse(x, y, 24.0 * grid.0 as f32 / 1024.0);
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match &event.logical_key {
                    Key::Named(NamedKey::Escape) => event_loop.exit(),
                    Key::Named(NamedKey::Space) => gfx.paused = !gfx.paused,
                    Key::Named(NamedKey::ArrowUp) => {
                        gfx.steps_per_frame = (gfx.steps_per_frame + 1).min(64)
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        gfx.steps_per_frame = gfx.steps_per_frame.saturating_sub(1).max(1)
                    }
                    Key::Character(c) => match c.as_str() {
                        "r" | "R" => gfx.sim.reset(&gfx.ctx),
                        "[" => gfx.gain /= 1.25,
                        "]" => gfx.gain *= 1.25,
                        "1" | "2" | "3" | "4" => {
                            let index = c.as_str().parse::<usize>().unwrap_or(1) - 1;
                            self.scene_index = index;
                            gfx.load_scene(index, self.grid);
                        }
                        _ => {}
                    },
                    _ => {}
                }
                gfx.update_title(self.scene_index);
            }
            WindowEvent::RedrawRequested => {
                gfx.redraw(self.scene_index);
                gfx.window.request_redraw();
            }
            _ => {}
        }
    }
}
