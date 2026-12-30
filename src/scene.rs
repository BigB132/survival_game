use std::{f32::consts::TAU, process::Command};

use avian3d::prelude::*;
use bevy::{gltf::gltf::json::{extensions::material::Transmission, material}, prelude::*, state::commands};
use rand::{random_bool, random_range, rng};

use crate::Torch;

#[derive(Component)]
pub struct Tree {
    pub hp: f32,
}

#[derive(Component)]
pub struct FallingTree {
    pub timer: Timer,
}

#[derive(Component)]
pub struct Campfire {
    pub warm_radius: f32,
}

#[derive(Component)]
pub struct FlameParticle {
    lifetime: f32,
    max_lifetime: f32,
    velocity: Vec3,
    initial_scale: f32,
}

#[derive(Resource)]
pub struct FlameAssets {
    mesh: Handle<Mesh>,
    mat_core: Handle<StandardMaterial>,
    mat_outer: Handle<StandardMaterial>,
    spawn_timer: Timer,
}

#[derive(Component)]
pub struct WoodLog;

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (
            setup_scene,
            spawn_forest,
            spawn_campfire,
            setup_flame_assets,
        ))
        .add_systems(Update, (
            spawn_flame_particles,
            update_flame_particles,
        ));
    }
}

fn setup_scene (
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(50.0, 50.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.55, 0.25))),
        RigidBody::Static,
        Collider::half_space(Vec3::Y),
    ));
}

fn spawn_forest(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {

    let tree_count = 50;
    let map_half_size = 22.0;
    let min_tree_distance = 5.0;
    let clearing_radius = 4.0;

    let mut positions: Vec<Vec2> = Vec::with_capacity(tree_count);
    let mut attempts = 0;

    while positions.len() < tree_count && attempts < tree_count * 20 {
        let x = random_range(-map_half_size..map_half_size);
        let z = random_range(-map_half_size..map_half_size);
        let pos = Vec2::new(x, z);

        if pos.length() < clearing_radius {
            continue;
        }
        if positions.iter().any(|p| p.distance(pos) < min_tree_distance) {
            continue;
        }
        positions.push(pos);

        let rotation = random_range(0.0..TAU);
        let scale = random_range(0.025..0.04);

        spawn_tree(
            &mut commands,
            &asset_server,
            Vec3::new(x, 0.0, z),
            scale,
            rotation
        );
    }
}

fn spawn_tree(
    commands: &mut Commands,
    asset_server: &AssetServer,
    position: Vec3,
    scale: f32,
    rotation: f32, 
) {
    commands.spawn((
        Transform::from_translation(position)
            .with_rotation(Quat::from_rotation_y(rotation)),
        Visibility::default(),
        Tree { hp: 100.0 },
        RigidBody::Static,
    ))
    .with_children(|parent| {
        parent.spawn((
            Collider::cylinder(0.2, 4.0),
            Transform::from_xyz(0.0, 2.0, 0.0)
        ));
        parent.spawn((
            WorldAssetRoot(asset_server.load("models/pine_tree.glb#Scene0")),
            Transform::from_scale(Vec3::splat(scale)),
        ));
    });
}

fn spawn_campfire(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let fire_pos = Vec3::new(0.0, 0.0, 0.0);

    commands.spawn((
        Transform::from_translation(fire_pos),
        GlobalTransform::default(),
        Visibility::default(),
        Campfire { warm_radius: 6.0 },
        RigidBody::Static,
        Collider::cylinder(0.7, 0.5)
    ))
    .with_children(|parent| {
        parent.spawn((
            WorldAssetRoot(asset_server.load("models/campfire.glb#Scene0")),
            Transform::from_xyz(0.0, 0.0, 0.0)
                .with_scale(Vec3::splat(0.01))
        ));

        parent.spawn((
            Mesh3d(meshes.add(Cone::new(0.4, 1.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.5, 0.05),
                emissive: LinearRgba::rgb(6.0, 2.0, 0.2),
                ..default()
            })),
        ));

        parent.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.22),
                intensity: 45_000.0,
                range: 20.0,
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(0.0, 1.3, 0.0),
        ));
    });
}

fn setup_flame_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(FlameAssets {
        mesh: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        mat_core: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.8, 0.2),
            emissive: LinearRgba::rgb(8.0, 4.0, 0.5),
            unlit: true,
            ..default()
        }),
        mat_outer: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.35, 0.05),
            emissive: LinearRgba::rgb(5.0, 1.0, 0.1),
            unlit: true,
            ..default()
        }),
        spawn_timer: Timer::from_seconds(0.05, TimerMode::Repeating),
    });
}

fn spawn_flame_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut assets: ResMut<FlameAssets>,
    campfire_query: Query<&GlobalTransform, With<Campfire>>,
    torch_query: Query<(&GlobalTransform, &Torch)>,
) {
    assets.spawn_timer.tick(time.delta());
    if !assets.spawn_timer.just_finished() { return; };

    for fire_tf in &campfire_query {
        let base_pos = fire_tf.translation() + Vec3::new(0.0, 0.45, 0.0);
        spawn_single_particle(&mut commands, &assets, base_pos, 0.28, 0.22, 1.4);
    }

    for (torch_tf, torch) in &torch_query {
        if !torch.is_lit { continue; }

        let base_pos = torch_tf.translation() + Vec3::new(0.0, -0.25, 0.0);
        spawn_single_particle(&mut commands, &assets, base_pos, 0.06, 0.07, 0.75);
    }
}

fn spawn_single_particle(
    commands: &mut Commands,
    assets: &FlameAssets,
    origin: Vec3,
    spread: f32,
    size: f32,
    rise_speed: f32,
) {
    let offset = Vec3::new(random_range(-spread..spread), 0.0, random_range(-spread..spread));
    let mat = if random_bool(0.45) { 
        assets.mat_core.clone()
    } else {
        assets.mat_outer.clone()
    };

    let max_life = random_range(0.35..0.7);
    let initial_scale = size * random_range(0.7..1.25);

    commands.spawn((
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(origin + offset)
            .with_scale(Vec3::splat(initial_scale))
            .with_rotation(Quat::from_euler(EulerRot::XYZ, random_range(0.0..3.14), random_range(0.0..3.14), 0.0)),
        FlameParticle {
            lifetime: 0.0,
            max_lifetime: max_life,
            velocity: Vec3::new(
                random_range(-0.2..0.2),
                rise_speed * random_range(0.8..1.3),
                random_range(-0.2..0.2),
            ),
            initial_scale,
        },
    ));
}

fn update_flame_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut FlameParticle)>,
) {
    let dt = time.delta_secs();

    for (entity, mut transform, mut particle) in &mut query {
        particle.lifetime += dt;

        if particle.lifetime >= particle.max_lifetime {
            commands.entity(entity).despawn();
            continue;
        }

        transform.translation += particle.velocity * dt;
        transform.rotate_y(dt * 3.0);

        let remaining = 1.0 - (particle.lifetime / particle.max_lifetime);
        transform.scale = Vec3::splat(particle.initial_scale * remaining);
    }
}