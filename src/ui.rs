use bevy::prelude::*;

use crate::{Inventory, PlayerWarmth, Torch};

#[derive(Component)]
pub struct WoodCountText;

#[derive(Component)]
pub struct TorchBarFill;

#[derive(Component)]
pub struct WarmthBarFill;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_ui)
            .add_systems(Update, (
                update_wood_ui,
                update_status_bars
            ));
    }
}

fn setup_ui (
    mut commands: Commands,
) {  

    // crosshair
    commands.spawn(
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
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