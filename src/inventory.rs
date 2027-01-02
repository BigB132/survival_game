use std::collections::HashMap;

use bevy::prelude::*;
use crate::build::GameMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemId {
    Wood,
    TorchItem,
    Stone,   
}

impl ItemId {
    pub fn name(&self) -> &'static str {
        match self {
            ItemId::Wood => "Wood",
            ItemId::TorchItem => "Torch",
            ItemId::Stone => "Stone",
        }
    }

    pub fn icon_path(&self) -> &'static str {
        match self {
            ItemId::Wood => "icons/wood.png",
            ItemId::TorchItem => "icons/torch.png",
            ItemId::Stone => "icons/stone.png",
        }
    }
}

#[derive(Resource, Default)]
pub struct Inventory {
    pub items: HashMap<ItemId, u32>,
    pub selected_slot: usize,
}

impl Inventory {
    pub fn add(&mut self, item: ItemId, amount: u32) {
        *self.items.entry(item).or_insert(0) += amount;
    }

    pub fn remove(&mut self, item: ItemId, amount: u32) -> bool {
        let count = self.items.entry(item).or_insert(0);
        if *count >= amount {
            *count -= amount;
            return true 
        } else {
            return false
        }
    }

    pub fn count(&self, item: ItemId) -> u32 {
        self.items.get(&item).copied().unwrap_or(0)
    }
}

const HOTBAR_ITEMS: [ItemId; 3] = [ItemId::Wood, ItemId::TorchItem, ItemId::Stone];

#[derive(Component)]
pub struct HotbarSlot {
    pub index: usize,
    pub item: ItemId,
}

#[derive(Component)]
pub struct HotbarCountText {
    pub item: ItemId,
}

#[derive(Component)]
pub struct NormalHotbarRoot;

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hotbar_ui)
            .add_systems(Update, (
                select_hotbar_slot,
                update_hotbar_ui,
                toggle_hotbar,
            ));
    }
}

fn setup_hotbar_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(22.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
        NormalHotbarRoot,
    ))
    .with_children(|root| {
        root.spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.06, 0.06, 0.72))
        ))
        .with_children(|bar| {
            for (index, item) in HOTBAR_ITEMS.iter().enumerate() {
            bar.spawn((
                Node {
                    width: Val::Px(64.0),
                    height: Val::Px(64.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(6.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BorderColor::all(if index == 0 {
                    Color::srgb(1.0, 0.8, 0.35)
                } else {
                    Color::srgba(1.0, 1.0,1.0, 0.12)
                }),
                BackgroundColor(Color::srgba(0.14, 0.14, 0.14, 0.85)),
                HotbarSlot { index, item: *item },
            ))
            .with_children(|slot| {
                slot.spawn((
                    Text::new(format!("{}", index + 1)),
                    TextFont {
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(Color::srgba(0.85, 0.85, 0.85, 0.55))
                ));
                slot.spawn((
                    Node {
                        width: Val::Px(20.0),
                        height: Val::Px(20.0),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    ImageNode::new(asset_server.load(item.icon_path()))
                ));
                slot.spawn((
                    Text::new("0"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.92, 0.85)),
                    HotbarCountText { item: *item},
                ));
            });
        }
        }); 
    });
}

fn select_hotbar_slot(
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<GameMode>,
    mut inventory: ResMut<Inventory>,
) {
    if *mode == GameMode::Build { return; };

    if keys.just_pressed(KeyCode::Digit1) {
        inventory.selected_slot = 0;
    } else if keys.just_pressed(KeyCode::Digit2) {
        inventory.selected_slot = 1;
    } else if keys.just_pressed(KeyCode::Digit3) {
        inventory.selected_slot = 2;
    }
}

fn update_hotbar_ui(
    inventory: Res<Inventory>,
    mut slot_query: Query<(&HotbarSlot, &mut BorderColor)>,
    mut text_query: Query<(&HotbarCountText, &mut Text)>,
) {
    if !inventory.is_changed() { return; }

    for (slot, mut border) in &mut slot_query {
        *border = BorderColor::all(if slot.index == inventory.selected_slot {
            Color::srgb(1.0, 0.8, 0.35)
        } else {
            Color::srgba(1.0, 1.0, 1.0, 0.12)
        });
    }

    for (count_text, mut text) in &mut text_query {
        **text = format!("{}", inventory.count(count_text.item));
    }
}

fn toggle_hotbar(
    mode: Res<GameMode>,
    mut query: Query<(&mut Node, &mut Visibility), With<NormalHotbarRoot>>,
) {
    let show = *mode == GameMode::Play;
    let target_display = if show { Display::Flex } else { Display::None };
    let target_vis = if show { Visibility::Visible } else { Visibility::Hidden };

    for (mut node, mut vis) in &mut query {
        if node.display != target_display {
            node.display = target_display;
        }
        if *vis != target_vis {
            *vis = target_vis;
        }
    }
}