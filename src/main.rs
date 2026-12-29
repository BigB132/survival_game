use bevy::{ecs::{relationship::Relationship, system::command}, gltf::gltf::json::{extensions::scene::Scene, mesh}, input::mouse::MouseMotion, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use avian3d::prelude::*;

mod scene;
use scene::ScenePlugin;

use crate::scene::{FallingTree, Tree, WoodLog};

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

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, PhysicsPlugins::default(), ))
        .add_plugins(ScenePlugin)
        .add_systems(Startup, (setup_scene, grab_cursor))
        .add_systems(Update, (
            player_look,
            player_move,
            toggle_cursor,
            chop_tree,
            handle_falling_trees,
            make_sure_wood_doesnt_roll_away,
        ))
        .init_resource::<Inventory>()
        .run();
        
}

fn setup_scene (
    mut commands: Commands,
) {

    // Light
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            illuminance: 10_000.0,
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
    ));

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
    mut player_query: Query<(Entity, &mut GlobalTransform), With<Player>>,
    parent_query: Query<&ChildOf>,
    mut tree_query: Query<(Entity, &mut Tree, &RigidBody, &mut LinearVelocity, &mut AngularVelocity)>,
    cursor_query: Query<&CursorOptions, With<PrimaryWindow>>,
    mut inventory: ResMut<Inventory>,
) {
    let Ok(cursor) = cursor_query.single() else { return; };
    if cursor.grab_mode != CursorGrabMode::Locked { return; }

    if !mouse.just_pressed(MouseButton::Left) { return; }
    let Ok((player_entity, player_tf)) = player_query.single() else { return; };

    let ray_origin = player_tf.translation();
    let Ok(ray_direction) = Dir3::new(player_tf.forward().into()) else { return; };
    let max_reach = 4.0;

    let filter = SpatialQueryFilter::from_excluded_entities([player_entity]);

    if let Some(hit) = spatial_query.cast_ray(ray_origin, ray_direction, max_reach, true, &filter) {
        let target_entity = parent_query
            .get(hit.entity)
            .map(|p| p.get())
            .unwrap_or(hit.entity);

        if let Ok((tree_entity, mut tree, mut body, mut linear_vel, mut angular_vel)) = tree_query.get_mut(target_entity) {
            tree.hp -= 35.0;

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