use std::f32::consts::TAU;

use avian3d::prelude::*;
use bevy::{ecs::system::entity_command::clear, prelude::*};
use rand::{rng, random_range};

#[derive(Component)]
pub struct Tree {
    pub hp: f32,
}

#[derive(Component)]
pub struct FallingTree {
    pub timer: Timer,
}

#[derive(Component)]
pub struct WoodLog;

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_scene, spawn_forest));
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
            Collider::cylinder(0.4, 4.0),
            Transform::from_xyz(0.0, 2.0, 0.0)
        ));
        parent.spawn((
            WorldAssetRoot(asset_server.load("models/pine_tree.glb#Scene0")),
            Transform::from_scale(Vec3::splat(scale)),
        ));
    });
}