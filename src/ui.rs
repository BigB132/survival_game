use bevy::prelude::*;

use crate::Inventory;

#[derive(Component)]
pub struct WoodCountText;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_ui)
            .add_systems(Update, update_wood_ui);
    }
}

fn setup_ui (
    mut commands: Commands,
) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            left: Val::Px(20.0),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            border_radius: BorderRadius::all(Val::Px(8.0)), 
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.08, 0.08, 0.7))
    ))
    .with_children(|parent| {
        parent.spawn((
            Text::new("Wood: 0"),
            TextFont {
                font_size: FontSize::Px(64.0),
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.92, 0.85)),
            WoodCountText,
        ));
    });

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