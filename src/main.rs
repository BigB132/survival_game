use bevy::{input::mouse::MouseMotion, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use avian3d::prelude::*;

#[derive(Component)]
struct Player {
    yaw: f32,
    pitch: f32,
    speed: f32,
}

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, PhysicsPlugins::default()))
        .add_systems(Startup, (setup_scene, grab_cursor))
        .add_systems(Update, (player_look, player_move, toggle_cursor))
        .run();
        
}

fn setup_scene (
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Ground
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(50.0, 50.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.55, 0.25))),
        RigidBody::Static,
        Collider::half_space(Vec3::Y),
    ));

    // Tree
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 3.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.45, 0.28, 0.12))),
        Transform::from_xyz(0.0, 1.5, -6.0),
        RigidBody::Static,
        Collider::cylinder(0.5, 3.0),
    ));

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
        cursor.visible = true;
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