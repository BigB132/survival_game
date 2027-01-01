use avian3d::prelude::*;
use bevy::{image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor}, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use bevy::math::Affine2;
use bevy::mesh::VertexAttributeValues;

use crate::{Player, build, inventory::{Inventory, ItemId}, ui::UpgradeMenuState};

pub const GRID_SIZE: f32 = 3.0;
pub const WALL_HEIGHT: f32 = 3.0;

#[derive(Resource, Default, PartialEq, Eq, Debug, Clone, Copy)]
pub enum GameMode {
    #[default]
    Play,
    Build,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildPiece {
    Floor,
    Wall,
    Doorway,
    Window,
    Stairs
}

impl BuildPiece {
    pub const ALL: [BuildPiece; 5] = [
        BuildPiece::Floor,
        BuildPiece::Wall,
        BuildPiece::Doorway,
        BuildPiece::Window,
        BuildPiece::Stairs
    ];

    pub fn name(&self) -> &'static str {
        match self {
            BuildPiece::Floor => "Floor",
            BuildPiece::Wall => "Wall",
            BuildPiece::Doorway => "Doorway",
            BuildPiece::Window => "Window",
            BuildPiece::Stairs => "Stairs",
        }
    }

    pub fn cost(&self) -> (u32, u32) {
        match self {
            BuildPiece::Floor => (2, 1),
            BuildPiece::Wall => (3, 0),
            BuildPiece::Doorway => (2, 0),
            BuildPiece::Window => (2, 0),
            BuildPiece::Stairs => (4, 0),
        }
    }

    pub fn is_wall_like(&self) -> bool {
        matches!(
            self,
            BuildPiece::Wall | BuildPiece::Doorway | BuildPiece::Window
        )
    }

    pub fn model_path(&self) -> &'static str {
        match self {
            BuildPiece::Floor => "models/building/floor.glb#Scene0",
            BuildPiece::Wall => "models/building/wall.glb#Scene0",
            BuildPiece::Doorway => "models/building/wall_door.glb#Scene0",
            BuildPiece::Window => "models/building/wall_window.glb#Scene0",
            BuildPiece::Stairs => "models/building/stairs.glb#Scene0",
        }
    }
}

#[derive(Resource)]
pub struct BuildState {
    pub selected: BuildPiece,
    pub rotation_steps: u8,
    pub ghost_pos: Vec3,
    pub can_place: bool,
}

impl Default for BuildState {
    fn default() -> Self {
        Self {
            selected: BuildPiece::Floor,
            rotation_steps: 0,
            ghost_pos: Vec3::ZERO,
            can_place: false,
        }
    }
}

#[derive(Component)]
pub struct BuildGhost;

#[derive(Component)]
pub struct BuiltStructure;

#[derive(Resource)]
pub struct BuildGhostMaterials {
    pub valid: Handle<StandardMaterial>,
    pub invalid: Handle<StandardMaterial>
}

#[derive(Resource)]
pub struct BuildingTexture {
    pub material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct NeedsBuildingTexture;


pub struct BuildPlugin;

impl Plugin for BuildPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<GameMode>()
            .init_resource::<BuildState>()
            .add_systems(Startup, (
                setup_build_ghost,
                setup_building_texture,
            ))
            .add_systems(Update, (
                toggle_build_mode,
                select_build_piece,
                update_build_ghost,
                update_build_ghost_color,
                place_build_piece,
                apply_texture,
            ));
    }
}

fn setup_build_ghost(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>
) {
    let valid = materials.add(StandardMaterial {
        base_color: Color::srgba(0.2, 0.9, 0.35, 0.4),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    let invalid = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.2, 0.25, 0.4),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    commands.insert_resource(BuildGhostMaterials {
        valid,
        invalid,
    });

    commands.spawn((
        WorldAssetRoot(asset_server.load(BuildPiece::Floor.model_path())),
        Transform::default(),
        Visibility::Hidden,
        BuildGhost,
    ));
}

fn setup_building_texture(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let repeat_sampler = |s: &mut ImageLoaderSettings| {
        s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: bevy::image::ImageAddressMode::Repeat,
            address_mode_v: bevy::image::ImageAddressMode::Repeat,
            ..default()
        });
    };

    let mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load_builder().with_settings(repeat_sampler).load("textures/wood_diffuse.jpg")),
        occlusion_texture: Some(asset_server.load_builder().with_settings(repeat_sampler).load("textures/wood_ao.jpg")),
        metallic_roughness_texture: Some(asset_server.load_builder().with_settings(repeat_sampler).load("textures/wood_roughness.jpg")),
        perceptual_roughness: 1.0,
        uv_transform: Affine2::from_scale(Vec2::splat(1.0)),
        ..default()
    });
    commands.insert_resource(BuildingTexture { material: mat });
}

fn toggle_build_mode(
    keys: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<GameMode>,
    menu_state: Res<UpgradeMenuState>,
    mut ghost_vis: Query<&mut Visibility, With<BuildGhost>>,
) {
    if menu_state.open || !keys.just_pressed(KeyCode::KeyB) { return; }

    *mode = match *mode {
        GameMode::Play => GameMode::Build,
        GameMode::Build => GameMode::Play,
    };

    if let Ok(mut vis) = ghost_vis.single_mut() {
        *vis = if *mode == GameMode::Build {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn select_build_piece(
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<GameMode>,
    asset_server: Res<AssetServer>,
    mut build_state: ResMut<BuildState>,
    mut ghost_query: Query<&mut WorldAssetRoot, With<BuildGhost>>,
) {
    if *mode != GameMode::Build { return; };

    let mut changed = false;

    let key_map = [
        (KeyCode::Digit1, BuildPiece::Floor),
        (KeyCode::Digit2, BuildPiece::Wall),
        (KeyCode::Digit3, BuildPiece::Doorway),
        (KeyCode::Digit4, BuildPiece::Window),
        (KeyCode::Digit5, BuildPiece::Stairs),
    ];

    for (key, piece) in key_map {
        if keys.just_pressed(key) && build_state.selected != piece {
            build_state.selected = piece;
            changed = true;
        }
    }

    if keys.just_pressed(KeyCode::KeyR) {
        build_state.rotation_steps = (build_state.rotation_steps + 1) % 4;
    }

    if changed {
        if let Ok(mut scene) = ghost_query.single_mut() {
            scene.0 = asset_server.load(build_state.selected.model_path());
        }
    }
}

fn update_build_ghost(
    mode: Res<GameMode>,
    inventory: Res<Inventory>,
    mut build_state: ResMut<BuildState>,
    player_query: Query<&GlobalTransform, With<Player>>,
    mut ghost_query: Query<&mut Transform, With<BuildGhost>>,
) {
    if *mode != GameMode::Build { return; };
    let Ok(player_tf) = player_query.single() else { return; };
    let Ok(mut ghost_tf) = ghost_query.single_mut() else { return; };

    let forward = player_tf.forward();
    let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let target = Vec3::new(
        player_tf.translation().x + flat_forward.x * 4.5,
        0.0,
        player_tf.translation().z + flat_forward.z * 4.5,
    );

    let mut snap_x = (target.x / GRID_SIZE).round() * GRID_SIZE;
    let mut snap_z = (target.z / GRID_SIZE).round() * GRID_SIZE;
    let y = 0.0;

    let rot_y = build_state.rotation_steps as f32 * std::f32::consts::FRAC_PI_2;
    if build_state.selected.is_wall_like() {
        match build_state.rotation_steps {
            0 => snap_z -= GRID_SIZE * 0.5,
            1 => snap_x += GRID_SIZE * 0.5,
            2 => snap_z += GRID_SIZE * 0.5,
            3 => snap_x -= GRID_SIZE * 0.5,
            _ => {}
        }
    }

    let pos = Vec3::new(snap_x, y, snap_z);
    build_state.ghost_pos = pos;

    ghost_tf.translation = pos;
    ghost_tf.rotation = Quat::from_rotation_y(rot_y);

    let (wood_cost, stone_cost) = build_state.selected.cost();
    build_state.can_place = inventory.count(ItemId::Wood) >= wood_cost && inventory.count(ItemId::Stone) >= stone_cost;
}

fn update_build_ghost_color(
    mode: Res<GameMode>,
    build_state: Res<BuildState>,
    ghost_mats: Res<BuildGhostMaterials>,
    ghost_query: Query<Entity, With<BuildGhost>>,
    children_query: Query<&Children>,
    mut mat_query: Query<&mut MeshMaterial3d<StandardMaterial>>
) {
    if *mode != GameMode::Build { return; };
    let Ok(ghost_entity) = ghost_query.single() else { return; };
    let target_mat = if build_state.can_place {
        ghost_mats.valid.clone()
    } else {
        ghost_mats.invalid.clone()
    };

    for descendant in children_query.iter_descendants(ghost_entity) {
        if let Ok(mut mat) = mat_query.get_mut(descendant) {
            mat.0 = target_mat.clone();
        }
    }
    
}

fn place_build_piece(
    mut commands: Commands,
    mode: Res<GameMode>,
    mouse: Res<ButtonInput<MouseButton>>,
    asset_server: Res<AssetServer>,
    build_state: Res<BuildState>,
    mut inventory: ResMut<Inventory>,
    cursor_query: Query<&CursorOptions, With<PrimaryWindow>>,
) {
    if *mode != GameMode::Build || !mouse.just_pressed(MouseButton::Left) { return; };

    let Ok(cursor) = cursor_query.single() else { return; };
    if cursor.grab_mode != CursorGrabMode::Locked { return; };
    if !build_state.can_place { return; };

    let (wood_cost, stone_cost) = build_state.selected.cost();
    if wood_cost > 0 {
        inventory.remove(ItemId::Wood, wood_cost);
    }
    if stone_cost > 0 {
        inventory.remove(ItemId::Stone, stone_cost);
    }

    let rot = Quat::from_rotation_y(build_state.rotation_steps as f32 * std::f32::consts::FRAC_PI_2);
    let piece = build_state.selected;

    commands.spawn((
        Transform::from_translation(build_state.ghost_pos).with_rotation(rot),
        GlobalTransform::default(),
        Visibility::default(),
        RigidBody::Static,
        BuiltStructure,
        NeedsBuildingTexture,
    ))
    .with_children(|parent| {
        parent.spawn((
            WorldAssetRoot(asset_server.load(piece.model_path())),
        ));

        parent.spawn((
            create_piece_collider(piece),
            create_piece_collider_transform(piece),
        ));
    });

}


fn create_piece_collider(piece: BuildPiece) -> Collider {
    match piece {
        BuildPiece::Floor => Collider::cuboid(GRID_SIZE, 0.2, GRID_SIZE),
        BuildPiece::Wall | BuildPiece::Doorway | BuildPiece::Window => Collider::cuboid(GRID_SIZE, WALL_HEIGHT, 0.25),
        BuildPiece::Stairs => Collider::cuboid(GRID_SIZE, 0.25, GRID_SIZE * 1.2),
    }
}

fn create_piece_collider_transform(piece: BuildPiece) -> Transform {
    match piece {
        BuildPiece::Floor => Transform::from_xyz(0.0, 0.1, 0.0),
        BuildPiece::Wall | BuildPiece::Doorway | BuildPiece::Window => Transform::from_xyz(0.0, WALL_HEIGHT * 0.5, 0.0),
        BuildPiece::Stairs => Transform::from_xyz(0.0, WALL_HEIGHT * 0.5, 0.0),
    }
}

fn apply_texture(
    mut commands: Commands,
    tex: Res<BuildingTexture>,
    structures: Query<Entity, (With<BuiltStructure>, With<NeedsBuildingTexture>)>,
    children_query: Query<&Children>,
    mut mat_query: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mesh_query: Query<&Mesh3d>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for entity in &structures {
        let mut applied = false;
        for descendant in children_query.iter_descendants(entity) {
            if let Ok(mut mat) = mat_query.get_mut(descendant) {
                mat.0 = tex.material.clone();
                applied = true;
            }
            if let Ok(mesh3d) = mesh_query.get(descendant) {
                if let Some(mut mesh) = meshes.get_mut(&mesh3d.0) {
                    apply_box_projection_uvs(&mut mesh, 1.0);
                }
            }
        }

        if applied {
            commands.entity(entity).remove::<NeedsBuildingTexture>();
        }
    }
} 

fn apply_box_projection_uvs(
    mesh: &mut Mesh,
    uv_scale: f32, 
) {
    let Some(VertexAttributeValues::Float32x3(positions)) = 
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };

    let Some(VertexAttributeValues::Float32x3(normals)) = 
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        return;
    };

    let uvs: Vec<[f32; 2]> = positions.iter().zip(normals.iter())
        .map(|(p, n)| {
            let ax = n[0].abs();
            let ay =n[1].abs();
            let az = n[2].abs();

            let (u, v) = if ay >= ax && ay >= az {
                (p[0], p[2])
            } else if ax >= az {
                (p[2], p[1])
            } else {
                (p[0], p[1])
            };

            [u * uv_scale, v * uv_scale]
        })
        .collect();

    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
}