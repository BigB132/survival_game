use bevy::{asset::AssetMetaCheck, input::mouse::MouseMotion, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use avian3d::prelude::*;

mod scene;
use scene::ScenePlugin;

mod ui;
use ui::UIPlugin;

mod inventory;
use inventory::InventoryPlugin;

mod build;
use build::BuildPlugin;

use crate::{inventory::Inventory, scene::{Campfire, StandingTorch}, ui::UpgradeMenuState};

#[derive(Component)]
struct Player {
    yaw: f32,
    pitch: f32,
    speed: f32,
}

#[derive(Component)]
struct Axe {
    swing_timer: Timer,
    swinging: bool,
    base_rotation: Quat,
}

#[derive(Component)]
struct  Torch {
    burn_time: f32,    
    max_burn_time: f32,
    is_lit: bool,
    base_intensity: f32,
}

#[derive(Resource)]
struct PlayerWarmth {
    current: f32,
    max: f32,
}

impl Default for PlayerWarmth {
    fn default() -> Self {
        Self {
            current: 100.0,
            max: 100.0,
        }
    }
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                }),
            PhysicsPlugins::default(),
        ))
        .add_plugins((
            ScenePlugin,
            UIPlugin,
            InventoryPlugin,
            BuildPlugin,
        ))
        .add_systems(Startup, (setup_scene, grab_cursor))
        .add_systems(Update, (
            player_look,
            player_move,
            toggle_cursor,
            animate_axe,
            update_torch,
            relight_torch_at_campfire,
            update_warmth,
        ))
        .init_resource::<Inventory>()
        .init_resource::<PlayerWarmth>()
        .insert_resource(ClearColor(Color::srgb(0.01, 0.015, 0.03)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.2, 0.25, 0.4),
            brightness: 15.0,
            ..default()
        })
        .run();
        
}

fn setup_scene (
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {

    // Light
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.55, 0.65, 0.9),
            shadow_maps_enabled: true,
            illuminance: 150.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0))
    ));

    // Player/Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 1.7, 5.0),
        Player {
            yaw: 0.0,
            pitch: 0.0,
            speed: 6.0,
        },
        RigidBody::Dynamic,
        Collider::capsule(0.4, 1.0),
        LockedAxes::ROTATION_LOCKED,
    ))
    .with_children(|parent| {
        let base_rot = Quat::from_euler(
            EulerRot::XYZ,
            180.0_f32.to_radians(),
            0.0_f32.to_radians(),
            90.0_f32.to_radians()
        );

        parent.spawn((
            WorldAssetRoot(asset_server.load("models/axe.glb#Scene0")),
            Transform::from_xyz(0.45, -0.35, -0.7)
                .with_rotation(base_rot)
                .with_scale(Vec3::splat(0.5)),
            Axe {
                swing_timer: Timer::from_seconds(0.25, TimerMode::Once),
                swinging: false,
                base_rotation: base_rot,
            }
        ));

        parent.spawn((
            WorldAssetRoot(asset_server.load("models/torch.glb#Scene0")),
            Transform::from_xyz(-0.45, -0.35, -0.7)
                .with_scale(Vec3::splat(0.35)),
        ))
        .with_children(|torch| {
            torch.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.78, 0.45),
                    intensity: 15_000.0,
                    range: 18.0,
                    shadow_maps_enabled: true,
                    ..default()
                },
                Transform::from_xyz(0.0, 2.0, -0.0),
                Torch {
                    burn_time: 25.0,
                    max_burn_time: 25.0,
                    is_lit: true,
                    base_intensity: 15_000.0,
                }
            ));
        });


        parent.spawn(
            DistanceFog {
                color: Color::srgb(0.01, 0.015, 0.03),
                falloff: FogFalloff::Exponential { density: 0.06 },
                ..default()
            }
        );

    });

}

fn grab_cursor(
    #[cfg_attr(target_arch = "wasm32", allow(unused_mut, unused_variables))]
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    // Browsers block pointer lock outside a user gesture; toggle_cursor locks on first click.
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(mut cursor) = cursor_query.single_mut() {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}

fn toggle_cursor(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu_state: Res<UpgradeMenuState>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if menu_state.open { return; }
    let Ok(mut cursor) = cursor_query.single_mut() else {
        return;
    };
    if keys.just_pressed(KeyCode::Escape) {
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;    
    }
    if mouse.just_pressed(MouseButton::Left) && cursor.grab_mode == CursorGrabMode::None {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked
    }
}

fn player_look(
    mut motion_events: MessageReader<MouseMotion>,
    mut player_query: Query<(&mut Transform, &mut Player)>,
    cursor_query: Query<&CursorOptions, With<PrimaryWindow>>,
) {
    let Ok(cursor) = cursor_query.single() else {
        return;
    };
    if cursor.grab_mode != CursorGrabMode::Locked {
        motion_events.clear();
        return;
    }

    let sensitivity = 0.002;
    for (mut transform, mut player) in &mut player_query {
        for event in motion_events.read() {
            player.yaw -= event.delta.x * sensitivity;
            player.pitch = (player.pitch - event.delta.y * sensitivity).clamp(-1.5, 1.5);
        }
        transform.rotation = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);
    }
}


fn player_move(
    keys: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&mut Transform, &Player, &mut LinearVelocity)>,
) {
    for (transform, player, mut velocity) in &mut player_query {
        let mut direction = Vec3::ZERO;

        let forward = transform.forward();
        let forward_flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        let right = transform.right();
        let right_flat = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

        if keys.pressed(KeyCode::KeyW) {
            direction += forward_flat;
        }
        if keys.pressed(KeyCode::KeyS) {
            direction -= forward_flat;
        }
        if keys.pressed(KeyCode::KeyD) {
            direction += right_flat;
        }
        if keys.pressed(KeyCode::KeyA) {
            direction -= right_flat;
        }

        let target = direction.normalize_or_zero() * player.speed;
        velocity.x = target.x;
        velocity.z = target.z;
    }
}

fn animate_axe (
    time: Res<Time>,
    mut axe_query: Query<(&mut Transform, &mut Axe)>
) {
    for (mut transform, mut axe) in &mut axe_query {
        if !axe.swinging { continue; }

        axe.swing_timer.tick(time.delta());
        let progress = axe.swing_timer.fraction();

        let swing_angle = (progress * std::f32::consts::PI).sin() * 1.1;
        transform.rotation = axe.base_rotation * Quat::from_rotation_z(-swing_angle);

        if axe.swing_timer.just_finished() {
            axe.swinging = false;
            transform.rotation = axe.base_rotation;
        }
    }
}

fn update_torch(
    time: Res<Time>,
    mut torch_query: Query<(&mut Torch, &mut PointLight)>
) {
    let elapsed = time.elapsed_secs();

    for (mut torch, mut light) in &mut torch_query {
        if !torch.is_lit {
            light.intensity = 0.0;
            continue;
        }

        torch.burn_time -= time.delta_secs();

        if torch.burn_time <= 0.0 {
            torch.burn_time = 0.0;
            torch.is_lit = false;
            light.intensity = 0.0;
        }

        if torch.burn_time < 5.0 {
            let fade = torch.burn_time / 5.0 ;
            let flicker = 0.8 + (elapsed * 18.0).sin() * 0.2;
            light.intensity = torch.base_intensity * fade * flicker;
        } else {
            let flicker = 0.94 + (elapsed * 9.0).sin() * 0.06;
            light.intensity = torch.base_intensity * flicker;
        }
    }
}

fn relight_torch_at_campfire(
    keys: Res<ButtonInput<KeyCode>>,
    player_query: Query<&Transform, With<Player>>,
    campfire_query: Query<&Transform, With<Campfire>>,
    mut torch_query: Query<&mut Torch>,
) {
    if !keys.just_pressed(KeyCode::KeyE) { return; }

    let Ok(player_tf) = player_query.single() else { return; };
    let near_fire = campfire_query.iter().any(|fire_tf| player_tf.translation.distance(fire_tf.translation) < 3.5);

    if !near_fire { return; }
    for mut torch in &mut torch_query {
        torch.burn_time = torch.max_burn_time;
        torch.is_lit = true;
    }
}

fn update_warmth(
    time: Res<Time>,
    mut warmth: ResMut<PlayerWarmth>,
        player_query: Query<&Transform, With<Player>>,
        fire_query: Query<(&Transform, Option<&Campfire>, Option<&StandingTorch>), Or<(With<Campfire>, With<StandingTorch>)>>,
        torch_query: Query<&Torch>,
    ) {
        let Ok(player_tf) = player_query.single() else { return; };
        let dt = time.delta_secs();
        let near_fire = fire_query.iter().any(|(fire_tf, campfire, torch)| {
            let radius = campfire.map_or(3.0, |c| c.warm_radius);
            player_tf.translation.distance(fire_tf.translation) < radius
        });

        let torch_lit = torch_query.iter().any(|torch| torch.is_lit);

        if near_fire {
            warmth.current = (warmth.current + 2.0 * dt).min(warmth.max);
        } else if torch_lit {
            warmth.current = (warmth.current + 2.0 * dt).max(warmth.max);
        } else {
            warmth.current = (warmth.current - 12.0 * dt).max(0.0);
        } 
        
        if warmth.current <= 0.0 {
            info!("YOU FROZE");
    }
}