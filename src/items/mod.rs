use bevy::prelude::*;
use avian_pickup::{interaction::HeldBy, /*prop::HeldProp*/};
use avian3d::prelude::CollisionLayers;
use bevy_asset_loader::{asset_collection::AssetCollection, loading_state::{LoadingStateAppExt, config::{ConfigureLoadingState, LoadingStateConfig}}};
use bevy_common_assets::ron::RonAssetPlugin;
use serde::Deserialize;
use std::{collections::HashMap, iter};

mod ammo;
mod applicable;
mod armor;
mod books;
mod cart;
mod consumable;
mod container;
mod drillable;
mod equip;
mod health_pack;
mod key;
mod mana_pack;
mod misc;
mod sample;
mod socket;
mod weapons;

pub use ammo::*;
pub use applicable::*;
pub use armor::*;
pub use books::*;
pub use cart::*;
pub use consumable::*;
pub use container::*;
pub use drillable::*;
pub use equip::*;
pub use health_pack::*;
pub use key::*;
pub use mana_pack::*;
pub use misc::*;
pub use sample::*;
pub use socket::*;
pub use weapons::*;

use crate::{AnalysisResults, BootStrap};

pub const DEFAULT_ITEM_MODEL: &str = "default_item.glb";

#[derive(Deserialize, Clone, Debug)]
pub enum ItemKind {
    Misc,
    Container,
    Sample { analysis: AnalysisResults },
    Book { contents: String },
    Ammo,
    Armor { armor_type: ArmorType, defense: i32 },
    Weapon { weapon_type: WeaponType },
    HealthPack,
    ManaPack,
    ApplicableSubstance,
}

#[derive(Asset, TypePath, Deserialize, Clone, Debug)]
pub struct ItemDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub weight: i32,
    pub kind: ItemKind,
    #[serde(default)]
    pub model: Option<String>,
}

#[derive(Asset, TypePath, Deserialize, Clone, Debug)]
pub struct ItemDefinitions(Vec<ItemDefinition>);

#[derive(AssetCollection, Resource, TypePath, Clone, Debug)]
pub struct ItemDefinitionsHandle{
    #[asset(path = "items.ron")]
    pub handle: Handle<ItemDefinitions>,
}

#[derive(Resource)]
pub struct ItemDatabase(pub HashMap<String, ItemDefinition>);

impl FromWorld for ItemDatabase {
    fn from_world(world: &mut World) -> Self {
        let handle = world.resource::<ItemDefinitionsHandle>();
        let definitions = world.resource::<Assets<ItemDefinitions>>();

        let list = definitions
            .get(&handle.handle)
            .expect("ItemDefinitions must be loaded before ItemDatabase is initialized");

        ItemDatabase(
            list.0
                .iter()
                .map(|def| (def.id.clone(), def.clone()))
                .collect(),
        )
    }
}

#[derive(Component, Reflect, Clone, Default)]
#[reflect(Component)]
pub struct RegisteredItem;

#[derive(Component, Reflect, Clone, Default)]
#[reflect(Component)]
pub struct Weight(pub i32);

#[derive(Component, Reflect, Clone, Default)]
#[reflect(Component)]
pub struct Description(pub String);

#[derive(EntityEvent)]
pub struct ItemInteractionEvent {
    entity: Entity,
}

#[derive(Component, Reflect, Clone)]
#[reflect(Component)]
pub struct ItemId(pub String);

#[derive(Component, Reflect, Clone, Default)]
#[reflect(Component)]
pub struct ItemDetails {
    pub name: String,
    pub description: Description,
    pub weight: Weight,
}

pub fn spawn_item_from_definition(
    commands: &mut Commands,
    asset_server: &AssetServer,
    def: &ItemDefinition,
) -> Entity {
    let mut entity = commands.spawn((
            ItemId(def.id.clone()),
            ItemDetails {
                name: def.name.clone(),
                description: Description(def.description.clone()),
                weight: Weight(def.weight),
            },
            Visibility::Hidden,
    ));

    if let Some(path) = &def.model {
        //entity.insert(WorldAssetRoot(
        //        asset_server.load(GltfAssetLabel::Scene(0).from_asset(path.clone())),
        //));
        entity.insert((
            Mesh3d(asset_server.load(
                GltfAssetLabel::Primitive { mesh: 0, primitive: 0 }.from_asset(path.clone()),
            )),
            MeshMaterial3d::<StandardMaterial>(asset_server.load(
                    format!("{}#{}/std", path.clone(), GltfAssetLabel::Material { index: 0, is_scale_inverted: false }),
            )),
        ));
    } else {
        //entity.insert(WorldAssetRoot(
        //        asset_server.load(GltfAssetLabel::Scene(0).from_asset(DEFAULT_ITEM_MODEL)),
        //));
        entity.insert((
            Mesh3d(asset_server.load(
                GltfAssetLabel::Primitive { mesh: 0, primitive: 0 }.from_asset(DEFAULT_ITEM_MODEL),
            )),
            MeshMaterial3d::<StandardMaterial>(asset_server.load(
                    format!("{}#{}/std", DEFAULT_ITEM_MODEL, GltfAssetLabel::Material { index: 0, is_scale_inverted: false }),
            )),
        ));
    }

    match &def.kind {
        ItemKind::Misc                                              => { entity.insert(MiscItem); }
        ItemKind::Container                                         => { entity.insert(Container); }
        ItemKind::Sample { .. }                                     => { entity.insert(SampleItem { analyzed: false, botched: false }); }
        ItemKind::Book { contents }                        => { entity.insert(Book { title: def.name.clone(), contents: contents.clone() }); }
        ItemKind::Ammo                                              => { entity.insert(Ammo); }
        ItemKind::Armor { armor_type, defense }   => { entity.insert(Armor { armor_type: armor_type.clone(), defense: defense.clone() }); }
        ItemKind::Weapon { weapon_type }               => { entity.insert(Weapon { weapon_type: weapon_type.clone() }); }
        ItemKind::HealthPack                                        => { entity.insert(HealthItem); }
        ItemKind::ManaPack                                          => { entity.insert(ManaItem); }
        ItemKind::ApplicableSubstance                               => { entity.insert(ApplicatorSubstance); }
    }

    entity.id()
}

pub struct ItemPlugin;
impl Plugin for ItemPlugin {
    fn build(&self, app: &mut App) {
        app
            .register_type::<ItemDetails>()
            .register_type::<SocketItem>()
            .register_type::<PlugItem>()
            .register_type::<MountPoint>()
            .add_plugins((
                    AmmoPlugin,
                    ArmorPlugin,
                    BookPlugin,
                    MiscItemPlugin,
                    ContainerPlugin,
                    WeaponPlugin,
                    SampleItemPlugin,
                    DrillableItemPlugin,
                    SocketItemPlugin,
                    RonAssetPlugin::<ItemDefinitions>::new(&["ron"]),
            ))
            .configure_loading_state(
                LoadingStateConfig::new(BootStrap::Preload)
                .load_collection::<ItemDefinitionsHandle>()
                .finally_init_resource::<ItemDatabase>()
            )
            .add_observer(disabled_held_prop_collision)
            .add_observer(enable_dropped_prop_collision);
    }
}

fn disabled_held_prop_collision(
    //add: On<Add, HeldProp>,
    //add: On<Add, HeldBy>,
    add: On<Add<HeldBy>>,
    children_query: Query<&Children>,
    mut collision_layers_query: Query<&CollisionLayers>,
) {
    let rigid_body = add.entity;
    for child in iter::once(rigid_body).chain(children_query.iter_descendants(rigid_body)) {
        let Ok(mut collision_layers) = collision_layers_query.get(child) else {
            continue;
        };
        //collision_layers.filters.remove(CollisionLayer::Player);
    }
}

fn enable_dropped_prop_collision(
    //remove: On<Remove, HeldProp>,
    //remove: On<Remove, HeldBy>,
    remove: On<Remove<HeldBy>>,
    children_query: Query<&Children>,
    mut collision_layers_query: Query<&CollisionLayers>,
) {
    let rigid_body = remove.entity;
    for child in iter::once(rigid_body).chain(children_query.iter_descendants(rigid_body)) {
        let Ok(mut collision_layers) = collision_layers_query.get(child) else {
            continue;
        };
        //collision_layers.filters.add(CollisionLayer::Player);
    }
}
