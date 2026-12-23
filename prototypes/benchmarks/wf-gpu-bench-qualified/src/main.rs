use bevy::{
    app::{AppExit, ScheduleRunnerPlugin},
    asset::{AssetPlugin, UnapprovedPathMode},
    camera::RenderTarget,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    gltf::GltfAssetLabel,
    prelude::*,
    render::{
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{Extent3d, PollType, TextureFormat, TextureUsages},
        renderer::{RenderAdapterInfo, RenderDevice},
        view::screenshot::{Screenshot, ScreenshotCaptured},
        RenderPlugin,
    },
    window::ExitCondition,
    winit::WinitPlugin,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
    process,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SceneKind {
    WildernessTerrace,
    DenseFactory100,
    DenseFactory500,
    DenseFactory1000,
}

impl SceneKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::WildernessTerrace => "wilderness_terrace",
            Self::DenseFactory100 => "dense_factory_100",
            Self::DenseFactory500 => "dense_factory_500",
            Self::DenseFactory1000 => "dense_factory_1000",
        }
    }

    fn machine_proxy_count(self) -> usize {
        match self {
            Self::WildernessTerrace => 0,
            Self::DenseFactory100 => 100,
            Self::DenseFactory500 => 500,
            Self::DenseFactory1000 => 1000,
        }
    }

    fn from_arg(s: &str) -> Result<Self, String> {
        match s {
            "wilderness_terrace" => Ok(Self::WildernessTerrace),
            "dense_factory_100" => Ok(Self::DenseFactory100),
            "dense_factory_500" => Ok(Self::DenseFactory500),
            "dense_factory_1000" => Ok(Self::DenseFactory1000),
            other => Err(format!("unknown_scene:{other}")),
        }
    }
}

#[derive(Resource)]
struct BenchConfig {
    assets_dir: PathBuf,
    scene: SceneKind,
    width: u32,
    height: u32,
    warmup_frames: u32,
    measure_frames: u32,
    smoke_software: bool,
    screenshot_path: Option<PathBuf>,
    out_json: Option<PathBuf>,
}

#[derive(Resource, Default)]
struct BenchState {
    frame_idx: u32,
    assets_loaded: bool,
    asset_wait_frames: u32,
    warmup_done: u32,
    last_frame_instant: Option<Instant>,
    frame_times_ms: Vec<f64>,
    screenshot_requested: bool,
    screenshot_done: bool,
    preflight_done: bool,
    screenshot_request_frame: u32,
    unique_colors: usize,
    adapter_name: String,
    device_type: String,
    backend: String,
    driver: String,
    driver_info: String,
    is_software: bool,
    adapter_checked: bool,
    smelter_scene: Handle<WorldAsset>,
    bay_scene: Handle<WorldAsset>,
    rig_scene: Handle<WorldAsset>,
    render_target_image: Handle<Image>,
}

#[derive(Serialize)]
struct SceneBenchOutput {
    schema_version: String,
    timing_method: String,
    synchronized_gpu_frames: bool,
    preflight_nonblank: bool,
    scene: String,
    resolution: String,
    width: u32,
    height: u32,
    os: String,
    arch: String,
    bevy_version: String,
    adapter_name: String,
    device_type: String,
    backend: String,
    driver: String,
    driver_info: String,
    renderer_class: String,
    hardware_gpu_verified: bool,
    smoke_software_flag: bool,
    instanced_machine_proxies: usize,
    real_glb_assets: Vec<String>,
    warmup_frames: u32,
    measured_frames: u32,
    frame_times_ms: Vec<f64>,
    p50_ms: f64,
    p95_ms: f64,
    p99_ms: f64,
    max_ms: f64,
    screenshot_saved: bool,
    unique_colors_sampled: usize,
    screenshot_sha256: Option<String>,
    status: String,
}

fn is_software_adapter(name: &str, device_type: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    device_type.eq_ignore_ascii_case("cpu")
        || lower.contains("llvmpipe")
        || lower.contains("lavapipe")
        || lower.contains("swiftshader")
        || lower.contains("microsoft basic render")
        || lower.contains("software")
}

fn qualifying_adapter(name: &str, device_type: &str) -> bool {
    !is_software_adapter(name, device_type)
        && device_type == "DiscreteGpu"
        && name.contains("GTX 1660 Ti")
}

#[cfg(test)]
mod qualification_tests {
    use super::*;
    #[test]
    fn rejects_software_unknown_and_other_hardware() {
        assert!(!qualifying_adapter("llvmpipe", "Cpu"));
        assert!(!qualifying_adapter("", ""));
        assert!(!qualifying_adapter("GTX 1660 Ti", "Cpu"));
        assert!(!qualifying_adapter("NVIDIA RTX 4090", "DiscreteGpu"));
        assert!(!qualifying_adapter("GTX 1660 Ti", "IntegratedGpu"));
        assert!(qualifying_adapter(
            "NVIDIA GeForce GTX 1660 Ti",
            "DiscreteGpu"
        ));
    }
}

fn percentile(samples: &mut [f64], pct: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = (((pct / 100.0) * samples.len() as f64).ceil() as usize)
        .saturating_sub(1)
        .min(samples.len() - 1);
    (samples[idx] * 1000.0).round() / 1000.0
}

fn inspect_glb(path: &Path) -> Result<usize, String> {
    let doc = gltf::Gltf::open(path).map_err(|e| format!("gltf_open_failed:{path:?}:{e}"))?;
    if doc.meshes().count() == 0 {
        return Err(format!("gltf_no_meshes:{path:?}"));
    }
    Ok(doc.nodes().count())
}

fn sha256_file_hex(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let digest = Sha256::digest(&bytes);
    Some(digest.iter().map(|b| format!("{:02x}", b)).collect())
}

fn setup_bench_scene(
    mut commands: Commands,
    cfg: Res<BenchConfig>,
    adapter_info: Option<Res<RenderAdapterInfo>>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<BenchState>,
) {
    if let Some(info) = adapter_info {
        record_adapter(&info, &cfg, &mut state);
    }

    for f in ["machine_smelter.glb", "modular_bay.glb", "worker_rig.glb"] {
        let p = cfg.assets_dir.join(f);
        if let Err(e) = inspect_glb(&p) {
            eprintln!("BENCH_GLB_VALIDATION_FAILED:{e}");
            process::exit(3);
        }
    }

    let size = Extent3d {
        width: cfg.width,
        height: cfg.height,
        depth_or_array_layers: 1,
    };
    let mut image =
        Image::new_target_texture(size.width, size.height, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image_handle = images.add(image);
    state.render_target_image = image_handle.clone();

    // Ground plane
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(120.0, 120.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.25, 0.21),
            perceptual_roughness: 0.92,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.21, 0.0),
    ));

    // Lighting
    commands.spawn((
        DirectionalLight {
            illuminance: 12000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(12.0, 22.0, 14.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.82, 0.86, 0.92),
        brightness: 450.0,
        ..default()
    });

    // Real M1 exported GLB assets
    let bay_h = asset_server.load(GltfAssetLabel::Scene(0).from_asset("modular_bay.glb"));
    let smelter_h = asset_server.load(GltfAssetLabel::Scene(0).from_asset("machine_smelter.glb"));
    let rig_h = asset_server.load(GltfAssetLabel::Scene(0).from_asset("worker_rig.glb"));
    state.bay_scene = bay_h.clone();
    state.smelter_scene = smelter_h.clone();
    state.rig_scene = rig_h.clone();

    commands.spawn((WorldAssetRoot(bay_h), Transform::from_xyz(0.0, 0.0, 0.0)));
    commands.spawn((
        WorldAssetRoot(smelter_h),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    commands.spawn((WorldAssetRoot(rig_h), Transform::from_xyz(-2.1, 0.0, 0.5)));

    // Shared mesh/material industrial machine proxy grid for dense_factory_{100,500,1000}
    let proxy_count = cfg.scene.machine_proxy_count();
    if proxy_count > 0 {
        let machine_mesh = meshes.add(Cuboid::new(1.6, 2.2, 1.6));
        let belt_mesh = meshes.add(Cuboid::new(2.0, 0.25, 0.8));
        let mat_a = materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.34, 0.21),
            metallic: 0.45,
            perceptual_roughness: 0.55,
            ..default()
        });
        let mat_b = materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.34, 0.40),
            metallic: 0.70,
            perceptual_roughness: 0.40,
            ..default()
        });
        let cols = (proxy_count as f32).sqrt().ceil() as usize;
        for i in 0..proxy_count {
            let col = i % cols;
            let row = i / cols;
            let x = (col as f32 - cols as f32 * 0.5) * 3.0;
            let z = -6.0 - (row as f32) * 3.0;
            commands.spawn((
                Mesh3d(machine_mesh.clone()),
                MeshMaterial3d(if i % 2 == 0 {
                    mat_a.clone()
                } else {
                    mat_b.clone()
                }),
                Transform::from_xyz(x, 0.9, z),
            ));
            if i % 2 == 0 {
                commands.spawn((
                    Mesh3d(belt_mesh.clone()),
                    MeshMaterial3d(mat_b.clone()),
                    Transform::from_xyz(x + 1.5, 0.15, z),
                ));
            }
        }
    }

    let cam_pos = match cfg.scene {
        SceneKind::WildernessTerrace => Vec3::new(3.8, 2.8, 5.2),
        SceneKind::DenseFactory100 => Vec3::new(14.0, 11.0, 10.0),
        SceneKind::DenseFactory500 => Vec3::new(24.0, 18.0, 14.0),
        SceneKind::DenseFactory1000 => Vec3::new(34.0, 26.0, 18.0),
    };
    let look_at = match cfg.scene {
        SceneKind::WildernessTerrace => Vec3::new(-0.2, 0.8, 0.0),
        _ => Vec3::new(0.0, 1.0, -18.0),
    };

    commands.spawn((
        Camera3d::default(),
        RenderTarget::from(image_handle),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        Transform::from_xyz(cam_pos.x, cam_pos.y, cam_pos.z).looking_at(look_at, Vec3::Y),
    ));
}

fn record_adapter(info: &RenderAdapterInfo, cfg: &BenchConfig, state: &mut BenchState) {
    if state.adapter_checked {
        return;
    }
    state.adapter_checked = true;
    state.adapter_name = info.name.clone();
    state.device_type = format!("{:?}", info.device_type);
    state.backend = format!("{:?}", info.backend);
    state.driver = info.driver.clone();
    state.driver_info = info.driver_info.clone();
    state.is_software = is_software_adapter(&state.adapter_name, &state.device_type);

    if !cfg.smoke_software && (!qualifying_adapter(&state.adapter_name, &state.device_type)) {
        eprintln!(
            "PA03_UNQUALIFIED_ADAPTER_REJECTED:adapter={}:device_type={}:backend={}",
            state.adapter_name, state.device_type, state.backend
        );
        process::exit(4);
    }
}

fn hide_collision_volumes(mut q: Query<(&Name, &mut Visibility)>) {
    for (name, mut vis) in &mut q {
        let s = name.as_str();
        if s.starts_with("COL_") || s.starts_with("LOD1_") {
            *vis = Visibility::Hidden;
        }
    }
}

fn emit_output_and_exit(
    cfg: &BenchConfig,
    state: &BenchState,
    screenshot_saved: bool,
    exit: &mut MessageWriter<AppExit>,
) {
    let mut s = state.frame_times_ms.clone();
    let p50 = percentile(&mut s, 50.0);
    let p95 = percentile(&mut s, 95.0);
    let p99 = percentile(&mut s, 99.0);
    let max_ms = (s.last().copied().unwrap_or(0.0) * 1000.0).round() / 1000.0;
    let renderer_class = if state.is_software {
        "vm_software_rasterizer".to_string()
    } else {
        "hardware_discrete_or_integrated_gpu".to_string()
    };
    if !state.adapter_checked
        || !state.assets_loaded
        || !state.preflight_done
        || !screenshot_saved
        || state.frame_times_ms.len() != cfg.measure_frames as usize
    {
        eprintln!("PA03_INCOMPLETE_MEASUREMENT");
        process::exit(7);
    }
    let hardware_gpu_verified =
        !cfg.smoke_software && qualifying_adapter(&state.adapter_name, &state.device_type);
    let shot_sha = if screenshot_saved {
        cfg.screenshot_path.as_deref().and_then(sha256_file_hex)
    } else {
        None
    };

    let out = SceneBenchOutput {
        schema_version: "1.1".into(),
        timing_method: "serial_frame_wall_clock_with_gpu_queue_completion".into(),
        synchronized_gpu_frames: true,
        preflight_nonblank: state.preflight_done,
        scene: cfg.scene.as_str().into(),
        resolution: format!("{}x{}", cfg.width, cfg.height),
        width: cfg.width,
        height: cfg.height,
        os: env::consts::OS.into(),
        arch: env::consts::ARCH.into(),
        bevy_version: "0.20.1".into(),
        adapter_name: state.adapter_name.clone(),
        device_type: state.device_type.clone(),
        backend: state.backend.clone(),
        driver: state.driver.clone(),
        driver_info: state.driver_info.clone(),
        renderer_class,
        hardware_gpu_verified,
        smoke_software_flag: cfg.smoke_software,
        instanced_machine_proxies: cfg.scene.machine_proxy_count(),
        real_glb_assets: vec![
            "machine_smelter.glb".into(),
            "modular_bay.glb".into(),
            "worker_rig.glb".into(),
        ],
        warmup_frames: cfg.warmup_frames,
        measured_frames: state.frame_times_ms.len() as u32,
        frame_times_ms: state.frame_times_ms.clone(),
        p50_ms: p50,
        p95_ms: p95,
        p99_ms: p99,
        max_ms,
        screenshot_saved,
        unique_colors_sampled: state.unique_colors,
        screenshot_sha256: shot_sha,
        status: "ok".into(),
    };

    let json = serde_json::to_string_pretty(&out).expect("serialize gpu bench output");
    if let Some(ref out_path) = cfg.out_json {
        if let Some(parent) = out_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(out_path, format!("{json}\n")).expect("write gpu bench json");
    }
    println!("{}", serde_json::to_string(&out).expect("compact json"));
    exit.write(AppExit::Success);
}

fn on_screenshot_captured(
    captured: On<ScreenshotCaptured>,
    cfg: Res<BenchConfig>,
    mut state: ResMut<BenchState>,
    mut exit: MessageWriter<AppExit>,
) {
    let mut colors: HashSet<[u8; 3]> = HashSet::new();
    if let Some(ref data) = captured.image.data {
        for px in data.chunks_exact(4).step_by(17) {
            colors.insert([px[0], px[1], px[2]]);
            if colors.len() > 128 {
                break;
            }
        }
    }
    state.unique_colors = colors.len();

    if state.unique_colors <= 15 {
        eprintln!("GPU_BENCH_BLANK:unique_colors={}", state.unique_colors);
        process::exit(6);
    }

    if !state.preflight_done {
        state.preflight_done = true;
        state.screenshot_requested = false;
        state.last_frame_instant = None;
        return;
    }
    if let Some(ref shot) = cfg.screenshot_path {
        if let Some(parent) = shot.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let dyn_img = captured
            .image
            .clone()
            .try_into_dynamic()
            .expect("convert screenshot to dynamic image");
        dyn_img
            .to_rgb8()
            .save(shot)
            .expect("save gpu bench screenshot png");
    }
    state.screenshot_done = true;
    emit_output_and_exit(&cfg, &state, cfg.screenshot_path.is_some(), &mut exit);
}

fn drive_bench(
    mut commands: Commands,
    cfg: Res<BenchConfig>,
    adapter_info: Option<Res<RenderAdapterInfo>>,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    mut state: ResMut<BenchState>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(info) = adapter_info {
        record_adapter(&info, &cfg, &mut state);
    }
    state.frame_idx += 1;

    if !state.assets_loaded {
        state.asset_wait_frames += 1;
        let loaded = asset_server.is_loaded_with_dependencies(&state.smelter_scene)
            && asset_server.is_loaded_with_dependencies(&state.bay_scene)
            && asset_server.is_loaded_with_dependencies(&state.rig_scene);
        if loaded && state.adapter_checked {
            state.assets_loaded = true;
            state.last_frame_instant = None;
        } else if state.asset_wait_frames >= 10000 {
            eprintln!("PA03_ASSET_OR_ADAPTER_NOT_READY");
            process::exit(5);
        }
        return;
    }

    // Pipelining is disabled. The preceding iteration's render submission has
    // occurred before this update. Include GPU completion, not only CPU enqueue.
    if let Err(e) = render_device.poll(PollType::Wait {
        submission_index: None,
        timeout: Some(Duration::from_secs(30)),
    }) {
        eprintln!("PA03_GPU_QUEUE_WAIT_FAILED:{e:?}");
        process::exit(7);
    }
    let now = Instant::now();
    if state.warmup_done >= cfg.warmup_frames && !state.preflight_done {
        if !state.screenshot_requested {
            state.screenshot_requested = true;
            state.screenshot_request_frame = state.frame_idx;
            commands
                .spawn(Screenshot::image(state.render_target_image.clone()))
                .observe(on_screenshot_captured);
        } else if state
            .frame_idx
            .saturating_sub(state.screenshot_request_frame)
            >= 3000
        {
            eprintln!("PA03_PREFLIGHT_SCREENSHOT_TIMEOUT");
            process::exit(6);
        }
        return;
    }
    if let Some(prev) = state.last_frame_instant {
        let dt_ms = now.duration_since(prev).as_secs_f64() * 1000.0;
        if state.warmup_done < cfg.warmup_frames {
            state.warmup_done += 1;
        } else if (state.frame_times_ms.len() as u32) < cfg.measure_frames {
            state.frame_times_ms.push(dt_ms);
        }
    }
    state.last_frame_instant = Some(now);

    if (state.frame_times_ms.len() as u32) >= cfg.measure_frames {
        if cfg.screenshot_path.is_some() {
            if !state.screenshot_requested {
                state.screenshot_requested = true;
                state.screenshot_request_frame = state.frame_idx;
                commands
                    .spawn(Screenshot::image(state.render_target_image.clone()))
                    .observe(on_screenshot_captured);
            } else if state
                .frame_idx
                .saturating_sub(state.screenshot_request_frame)
                >= 3000
            {
                eprintln!("GPU_BENCH_SCREENSHOT_TIMEOUT");
                process::exit(6);
            }
        } else {
            emit_output_and_exit(&cfg, &state, false, &mut exit);
        }
    }
}

fn main() {
    let mut assets_dir = PathBuf::from("prototypes/assets/exports");
    let mut scene = SceneKind::WildernessTerrace;
    let mut width: u32 = 1920;
    let mut height: u32 = 1080;
    let mut warmup_frames: u32 = 15;
    let mut measure_frames: u32 = 60;
    let mut smoke_software = false;
    let mut screenshot_path: Option<PathBuf> = None;
    let mut out_json: Option<PathBuf> = None;

    for arg in env::args().skip(1) {
        if let Some(v) = arg.strip_prefix("--assets-dir=") {
            assets_dir = PathBuf::from(v);
        } else if let Some(v) = arg.strip_prefix("--scene=") {
            scene = SceneKind::from_arg(v).unwrap_or_else(|e| {
                eprintln!("{e}");
                process::exit(2);
            });
        } else if let Some(v) = arg.strip_prefix("--width=") {
            width = v.parse().unwrap_or(1920);
        } else if let Some(v) = arg.strip_prefix("--height=") {
            height = v.parse().unwrap_or(1080);
        } else if let Some(v) = arg.strip_prefix("--warmup=") {
            warmup_frames = v.parse().unwrap_or(15);
        } else if let Some(v) = arg.strip_prefix("--frames=") {
            measure_frames = v.parse().unwrap_or(60);
        } else if let Some(v) = arg.strip_prefix("--screenshot=") {
            screenshot_path = Some(PathBuf::from(v));
        } else if let Some(v) = arg.strip_prefix("--out=") {
            out_json = Some(PathBuf::from(v));
        } else if arg == "--smoke-software" {
            smoke_software = true;
        }
    }

    if width == 0
        || height == 0
        || warmup_frames == 0
        || measure_frames == 0
        || screenshot_path.is_none()
    {
        eprintln!("PA03_INVALID_BENCHMARK_PARAMETERS");
        process::exit(2);
    }
    let abs_assets = fs::canonicalize(&assets_dir).unwrap_or(assets_dir);

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.11, 0.15, 0.21)))
        .insert_resource(BenchConfig {
            assets_dir: abs_assets.clone(),
            scene,
            width,
            height,
            warmup_frames,
            measure_frames,
            smoke_software,
            screenshot_path,
            out_json,
        })
        .init_resource::<BenchState>()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: abs_assets.to_string_lossy().to_string(),
                    unapproved_path_mode: UnapprovedPathMode::Allow,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .disable::<PipelinedRenderingPlugin>()
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
        .add_systems(Startup, setup_bench_scene)
        .add_systems(Update, (hide_collision_volumes, drive_bench))
        .run();
}
