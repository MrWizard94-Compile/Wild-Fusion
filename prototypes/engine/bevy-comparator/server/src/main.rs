use bevy_app::{App, AppExit, Startup, Update};
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_transform::components::Transform;
use std::{env, path::Path, process};

#[derive(Resource)]
struct SimConfig {
    assets_dir: String,
    bad_asset: Option<String>,
    disable_collision: bool,
    ticks_target: u32,
}

#[derive(Component)]
struct Player {
    pos: Vec3,
    velocity: Vec3,
}

#[derive(Component)]
struct MachineCollider {
    name: String,
    min: Vec3,
    max: Vec3,
}

#[derive(Resource, Default)]
struct SimState {
    ticks: u32,
    collision_blocked: bool,
    raycast_hit: Option<String>,
    smelter_sockets: Vec<String>,
    bay_nodes: usize,
}

fn inspect_glb(path: &Path) -> Result<(Vec<String>, usize), String> {
    let doc = gltf::Gltf::open(path).map_err(|e| format!("gltf_open_failed:{path:?}:{e}"))?;
    let nodes: Vec<String> = doc
        .nodes()
        .filter_map(|n| n.name().map(str::to_string))
        .collect();
    let mesh_count = doc.meshes().count();
    if mesh_count == 0 {
        return Err(format!("gltf_no_meshes:{path:?}"));
    }
    Ok((nodes, doc.nodes().count()))
}

fn aabb_contains_or_intersects(p: Vec3, radius: f32, min: Vec3, max: Vec3) -> bool {
    let clamped = Vec3::new(
        p.x.clamp(min.x, max.x),
        p.y.clamp(min.y, max.y),
        p.z.clamp(min.z, max.z),
    );
    (p - clamped).length_squared() <= radius * radius
}

fn ray_intersects_aabb(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut tmin = 0.0_f32;
    let mut tmax = 100.0_f32;
    for axis in 0..3 {
        let (o, d, bmin, bmax) = match axis {
            0 => (origin.x, dir.x, min.x, max.x),
            1 => (origin.y, dir.y, min.y, max.y),
            _ => (origin.z, dir.z, min.z, max.z),
        };
        if d.abs() < 1e-6 {
            if o < bmin || o > bmax {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (bmin - o) * inv;
            let mut t2 = (bmax - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    Some(tmin)
}

fn setup_world(mut commands: Commands, cfg: Res<SimConfig>, mut state: ResMut<SimState>) {
    if let Some(ref bad_path) = cfg.bad_asset {
        if let Err(e) = inspect_glb(Path::new(bad_path)) {
            eprintln!("BAD_ASSET_IMPORT_FAILED:{e}");
            process::exit(3);
        }
    }

    let smelter_path = Path::new(&cfg.assets_dir).join("machine_smelter.glb");
    let bay_path = Path::new(&cfg.assets_dir).join("modular_bay.glb");
    let (smelter_nodes, _) = inspect_glb(&smelter_path).unwrap_or_else(|e| {
        eprintln!("SMELTER_IMPORT_FAILED:{e}");
        process::exit(3);
    });
    let (_, bay_count) = inspect_glb(&bay_path).unwrap_or_else(|e| {
        eprintln!("BAY_IMPORT_FAILED:{e}");
        process::exit(3);
    });

    for req_socket in ["socket_input", "socket_output", "socket_power"] {
        if !smelter_nodes.iter().any(|n| n == req_socket) {
            eprintln!("SMELTER_MISSING_SOCKET:{req_socket}");
            process::exit(4);
        }
        state.smelter_sockets.push(req_socket.to_string());
    }
    state.bay_nodes = bay_count;

    commands.spawn((
        Player {
            pos: Vec3::new(0.0, 0.9, 3.2),
            velocity: Vec3::new(0.0, 0.0, -0.25),
        },
        Transform::from_xyz(0.0, 0.9, 3.2),
    ));

    if !cfg.disable_collision {
        commands.spawn(MachineCollider {
            name: "LOD0_smelter".to_string(),
            min: Vec3::new(-0.95, 0.0, -0.75),
            max: Vec3::new(0.95, 1.7, 0.75),
        });
    }
}

fn step_sim(
    cfg: Res<SimConfig>,
    mut state: ResMut<SimState>,
    mut players: Query<(&mut Player, &mut Transform)>,
    colliders: Query<&MachineCollider>,
    mut exit: MessageWriter<AppExit>,
) {
    state.ticks += 1;
    let dt = 1.0_f32;
    let player_radius = 0.35_f32;

    for (mut p, mut tf) in &mut players {
        let candidate = p.pos + p.velocity * dt;
        let mut hit_collider = false;
        for col in &colliders {
            if aabb_contains_or_intersects(candidate, player_radius, col.min, col.max) {
                hit_collider = true;
                state.collision_blocked = true;
            }
            if ray_intersects_aabb(p.pos, Vec3::new(0.0, 0.0, -1.0), col.min, col.max).is_some() {
                state.raycast_hit = Some(col.name.clone());
            }
        }
        if !hit_collider {
            p.pos = candidate;
            tf.translation = candidate;
        }
    }

    if state.ticks >= cfg.ticks_target {
        if !state.collision_blocked || state.raycast_hit.is_none() {
            eprintln!(
                "POT01_SERVER_VALIDATION_FAILED:collision_blocked={}:raycast={:?}",
                state.collision_blocked, state.raycast_hit
            );
            process::exit(5);
        }
        println!(
            "{{\"engine\":\"BEVY\",\"bevy_version\":\"0.20.1\",\"renderer_initialized\":false,\"gpu_initialized\":false,\"ticks\":{},\"bay_nodes\":{},\"smelter_sockets\":{},\"collision_blocked\":{},\"raycast_hit\":\"{}\",\"status\":\"ok\"}}",
            state.ticks,
            state.bay_nodes,
            state.smelter_sockets.len(),
            state.collision_blocked,
            state.raycast_hit.as_deref().unwrap_or("")
        );
        exit.write(AppExit::Success);
    }
}

fn main() {
    let mut assets_dir = String::from("prototypes/assets/exports");
    let mut bad_asset = None;
    let mut disable_collision = false;
    let mut ticks_target = 30_u32;

    for arg in env::args().skip(1) {
        if let Some(v) = arg.strip_prefix("--assets-dir=") {
            assets_dir = v.to_string();
        } else if let Some(v) = arg.strip_prefix("--bad-asset=") {
            bad_asset = Some(v.to_string());
        } else if arg == "--disable-collision" {
            disable_collision = true;
        } else if let Some(v) = arg.strip_prefix("--ticks=") {
            ticks_target = v.parse().unwrap_or(30);
        }
    }

    App::new()
        .add_plugins(bevy_app::ScheduleRunnerPlugin::run_loop(
            std::time::Duration::ZERO,
        ))
        .insert_resource(SimConfig {
            assets_dir,
            bad_asset,
            disable_collision,
            ticks_target,
        })
        .init_resource::<SimState>()
        .add_systems(Startup, setup_world)
        .add_systems(Update, step_sim)
        .run();
}
