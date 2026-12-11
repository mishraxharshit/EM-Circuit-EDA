//! The GPU solver must reproduce the CPU reference solver.
//!
//! Needs a Vulkan, DirectX 12 or Metal adapter. A software adapter (llvmpipe) is fine for
//! checking correctness. Without any adapter the tests are skipped with a message; set
//! `REQUIRE_GPU=1` to make that a failure instead (for CI machines that should have one).

use em_circuit_eda_fdtd::cpu::CpuSim;
use em_circuit_eda_fdtd::gpu::{GpuContext, GpuSim};
use em_circuit_eda_fdtd::scene::{scene_by_index, Scene, Source, Waveform, SCENE_NAMES};

fn context() -> Option<GpuContext> {
    match GpuContext::new_headless() {
        Ok(ctx) => {
            println!("adapter: {}", ctx.describe());
            Some(ctx)
        }
        Err(message) => {
            assert!(
                std::env::var("REQUIRE_GPU").is_err(),
                "REQUIRE_GPU is set but: {message}"
            );
            println!("SKIPPED (no GPU adapter): {message}");
            None
        }
    }
}

/// Largest difference between the two Ez fields, relative to the largest CPU value.
fn relative_difference(cpu: &[f32], gpu: &[f32]) -> (f32, f32) {
    assert_eq!(cpu.len(), gpu.len());
    let peak = cpu.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
    let diff = cpu
        .iter()
        .zip(gpu)
        .fold(0.0_f32, |m, (a, b)| m.max((a - b).abs()));
    (diff / peak.max(1e-30), peak)
}

#[test]
fn gpu_matches_cpu_on_a_scene_with_all_features() {
    let Some(ctx) = context() else { return };
    // Conductor wall with a slit, a dielectric disc, the absorbing sponge, a sine source,
    // and a pulse added half way, so every code path of the shader is used.
    let mut scene = Scene::new("parity", 180, 150);
    scene.fill_where(0.0, |x, y| {
        (60.0..64.0).contains(&x) && (y - 75.0).abs() > 8.0
    });
    scene.fill_where(0.25, |x, y| {
        (x - 120.0).powi(2) + (y - 75.0).powi(2) < 400.0
    });
    scene.sources.push(Source {
        x: 30,
        y: 75,
        amplitude: 1.0,
        waveform: Waveform::Sine { period: 24.0 },
        start: 0,
    });

    let mut cpu = CpuSim::new(&scene);
    let mut gpu = GpuSim::new(&ctx, &scene);
    cpu.run(100);
    gpu.step(&ctx, 100);
    cpu.add_pulse(150, 40, 20.0);
    gpu.add_pulse(150, 40, 20.0);
    cpu.run(200);
    gpu.step(&ctx, 200); // 200 steps = three batches, which also tests the batching
    assert_eq!(gpu.step, 300);

    let gpu_ez = gpu.read_ez(&ctx).expect("readback");
    let (rel, peak) = relative_difference(&cpu.ez, &gpu_ez);
    println!("peak |Ez| = {peak:.4}, largest GPU-CPU difference = {rel:.2e} (relative)");
    assert!(
        peak > 0.05,
        "the test scene should contain a real field, peak was {peak}"
    );
    assert!(
        rel < 1e-4,
        "GPU and CPU disagree: relative difference {rel:.3e}"
    );
}

#[test]
fn gpu_matches_cpu_on_every_builtin_scene() {
    let Some(ctx) = context() else { return };
    for (i, name) in SCENE_NAMES.iter().enumerate() {
        let scene = scene_by_index(i, 512, 512);
        let mut cpu = CpuSim::new(&scene);
        let mut gpu = GpuSim::new(&ctx, &scene);
        cpu.run(150);
        gpu.step(&ctx, 150);
        let (rel, peak) = relative_difference(&cpu.ez, &gpu.read_ez(&ctx).expect("readback"));
        println!("{name:<18} peak {peak:.4}  difference {rel:.2e}");
        assert!(peak > 0.01, "{name}: no field after 150 steps");
        assert!(rel < 1e-4, "{name}: GPU and CPU disagree ({rel:.3e})");
    }
}

#[test]
fn reset_clears_the_field_and_the_run_can_be_repeated_exactly() {
    let Some(ctx) = context() else { return };
    let scene = scene_by_index(3, 400, 400);
    let mut gpu = GpuSim::new(&ctx, &scene);
    gpu.step(&ctx, 120);
    let first = gpu.read_ez(&ctx).unwrap();
    gpu.reset(&ctx);
    assert!(
        gpu.read_ez(&ctx).unwrap().iter().all(|&v| v == 0.0),
        "reset must zero Ez"
    );
    assert_eq!(gpu.step, 0);
    gpu.step(&ctx, 120);
    assert_eq!(
        first,
        gpu.read_ez(&ctx).unwrap(),
        "same steps after a reset must give identical fields"
    );
}
