use std::{f32::consts::TAU};

use avian3d::prelude::*;
use bevy::{ecs::{relationship::Relationship}, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use rand::{random_bool, random_range};

use crate::{Axe, Inventory, Player, Torch, inventory::{self, ItemId::{Stone, Wood}}, ui::UpgradeMenuState};

#[derive(Component)]
pub struct Tree {
    pub hp: f32,
}

#[derive(Component)]
pub struct FallingTree {
    pub timer: Timer,
}

#[derive(Component)]
pub struct Rock {
    hp: f32,
}

#[derive(Component)]
pub struct RockHitShake {
    timer: Timer,
    base_scale: Vec3,
}

#[derive(Component)]
pub struct RockParticle {
    lifetime: f32,
    max_lifetime: f32,
    velocity: Vec3,
}

#[derive(Component)]
pub struct Campfire {
    pub warm_radius: f32,
}

#[derive(Component)]
pub struct StandingTorch {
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
            spawn_rocks,
            spawn_campfire,
            setup_flame_assets,
        ))
        .add_systems(Update, (
            spawn_flame_particles,
            update_flame_particles,
            chop_tree,
            handle_falling_trees,
        ))
        .add_systems(Update, (
            make_sure_wood_doesnt_roll_away,
            pickup_wood_logs,
            animate_rock_shake,
            update_rock_particles,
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
    let attempts = 0;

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

fn spawn_rocks(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    for _ in 0..18 {
        let angle = random_range(0.0..std::f32::consts::TAU);
        let dist = random_range(8.0..38.0);
        let x = angle.cos() * dist;
        let z = angle.sin() * dist;
        let scale = random_range(0.6..1.3);

        commands.spawn((
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(random_range(0.0..3.14))),
            GlobalTransform::default(),
            Visibility::default(),
            Rock { hp: 100.0 },
            RigidBody::Static,
        ))
        .with_children(|parent| {
            parent.spawn((
                Collider::sphere(1.0 * scale),
                Transform::from_xyz(0.0, 0.45 * scale, 0.0),
            ));
            parent.spawn((
                WorldAssetRoot(asset_server.load("models/rock.glb#Scene0")),
                Transform::from_xyz(0.0, 0.1 * scale, 0.0).with_scale(Vec3::splat(scale * 0.03))
            ));
        });
    }
}

fn chop_tree(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    spatial_query: SpatialQuery,
    player_query: Query<(Entity, &GlobalTransform), With<Player>>,
    parent_query: Query<&ChildOf>,
    mut tree_query: Query<(Entity, &mut Tree, &GlobalTransform, &mut LinearVelocity, &mut AngularVelocity), Without<Player>>,
    mut rock_query: Query<(Entity, &mut Rock)>,
    mut axe_query: Query<&mut Axe>,
    cursor_query: Query<&CursorOptions, With<PrimaryWindow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    menu_state: Res<UpgradeMenuState>,
    mut inventory: ResMut<Inventory>,
    mut transform_query: Query<&Transform>,
) {
    if menu_state.open { return; }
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

        
        if let Ok((rock_entity, mut rock)) = rock_query.get_mut(target_entity) {
            rock.hp -= 35.0;

            info!("STONE HIT");

            let hit_pos = ray_origin + ray_direction * hit.distance;

            let chip_mesh = meshes.add(Cuboid::new(0.12, 0.12, 0.12));
            let chip_mat = materials.add(Color::srgb(0.48, 0.49, 0.52));

            for _ in 0..5 {
                let vel = Vec3::new(
                    random_range(-2.5..2.5),
                    random_range(1.5..4.0),
                    random_range(-2.5..2.5)
                );
                commands.spawn((
                    Mesh3d(chip_mesh.clone()),
                    MeshMaterial3d(chip_mat.clone()),
                    Transform::from_translation(hit_pos),
                    RockParticle {
                        lifetime: 0.0,
                        max_lifetime: random_range(0.35..0.6),
                        velocity: vel,
                    }
                ));
            }
            
            if rock.hp <= 0.0 {
                inventory.add(Stone, random_range(1..3));
                commands.entity(rock_entity).despawn();
            } else {
                let hp_ratio = (rock.hp / 100.0).clamp(0.45, 1.0);
                commands.entity(rock_entity).insert(RockHitShake {
                    timer: Timer::from_seconds(0.18, TimerMode::Once),
                    base_scale: Vec3::splat(hp_ratio),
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
            inventory.add(Wood, 1);
            commands.entity(log_entity).despawn();
        }
    }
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
    standing_torch_query: Query<&GlobalTransform, With<StandingTorch>>,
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

    for standing_torch_tf in &standing_torch_query {
        let base_pos = standing_torch_tf.translation() + Vec3::new(0.0, 0.75, 0.0);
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

fn animate_rock_shake(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut RockHitShake)>,
) {
    for (entity, mut transform, mut shake) in &mut query {
        shake.timer.tick(time.delta());

        let t = shake.timer.fraction();
        let pulse = 1.0 + ((t * std::f32::consts::PI).sin() * 0.14);
        transform.scale = shake.base_scale;

        if shake.timer.just_finished() {
            transform.scale = shake.base_scale;
            commands.entity(entity).remove::<RockHitShake>();
        }

    }
}

fn update_rock_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut RockParticle)>,
) {
    let dt = time.delta_secs();

    for (entity, mut transform, mut particle) in &mut query {
        particle.lifetime += dt;

        if particle.lifetime >= particle.max_lifetime {
            commands.entity(entity).despawn();
            continue;
        }

        particle.velocity.y -= 9.8 * dt;
        transform.translation += particle.velocity * dt;
        transform.rotate_x(dt * 8.0);
        transform.rotate_y(dt * 6.0);

        let remaining = 1.0 - (particle.lifetime / particle.max_lifetime);
        transform.scale = Vec3::splat(remaining);

    }
}