use bevy::{ecs::{relationship::Relationship}, input::mouse::MouseMotion, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use avian3d::prelude::*;

mod scene;
use scene::ScenePlugin;

mod ui;
use ui::UIPlugin;

use crate::scene::{Campfire, FallingTree, Tree, WoodLog};

#[derive(Component)]
struct Player {
    yaw: f32,
    pitch: f32,
    speed: f32,
}

#[derive(Resource, Default)]
struct Inventory {
    wood: u32,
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

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, PhysicsPlugins::default(), ))
        .add_plugins((
            ScenePlugin,
            UIPlugin,
        ))
        .add_systems(Startup, (setup_scene, grab_cursor))
        .add_systems(Update, (
            player_look,
            player_move,
            toggle_cursor,
            chop_tree,
            handle_falling_trees,
            make_sure_wood_doesnt_roll_away,
            pickup_wood_logs,
            animate_axe,
            update_torch,
            relight_torch_at_campfire,
        ))
        .init_resource::<Inventory>()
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
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if let Ok(mut cursor) = cursor_query.single_mut() {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}

fn toggle_cursor(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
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
    for (mut transform, player, mut velocity) in &mut player_query {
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

fn chop_tree(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    spatial_query: SpatialQuery,
    mut player_query: Query<(Entity, &GlobalTransform), With<Player>>,
    parent_query: Query<&ChildOf>,
    mut tree_query: Query<(Entity, &mut Tree, &GlobalTransform, &mut LinearVelocity, &mut AngularVelocity), Without<Player>>,
    mut axe_query: Query<&mut Axe>,
    cursor_query: Query<&CursorOptions, With<PrimaryWindow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(cursor) = cursor_query.single() else { return; };
    if cursor.grab_mode != CursorGrabMode::Locked { return; }

    if !mouse.just_pressed(MouseButton::Left) { return; }
    let Ok((player_entity, player_tf)) = player_query.single() else { return; };

    if let Ok(mut axe) = axe_query.single_mut() {
        if !axe.swinging {
            axe.swinging = true;
            axe.swing_timer.reset();
        }
    }

    let ray_origin = player_tf.translation();
    let Ok(ray_direction) = Dir3::new(player_tf.forward().into()) else { return; };
    let max_reach = 4.0;

    let filter = SpatialQueryFilter::from_excluded_entities([player_entity]);

    if let Some(hit) = spatial_query.cast_ray(ray_origin, ray_direction, max_reach, true, &filter) {
        let target_entity = parent_query
            .get(hit.entity)
            .map(|p| p.get())
            .unwrap_or(hit.entity);

        if let Ok((tree_entity, mut tree, tree_global_tf, mut linear_vel, mut angular_vel)) = tree_query.get_mut(target_entity) {
            tree.hp -= 35.0;

            let hit_pos = ray_origin + *ray_direction * hit.distance;
            let hit_normal = hit.normal;

            let tree_global_inv = tree_global_tf.affine().inverse();
            let local_pos = tree_global_inv.transform_point3(hit_pos);
            let local_normal = tree_global_inv.transform_vector3(hit_normal).normalize_or_zero();

            let local_rot = Quat::from_rotation_arc(Vec3::Z, local_normal);

            let mark_entity = commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.28, 0.08, 0.12))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.50, 0.40, 0.05),
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_translation(local_pos - local_normal * 0.01)
                    .with_rotation(local_rot)
            ))
            .id();

        commands.entity(target_entity).add_child(mark_entity);

            if tree.hp <= 0.0 {
                commands.entity(tree_entity).insert(RigidBody::Dynamic);
                let fall_dir = Vec3::new(ray_direction.x, 0.0, ray_direction.z).normalize_or_zero();
                let tilt_axis = Vec3::Y.cross(fall_dir).normalize_or_zero();
                linear_vel.0 = fall_dir * 0.8;
                angular_vel.0 = tilt_axis * -2.5;

                commands.entity(target_entity).remove::<Tree>().insert(FallingTree {
                    timer: Timer::from_seconds(3.0, TimerMode::Once)
                });
            }
        }
    }
}

fn handle_falling_trees(
    mut commands: Commands,
    time: Res<Time>,
    mut falling_query: Query<(Entity, &Transform, &mut FallingTree)>,
    asset_server: Res<AssetServer>,
) {
    for (entity, transform, mut falling) in &mut falling_query {
        falling.timer.tick(time.delta());

        if falling.timer.just_finished() {
            let base_pos = transform.translation;

            let log_scene = asset_server.load("models/pine_log.glb#Scene0");

            spawn_wood_log(&mut commands, base_pos, 0.75, log_scene.clone());
            commands.entity(entity).despawn();
        }
    }
}

fn spawn_wood_log(
    commands: &mut Commands,
    position: Vec3,
    model_scale: f32,
    log_scene: Handle<WorldAsset>,
) {
    commands.spawn((
        Transform::from_translation(position),
        GlobalTransform::default(),
        Visibility::default(),
        WoodLog,
        RigidBody::Dynamic,
        LinearVelocity(Vec3::new(0.0, -0.5, 0.0)),
        LinearDamping(2.0),
        AngularDamping(3.0),
    ))
    .with_children(|parent| {
        parent.spawn((
            Collider::cuboid(0.3, 0.5, 1.7),
            Transform::from_xyz(0.0, 0.15, 0.0),
        ));
        parent.spawn((
            WorldAssetRoot(log_scene),
            Transform::from_scale(Vec3::splat(model_scale)),
        ));
    });
}

fn make_sure_wood_doesnt_roll_away (
    mut commands: Commands,
    mut query: Query<(Entity, &RigidBody, &LinearVelocity, &AngularVelocity), With<WoodLog>>,
) {
    for (entity, body, lin_vel, ang_vel) in &mut query {
        if *body != RigidBody::Dynamic { continue; }

        if lin_vel.0.length() < 0.05 && ang_vel.0.length() < 0.05 {
            commands.entity(entity).insert(RigidBody::Static);
        }
    }
}

fn pickup_wood_logs(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    player_query: Query<&Transform, With<Player>>,
    log_query: Query<(Entity, &Transform), With<WoodLog>>,
    mut inventory: ResMut<Inventory>,
) {
    let Ok(player_tf) = player_query.single() else { return; };

    if !mouse.just_pressed(MouseButton::Left) { return; }
    
    for (log_entity, log_tf) in &log_query {
        if player_tf.translation.distance(log_tf.translation) < 4.0 {
            inventory.wood += 1;
            commands.entity(log_entity).despawn();
        }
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