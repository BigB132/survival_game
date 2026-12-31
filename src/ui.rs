use avian3d::{collision::collider::Collider, dynamics::rigid_body::RigidBody};
use bevy::{log::tracing_subscriber::filter::combinator, prelude::*, ui_widgets::Button, window::{CursorOptions, PrimaryWindow}};

use crate::{Inventory, Player, PlayerWarmth, Torch, scene::{Campfire, StandingTorch}};

#[derive(Component)]
pub struct WoodCountText;

#[derive(Component)]
pub struct CraftTorchButton;

#[derive(Component)]
pub struct TorchCountText;


#[derive(Component)]
pub struct TorchBarFill;

#[derive(Component)]
pub struct WarmthBarFill;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_ui)
            .init_resource::<UpgradeMenuState>()
            .add_systems(Update, (
                update_wood_ui,
                update_status_bars,
                toggle_upgrade_menu,
                handle_upgrade_button,
                handle_craft_lantern_button,
                place_lantern
            ));
    }
}

#[derive(Resource, Default)]
pub struct UpgradeMenuState {
    pub open: bool,
    pub torch_level: u32,
}

#[derive(Component)]
pub struct UpgradeMenuRoot;

#[derive(Component)]
pub struct UpgradeTorchButton;

#[derive(Component)]
pub struct UpgradeTorchText;

fn setup_ui (
    mut commands: Commands,
) {  

    // crosshair
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|parent| {
        parent.spawn((
            Node {
                width: Val::Px(6.0),
                height: Val::Px(6.0),
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.75))
        ));
    });

    commands.spawn( 
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            left: Val::Px(20.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            ..default()
        }
    )
    .with_children(|root| {
        // WODD COUNTER
        root.spawn((
            Node {
                padding: UiRect::axes(Val::Px(14.0),Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                align_items: AlignItems::Center,
                align_self: AlignSelf::FlexStart,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.08, 0.08, 0.7)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Wood: 0"),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.92, 0.85)),
                WoodCountText,
            ));
        });

        // TORCH DURATION BAR
        root.spawn((
            Node {
                width: Val::Px(180.0),
                height: Val::Px(10.0),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.08, 0.08, 0.7))
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(1.0, 0.62, 0.15)),
                TorchBarFill,
            ));
        });

        // WARMTH BAR
        root.spawn(
            Node {
                width: Val::Px(180.0),
                height: Val::Px(10.0),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                overflow: Overflow::clip(),
                ..default()
            }
        )
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.9, 0.3, 0.25)),
                WarmthBarFill,
            ));
        });
    });

    // UPGRADE UI
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        GlobalZIndex(10),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
        Visibility::Hidden,
        UpgradeMenuRoot,
    ))
    .with_children(|overlay| {
        overlay.spawn((
            Node {
                width: Val::Px(320.0),
                padding: UiRect::all(Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(14.0),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.09, 0.08, 0.95)),
        ))
        .with_children(|panel| {
            // HEADER
            panel.spawn((
                Text::new("Campfire Upgrades"),
                TextFont {
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0., 0.4)),
            ));

            // UPGRADE TORCH BUTTON
            panel.spawn((
                Button,
                Interaction::default(),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.28, 0.22, 0.16)),
                UpgradeTorchButton,
            ))
            .with_children(|btn| {
                btn.spawn((
                    Text::new("Lv. 1 -> Lv. 2 | 5 Wood"),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.92, 0.85)),
                    UpgradeTorchText,
                ));
            });

            // BUY TORCH BUTTON
            panel.spawn((
                Button,
                Interaction::default(),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.28, 0.22, 0.16)),
                CraftTorchButton,
            ))
            .with_children(|btn| {
                btn.spawn((
                    Text::new("Craft Standing Torch | 3 Wood"),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.92, 0.85))
                ));
            });

            panel.spawn((
                Text::new("Press [F] or [ESC] to close"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgba(0.8, 0.8, 0.8, 0.6))
            ));


        });
    });

}

fn update_wood_ui(
    inventory: ResMut<Inventory>,
    mut text_query: Query<&mut Text, With<WoodCountText>>
) {
    if !inventory.is_changed() { return; };
    if let Ok(mut text) = text_query.single_mut() {
        **text = format!("Wood: {}", inventory.wood);
    }
}

fn update_status_bars(
    warmth: Res<PlayerWarmth>,
    torch_query: Query<&Torch>,
    mut torch_bar_query: Query<&mut Node, (With<TorchBarFill>, Without<WarmthBarFill>)>,
    mut warmth_bar_query: Query<(&mut Node, &mut BackgroundColor), With<WarmthBarFill>>,
) {
    if let (Ok(torch), Ok(mut bar_node)) = (torch_query.single(), torch_bar_query.single_mut()) {
        let ratio = (torch.burn_time / torch.max_burn_time).clamp(0.0, 1.0);
        bar_node.width = Val::Percent(ratio * 100.0);
    }

    if let Ok((mut bar_node, mut bar_color)) = warmth_bar_query.single_mut() {
        let ratio = (warmth.current / warmth.max).clamp(0.0, 1.0);
        bar_node.width = Val::Percent(ratio * 100.0);

        bar_color.0 = if ratio < 0.35 {
            Color::srgb(0.25, 0.7, 1.0)
        } else {
            Color::srgb(0.9, 0.3, 0.25)
        }
    }
}

fn toggle_upgrade_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu_state: ResMut<UpgradeMenuState>,
    player_query: Query<&Transform, With<Player>>,
    campfire_query: Query<&Transform, With<Campfire>>, 
    mut menu_query: Query<&mut Visibility, With<UpgradeMenuRoot>>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let Ok(mut menu_vis) = menu_query.single_mut() else { return; };
    let Ok(mut cursor) = cursor_query.single_mut() else { return; };

        if keys.just_pressed(KeyCode::Escape) && menu_state.open {
            menu_state.open = false;
            *menu_vis = Visibility::Hidden;
            cursor.visible = false;
            cursor.grab_mode = bevy::window::CursorGrabMode::Locked;
            return;
        }

        if !keys.just_pressed(KeyCode::KeyF) { return; }

        let Ok(player_tf) = player_query.single() else { return; };
        let near_fire = campfire_query.iter().any(|fire_tf| player_tf.translation.distance(fire_tf.translation) < 3.5);

        if !menu_state.open && !near_fire { return; };

        menu_state.open = !menu_state.open;

        if menu_state.open {
            *menu_vis = Visibility::Visible;
            cursor.visible = true;
            cursor.grab_mode =    bevy::window::CursorGrabMode::None;
        } else {
            *menu_vis = Visibility::Hidden;
            cursor.visible = false;
            cursor.grab_mode = bevy::window::CursorGrabMode::Locked;
        }
}

fn handle_upgrade_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<UpgradeTorchButton>)>,
    mut inventory: ResMut<Inventory>,
    mut menu_state: ResMut<UpgradeMenuState>,
    mut torch_query: Query<(&mut Torch, &mut PointLight)>,
    mut text_query: Query<&mut Text, With<UpgradeTorchText>>,
) {
    let current_level = menu_state.torch_level.max(1);
    let cost = current_level * 5;

    
    for (interaction, mut bg_color) in &mut interaction_query {
        info!("Hello");
        match *interaction {
            Interaction::Hovered => {
                bg_color.0 = Color::srgb(0.42, 0.32, 0.22);
            }
            Interaction::None => {
                bg_color.0 = Color::srgb(0.28, 0.22, 0.16);
            }
            Interaction::Pressed => {
                if inventory.wood < cost {
                    info!("Not enough wood!");
                    bg_color.0 = Color::srgb(0.55, 0.18, 0.18);
                    continue;
                }

                inventory.wood -= cost;
                menu_state.torch_level = current_level + 1;

                for (mut torch, mut light) in &mut torch_query {
                    torch.max_burn_time += 15.0;
                    torch.burn_time = torch.max_burn_time;
                    torch.is_lit = true;
                    torch.base_intensity += 5_000.0;
                    light.range += 4.0;
                }

                if let Ok(mut text) = text_query.single_mut() {
                    let next_level = menu_state.torch_level;
                    let next_cost = next_level * 5;
                    **text = format!(
                        "Upgrade Torch (Lv.{} -> Lv.{}) | {} Wood",
                        next_level,
                        next_level + 1,
                        next_cost,
                    );
                }
            }
        }
    }
}

fn handle_craft_lantern_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<CraftTorchButton>)>,
    mut inventory: ResMut<Inventory>,
) {
    let cost = 3;

    for (interaction, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Hovered => {
                bg_color.0 = Color::srgb(0.42, 0.32, 0.22);
            }
            Interaction::None => {
                bg_color.0 = Color::srgb(0.28, 0.22, 0.16);
            }
            Interaction::Pressed => {
                if inventory.wood < cost {
                    info!("Insufficent wood");
                    bg_color.0 = Color::srgb(0.55, 0.18, 0.18);
                    continue;
                }

                inventory.wood -= cost;
                inventory.torches += 1;
                bg_color.0 = Color::srgb(0.25, 0.5, 0.28);
            }
        }
    }
}

fn place_lantern(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut inventory: ResMut<Inventory>,
    menu_state: Res<UpgradeMenuState>,
    player_query: Query<&Transform, With<Player>>,
    asset_server: Res<AssetServer>,
) {
    if menu_state.open || !keys.just_pressed(KeyCode::KeyB) { return; };

    if inventory.torches == 0 {
        info!("No torches!");
        return;
    } 

    let Ok(player_tf) = player_query.single() else { return; };

    let forward = player_tf.forward();
    let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let spawn_pos = Vec3::new(
        player_tf.translation.x + flat_forward.x * 2.5,
        0.0,
        player_tf.translation.z + flat_forward.z * 2.5,
    );

    inventory.torches -= 1;

    commands.spawn((
        Transform::from_translation(spawn_pos),
        GlobalTransform::default(),
        Visibility::default(),
        StandingTorch { warm_radius: 4.0 },
        RigidBody::Static,
        Collider::cylinder(0.15, 1.2),
    ))
    .with_children(|parent| {
        parent.spawn((
            WorldAssetRoot(asset_server.load("models/torch.glb#Scene0")),
            Transform::from_xyz(0.0, -0.5, 0.0)
        ));

        parent.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.72, 0.32),
                intensity: 22_000.0,
                range: 14.0,
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(0.0, 1.35, 0.0),
        ));
    });
}