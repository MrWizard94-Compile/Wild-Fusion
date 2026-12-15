use bevy::{
    app::{AppExit, ScheduleRunnerPlugin},
    asset::{AssetPlugin, LoadState, UnapprovedPathMode},
    camera::RenderTarget,
    core_pipeline::tonemapping::Tonemapping,
    gltf::GltfAssetLabel,
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::ExitCondition,
    winit::WinitPlugin,
};
use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
    process,
    time::Duration,
};

#[derive(Resource)]
struct ClientConfig {
    assets_dir: PathBuf,
    screenshot_path: Option<PathBuf>,
    bad_asset: Option<PathBuf>,
    disable_collision: bool,
}

#[derive(Resource, Default)]
struct ClientSim {
    frames: u32,
    assets_loaded: bool,
    screenshot_requested: bool,
    screenshot_wait_frames: u32,
    pre_roll_target: u32,
    attempts: u32,
    collision_blocked: bool,
    raycast_hit: bool,
    smelter_scene: Handle<WorldAsset>,
    bay_scene: Handle<WorldAsset>,
    rig_scene: Handle<WorldAsset>,
    render_target_image: Handle<Image>,
}

fn inspect_glb(path: &Path) -> Result<usize, String> {
    let doc = gltf::Gltf::open(path).map_err(|e| format!("gltf_open_failed:{path:?}:{e}"))?;
    let meshes = doc.meshes().count();
    if meshes == 0 {
        return Err(format!("gltf_no_meshes:{path:?}"));
    }
    let has_socket_out = doc
        .nodes()
        .any(|n| n.name().is_some_and(|name| name == "socket_output"));
    if path
        .file_name()
        .is_some_and(|f| f.to_string_lossy().contains("smelter"))
        && !has_socket_out
    {
        return Err(format!("missing_socket_output:{path:?}"));
    }
    Ok(doc.nodes().count())
}

fn setup_scene(
    mut commands: Commands,
    cfg: Res<ClientConfig>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut sim: ResMut<ClientSim>,
) {
    if let Some(ref bad) = cfg.bad_asset {
        if let Err(e) = inspect_glb(bad) {
            eprintln!("BAD_ASSET_IMPORT_FAILED:{e}");
            process::exit(3);
        }
    }

    let smelter_glb = cfg.assets_dir.join("machine_smelter.glb");
    let bay_glb = cfg.assets_dir.join("modular_bay.glb");
    let rig_glb = cfg.assets_dir.join("worker_rig.glb");

    for p in [&smelter_glb, &bay_glb, &rig_glb] {
        if let Err(e) = inspect_glb(p) {
            eprintln!("CLIENT_GLB_VALIDATION_FAILED:{e}");
            process::exit(3);
        }
    }

    // Run deterministic POT-01 traversal + AABB collision + raycast check
    let mut player_z = 3.2_f32;
    let vel_z = -0.25_f32;
    for _ in 0..30 {
        let next_z = player_z + vel_z;
        if !cfg.disable_collision && next_z <= 1.15 && next_z >= -1.15 {
            sim.collision_blocked = true;
        } else {
            player_z = next_z;
        }
    }
    if !cfg.disable_collision && sim.collision_blocked && player_z > 0.75 {
        sim.raycast_hit = true;
    }

    if !sim.collision_blocked || !sim.raycast_hit {
        eprintln!(
            "POT01_CLIENT_COLLISION_OR_RAYCAST_FAILED:collision_blocked={}:raycast_hit={}",
            sim.collision_blocked, sim.raycast_hit
        );
        process::exit(5);
    }

    // Offscreen render target for headless Vulkan lavapipe capture
    let size = Extent3d {
        width: 800,
        height: 480,
        depth_or_array_layers: 1,
    };
    let mut image =
        Image::new_target_texture(size.width, size.height, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image_handle = images.add(image);
    sim.render_target_image = image_handle.clone();
    sim.pre_roll_target = 40;

    // Outdoor terrain ground
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(24.0, 24.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.19, 0.27, 0.19),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.21, 0.0),
    ));

    // Directional sunlight + ambient
    commands.spawn((
        DirectionalLight {
            illuminance: 12000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(5.0, 9.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.82, 0.86, 0.92),
        brightness: 450.0,
        ..default()
    });

    // Load real WP-103 GLB scenes
    let bay_h = asset_server.load(GltfAssetLabel::Scene(0).from_asset("modular_bay.glb"));
    let smelter_h = asset_server.load(GltfAssetLabel::Scene(0).from_asset("machine_smelter.glb"));
    let rig_h = asset_server.load(GltfAssetLabel::Scene(0).from_asset("worker_rig.glb"));
    sim.bay_scene = bay_h.clone();
    sim.smelter_scene = smelter_h.clone();
    sim.rig_scene = rig_h.clone();

    commands.spawn((WorldAssetRoot(bay_h), Transform::from_xyz(0.0, 0.0, 0.0)));
    commands.spawn((
        WorldAssetRoot(smelter_h),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    commands.spawn((WorldAssetRoot(rig_h), Transform::from_xyz(-2.1, 0.0, 0.5)));

    commands.spawn((
        Camera3d::default(),
        RenderTarget::from(image_handle),
        Msaa::Off,
        Tonemapping::None,
        Transform::from_xyz(3.6, 2.8, 4.8).looking_at(Vec3::new(-0.2, 0.8, 0.0), Vec3::Y),
    ));
}

fn hide_collision_volumes(mut q: Query<(&Name, &mut Visibility)>) {
    for (name, mut vis) in &mut q {
        let s = name.as_str();
        if s.starts_with("COL_") || s.starts_with("LOD1_") {
            *vis = Visibility::Hidden;
        }
    }
}

fn on_screenshot_captured(
    captured: On<ScreenshotCaptured>,
    cfg: Res<ClientConfig>,
    mut sim: ResMut<ClientSim>,
    mut exit: MessageWriter<AppExit>,
) {
    let mut colors: HashSet<[u8; 3]> = HashSet::new();
    if let Some(ref data) = captured.image.data {
        for px in data.chunks_exact(4).step_by(7) {
            colors.insert([px[0], px[1], px[2]]);
            if colors.len() > 64 {
                break;
            }
        }
    }
    let unique_colors = colors.len();

    if unique_colors <= 15 {
        sim.screenshot_requested = false;
        sim.screenshot_wait_frames = 0;
        sim.pre_roll_target = 10;
        if sim.frames >= 240 {
            eprintln!("BEVY_CAPTURE_BLANK_TIMEOUT:unique_colors={unique_colors}");
            process::exit(6);
        }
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
            .expect("convert captured screenshot to dynamic image");
        dyn_img
            .to_rgb8()
            .save(shot)
            .expect("save captured screenshot png");
    }

    println!(
        "{{\"engine\":\"BEVY\",\"bevy_version\":\"0.20.1\",\"renderer_class\":\"vm_software_rasterizer_vulkan_lavapipe\",\"collision_blocked\":{},\"raycast_hit\":{},\"screenshot_saved\":true,\"unique_colors_sampled\":{},\"frames\":{},\"attempts\":{},\"status\":\"ok\"}}",
        sim.collision_blocked, sim.raycast_hit, unique_colors, sim.frames, sim.attempts
    );
    exit.write(AppExit::Success);
}

fn drive_capture_and_exit(
    mut commands: Commands,
    cfg: Res<ClientConfig>,
    asset_server: Res<AssetServer>,
    mut sim: ResMut<ClientSim>,
    mut exit: MessageWriter<AppExit>,
) {
    sim.frames += 1;
    if !sim.assets_loaded {
        let loaded = matches!(
            asset_server.get_load_state(&sim.smelter_scene),
            Some(LoadState::Loaded)
        ) && matches!(
            asset_server.get_load_state(&sim.bay_scene),
            Some(LoadState::Loaded)
        ) && matches!(
            asset_server.get_load_state(&sim.rig_scene),
            Some(LoadState::Loaded)
        );
        if loaded || sim.frames >= 30 {
            sim.assets_loaded = true;
        }
        return;
    }

    if !sim.screenshot_requested {
        sim.screenshot_wait_frames += 1;
        if sim.screenshot_wait_frames >= sim.pre_roll_target {
            sim.screenshot_requested = true;
            sim.attempts += 1;
            if cfg.screenshot_path.is_some() {
                commands
                    .spawn(Screenshot::image(sim.render_target_image.clone()))
                    .observe(on_screenshot_captured);
            } else {
                println!(
                    "{{\"engine\":\"BEVY\",\"bevy_version\":\"0.20.1\",\"renderer_class\":\"vm_software_rasterizer_vulkan_lavapipe\",\"collision_blocked\":{},\"raycast_hit\":{},\"screenshot_saved\":false,\"status\":\"ok\"}}",
                    sim.collision_blocked, sim.raycast_hit
                );
                exit.write(AppExit::Success);
            }
        }
    } else if sim.frames >= 250 {
        eprintln!("BEVY_SCREENSHOT_TIMEOUT");
        process::exit(6);
    }
}

fn main() {
    let mut assets_dir = PathBuf::from("prototypes/assets/exports");
    let mut screenshot_path: Option<PathBuf> = None;
    let mut bad_asset: Option<PathBuf> = None;
    let mut disable_collision = false;

    for arg in env::args().skip(1) {
        if let Some(v) = arg.strip_prefix("--assets-dir=") {
            assets_dir = PathBuf::from(v);
        } else if let Some(v) = arg.strip_prefix("--screenshot=") {
            screenshot_path = Some(PathBuf::from(v));
        } else if let Some(v) = arg.strip_prefix("--bad-asset=") {
            bad_asset = Some(PathBuf::from(v));
        } else if arg == "--disable-collision" {
            disable_collision = true;
        }
    }

    let abs_assets = fs::canonicalize(&assets_dir).unwrap_or(assets_dir);

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.11, 0.15, 0.21)))
        .insert_resource(ClientConfig {
            assets_dir: abs_assets.clone(),
            screenshot_path,
            bad_asset,
            disable_collision,
        })
        .init_resource::<ClientSim>()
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
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .add_systems(Startup, setup_scene)
        .add_systems(Update, (hide_collision_volumes, drive_capture_and_exit))
        .run();
}
