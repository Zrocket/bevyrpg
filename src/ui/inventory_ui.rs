use bevy::{app::{HierarchyPropagatePlugin, Propagate}, color::palettes::css::{DARK_BLUE, DARK_GRAY, DARK_GREEN, DARK_KHAKI, DARK_RED}, ecs::{lifecycle::HookContext, system::SystemId, world::DeferredWorld}};

use crate::{analyzer_ui::UiActiveSampleIcon, widgets::{anchored::{Anchor, AnchorDirection, AnchorOption, AnchorTarget, DropdownMenu}, floating_window_focus::{FocusDetectShouldClose, FocusParernt}, floating_window_ordering::UiZOrderLayer, floating_windows::floating_window_root, tooltip::{TooltipChild, TooltipParent, TooltipSource}}};

use super::*;

#[derive(Component)]
pub struct DropDownHoverState {
    pub item_icom: bool,
    pub dropdown: bool,
}

impl Default for DropDownHoverState {
    fn default() -> Self {
        Self {
            item_icom: true,
            dropdown: false,
        }
    }
}

#[derive(Component)]
#[relationship_target(relationship = ChildMenu, linked_spawn)]
pub struct ParentMenu(Vec<Entity>);

#[derive(Component)]
#[relationship(relationship_target = ParentMenu)]
pub struct ChildMenu(pub Entity);

#[derive(Component, Reflect)]
#[require(
    Node {
        flex_grow: 1.,
        //flex_direction: FlexDirection::Column,
        display: Display::Grid,
        //grid_auto_flow: GridAutoFlow::Column,
        grid_template_columns: vec![
            GridTrack::auto(),
            GridTrack::auto(),
            GridTrack::auto(),
            GridTrack::auto(),
            GridTrack::auto(),
        ],
        //aspect_ratio: Some(1.0),
        padding: UiRect::all(px(24)),
        row_gap: px(12),
        column_gap: px(12),
        overflow: Overflow { x: OverflowAxis::Hidden, y: OverflowAxis::Hidden },
        ..default()
    },
    BackgroundColor::from(DARK_GRAY),
)]
#[component(on_add = on_inventory_ui_add)]
pub struct UiInventory;

#[derive(Component, Reflect)]
#[require(
    Node {
        height: Val::Px(80.),
        width: Val::Px(80.),
        ..default()
    },
    BackgroundColor::from(DARK_GREEN),
    TooltipSource,
)]
#[component(on_add = on_inventory_item_ui_add)]
pub struct UiInventoryItem;

#[derive(EntityEvent)]
pub struct DisplayInventoryEvent {
    pub entity: Entity,
}

#[derive(Component)]
pub struct RightClickMenuItems(pub Vec<SystemId>);

#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
#[reflect(Component)]
pub struct Owner {
    pub item_owner: Entity,
    pub inv_owner: Entity,
}

#[derive(Component, Debug)]
pub struct InvRef(pub Entity);

fn on_inventory_ui_add(
    mut world: DeferredWorld,
    context: HookContext,
) {
    world.commands()
        .entity(context.entity)
        .observe(transfer_item_observer);
}

fn on_inventory_item_ui_add(
    mut world: DeferredWorld,
    context: HookContext,
) {
    world.commands()
        .entity(context.entity)
        .observe(inventory_tooltip_observer)
        .observe(inventory_tooltip_unhover_observer)
        .observe(inventory_item_drowpdown_observer)
        .observe(on_item_icon_leave)
        .observe(on_item_icon_enter);
}

pub struct InventoryUIPlugin;
impl Plugin for InventoryUIPlugin {
    fn build(&self, app: &mut App) {
       app
           .add_plugins(HierarchyPropagatePlugin::<Owner, (), ChildMenu>::new(Update))
           .register_type::<Owner>()
           .add_systems(Update,
               (
                   sync_inventory_ui,
                   //react_on_inventory_removal,
                   despawn_item_dropdown_observer,
               ));
    }
}

pub fn display_inventory_event_observer(
    trigger: On<DisplayInventoryEvent>,
    mut commands: Commands,
    name_query: Query<&Name>,
    item_query: Query<&ItemDetails>,
    inventory: Query<&Inventory>,
    //menu_state: Res<State<UiState>>,
    //mut menu_state_setter: ResMut<NextState<UiState>>,
) {
    trace!("OBSERVER: display_inventory_event_observer");

    //if *menu_state == UiState::Inventory {
    //    return;
    //}

    //menu_state_setter.set(UiState::Inventory);

    let Ok(name) = name_query.get(trigger.entity) else {
        return;
    };
    let mut item_vec = vec![];

    if let Ok(inventory_handle) = inventory.get(trigger.entity) {
        for item in inventory_handle.iter() {
            if let Ok(item_name) = item_query.get(item) {
                trace!("Pushing item: {:?}, item_name: {:?}, to item_vec", item, item_name.name);
                item_vec.push((item_name.clone(), item.clone(), trigger.entity.clone()));
            }
        }
    }

    //let item_vec = collect_inventory_items(trigger.entity, &inventory, &item_query);
    
    commands.spawn((
        DespawnOnExit(UiState::Inventory),
        floating_window_root(
            format!("{} Inventory", name),
        (
            UiInventory,
            Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
                for (item, entity, inv) in item_vec {
                    parent.spawn((
                            UiInventoryItem,
                            Text(item.name),
                            Owner { item_owner: entity, inv_owner: inv },
                            Propagate( Owner { item_owner: entity, inv_owner: inv }),
                        ));
                }
            })),
            InvRef(trigger.entity),
        ),
        ),
    ));
}

fn collect_inventory_items(
    inv_entity: Entity,
    inv_query: &Query<&Inventory>,
    item_query: &Query<&ItemDetails>,
) -> Vec<(ItemDetails, Entity)> {
    let Ok(inventory_handle) = inv_query.get(inv_entity) else {
        return vec![];
    };

    inventory_handle.iter()
        .filter_map(|item| item_query.get(item).ok().map(|details| (details.clone(), item)))
        .collect()
}

fn sync_inventory_ui(
    mut removed: RemovedComponents<Inventory>,
    changed_inventories: Query<Entity, Changed<Inventory>>,
    ui_windows: Query<(Entity, &InvRef, Option<&Children>), Without<UiActiveSampleIcon>>,
    item_query: Query<&ItemDetails>,
    inv_query: Query<&Inventory>,
    mut commands: Commands,
) {
    removed.read().for_each(|removed_entity| {
        for (ui_entity, invref, children) in ui_windows.iter() {
            if invref.0 != removed_entity {
                continue;
            }
            if let Some(children) = children {
                for child in children.iter() {
                    commands.entity(child).despawn();
                }
            }
        }
    });
    for inv_entity in changed_inventories.iter() {
        for (ui_entity, invref, children) in ui_windows.iter() {
            if invref.0 != inv_entity {
                continue;
            }
            if let Some(children) = children {
                for child in children.iter() {
                    commands.entity(child).despawn();
                }
            }

            let items = collect_inventory_items(inv_entity, &inv_query, &item_query);

            for (details, item_entity) in items {
                let child = commands.spawn((
                        UiInventoryItem,
                        Text(details.name),
                        Owner { item_owner: item_entity, inv_owner: inv_entity },
                )).id();
                commands.entity(ui_entity).add_child(child);
            }
        }
    }
}

fn transfer_item_observer(
    //trigger: On<Pointer<DragDrop>>,
    trigger: On<PointerDragDrop>,
    mut commands: Commands,
    owner_query: Query<&Owner>,
    invref_query: Query<&InvRef>,
    childof_query: Query<&ChildOf>,
) {
    trace!("OBSERVER: transfer_item_observer");
    if trigger.event().button == PointerButton::Secondary {
        return;
    }
    let Ok(invref) = invref_query.get(trigger.entity) else {
        error!("transfer_item_observer: Failed to query InvRef for {}", trigger.entity);
        return;
    };
    let Ok(item) = owner_query.get(trigger.dropped) else {
        error!("transfer_item_observer: Failed to query Owner to {}", trigger.dropped);
        return;
    };
    let Ok(_childof) = childof_query.get(trigger.dropped) else {
        error!("transfer_item_observer: Failedd to query ChildOf for {}", trigger.dropped);
        return;
    };

    trace!("Removing item: {:?}, from inventory: {:?}", item.item_owner, item.inv_owner);
    commands.entity(item.inv_owner).trigger(|entity| RemoveFromInventoryEvent { entity, item: item.item_owner });
    trace!("Adding item: {:?}, to inventory: {:?}", item.item_owner, invref.0);
    commands.entity(invref.0).trigger(|entity| AddToInventoryEvent { entity, item: item.item_owner });
}

fn inventory_tooltip_observer(
    //trigger: On<Pointer<Over>>,
    trigger: On<PointerOver>,
    mut commands: Commands,
    item_query: Query<&ItemDetails>,
    owner_query: Query<&Owner>,
) {
    trace!("OBSERVER: inventory_tooltip_observer");
    let Ok(owner) = owner_query.get(trigger.entity) else {
        error!("inventory_tooltip_observer: Failed to query Owner for {}", trigger.entity);
        return;
    };
    let Ok(item) = item_query.get(owner.item_owner) else {
        error!("inventory_tooltip_observer: Failed to query ItemDetails for {}", owner.item_owner);
        return;
    };

    //if let Ok(owner) = owner_query.get(trigger.entity)
    //&& let Ok(item) = item_query.get(owner.item_owner) {
    commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(100.),
                height: Val::Px(100.),
                ..default()
            },
            Text::new(item.description.0.to_string()),
            BackgroundColor::from(DARK_RED),
            AnchorTarget::Cursor,
            UiZOrderLayer::Tooltip,
            FocusParernt(trigger.entity),
            Propagate(Pickable {
                should_block_lower: false,
                is_hoverable: false,
            }),
            Pickable {
                should_block_lower: false,
                is_hoverable: false,
            },
            TooltipChild(trigger.entity),
    ));
    //}
}

fn inventory_tooltip_unhover_observer(
    //trigger: On<Pointer<Out>>,
    trigger: On<PointerOut>,
    mut commands: Commands
) {
    trace!("OBSERVER: inventory_tooltip_unhover_observer");
    commands.entity(trigger.entity).despawn_related::<TooltipParent>();
}

fn inventory_item_drowpdown_observer(
    //trigger: On<Pointer<Click>>,
    trigger: On<PointerClick>,
    mut commands: Commands,
    dropdown_query: Query<Entity, With<DropdownMenu>>,
) {
    trace!("OBSERVER: inventory_item_drowpdown_observer");
    commands.entity(trigger.entity).insert(DropDownHoverState::default());
    for entity in dropdown_query.iter() {
        commands.entity(entity).despawn();
    }
    if trigger.event().button == PointerButton::Secondary {
        commands.spawn((
                ChildMenu(trigger.entity),
                DropdownMenu,
                Node {
                    position_type: PositionType::Absolute,
                    flex_direction: FlexDirection::Column,
                    width: Val::Px(100.),
                    height: Val::Px(100.),
                    ..default()
                },
                UiZOrderLayer::Dropdown,
                AnchorTarget::Entity(trigger.entity),
                FocusParernt(trigger.entity),
                FocusDetectShouldClose,
                BackgroundColor::from(DARK_BLUE),
                AnchorOption {
                    anchor: AnchorDirection {
                        x: Anchor::Middle,
                        y: Anchor::Start,
                    },
                    target_anchor: AnchorDirection {
                        x: Anchor::Middle,
                        y: Anchor::End,
                    },
                    ..default()
                },
                Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
                    parent.spawn((
                            Node {
                                ..default()
                            },
                            Text::new("Drop"),
                            BackgroundColor::from(DARK_KHAKI),
                    ))
                    //.observe(drop_item_button_observer);
                    .observe(drop_item_button_observer2);
                    parent.spawn((
                            Node {
                                ..default()
                            },
                            Text::new("Use"),
                            BackgroundColor::from(DARK_KHAKI),
                    ))
                    .observe(use_item_button_observer);
                }))
            ))
            .observe(on_dropdown_menu_enter)
            .observe(on_dropdown_menu_leave);
    }
}

fn despawn_item_dropdown_observer(
    mut commands: Commands,
    dropdown_state_query: Query<&DropDownHoverState>,
    dropdown_query: Query<Entity, With<DropdownMenu>>,
) {
    let Ok(dropdown_state) = dropdown_state_query.single() else {
        trace!("despawn_item_dropdown_observer: Failed to query DropDownHoverState");
        return;
    };
    if let Ok(dropdown) = dropdown_query.single()
    && !dropdown_state.item_icom && !dropdown_state.dropdown {
        commands.entity(dropdown).despawn();
    }
}

fn on_item_icon_leave(
    //trigger: On<Pointer<Leave>>,
    trigger: On<PointerLeave>,
    mut dropdown_state_query: Query<&mut DropDownHoverState>,
) {
    let Ok(mut dropdown_state) = dropdown_state_query.single_mut() else {
        error!("on_item_icon_leave: Failed to query DropDownHoverState");
        return;
    };
    dropdown_state.item_icom = false;
}

fn on_item_icon_enter(
    //trigger: On<Pointer<Enter>>,
    trigger: On<PointerEnter>,
    mut dropdown_state_query: Query<&mut DropDownHoverState>,
) {
    let Ok(mut dropdown_state) = dropdown_state_query.single_mut() else {
        error!("on_item_icon_enter: Failed to query DropDownHoverState");
        return;
    };
    dropdown_state.item_icom = true;
}

fn on_dropdown_menu_leave(
    //trigger: On<Pointer<Leave>>,
    trigger: On<PointerLeave>,
    mut dropdown_state_query: Query<&mut DropDownHoverState>,
) {
    let Ok(mut dropdown_state) = dropdown_state_query.single_mut() else {
        error!("on_dropdown_menu_leave: Failed to query DropDownHoverState");
        return;
    };
    dropdown_state.dropdown = false;
}

fn on_dropdown_menu_enter(
    //trigger: On<Pointer<Enter>>,
    trigger: On<PointerEnter>,
    mut dropdown_state_query: Query<&mut DropDownHoverState>,
) {
    let Ok(mut dropdown_state) = dropdown_state_query.single_mut() else {
        error!("on_dropdown_menu_enter: Failed to query DropDownHoverState");
        return;
    };
    dropdown_state.dropdown = true;
}

/*#[allow(clippy::complexity)]
fn drop_item_button_observer(
    trigger: On<Pointer<Click>>,
    mut commands: Commands,
    parent_query: Query<&ChildOf>,
    childmenu_query:  Query<&ChildMenu>,
    owner_query: Query<&Owner>,
    inv_query: Query<Entity, With<Inventory>>,
    transform_query: Query<&Transform>,
    shelf_query: Query<&Shelf<Transform>>,
    mut visibility_query: Query<&mut Visibility>,
    mesh_query: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    trace!("OBSERVER: drop_item_button_observer");
    let Ok(parent) = parent_query.get(trigger.entity) else {
        error!("drop_item_button_observer: Failed to query ChildOf for button {}", trigger.entity);
        return;
    };
    let Ok(owner) = owner_query.get(parent.0) else {
        error!("drop_item_button_observer: Failed to query Owner for {}", parent.0);
        return;
    };
    let Ok(actor) = inv_query.get(owner.inv_owner) else {
        error!("drop_item_button_observer: Failed to query Entity With<Inventory> for {}", owner.inv_owner);
        return;
    };
    let Ok(actor_transform) = transform_query.get(owner.inv_owner) else {
        error!("drop_item_button_observer: Failed to query Transform for {}", owner.inv_owner);
        return;
    };
    let Ok(_childmenu) = childmenu_query.get(parent.0) else {
        error!("drop_item_button_observer: Failed to query ChildMenu for {}", parent.0);
        return;
    };
    let Ok(item_parent) = parent_query.get(owner.item_owner) else {
        error!("drop_item_button_observer: Faileid to query ChildOf for {}", owner.item_owner);
        return;
    };
    let Ok(parent_shelf) = shelf_query.get(item_parent.0) else {
        error!("drop_item_button_observer: Failed to query Shelf<Transform> for {}", item_parent.0);
        return;
    };
    let Ok(mut parent_visibility) = visibility_query.get_mut(item_parent.0) else {
        error!("drop_item_button_observer: Failed to query Visibility for {}", item_parent.0);
        return;
    };
    let Ok(item_shelf) = shelf_query.get(owner.item_owner) else {
        error!("drop_item_button_observer: Failed to query Shelf<Transform> for {}", owner.item_owner);
        return;
    };

    *parent_visibility = Visibility::Visible;
    let mut parent_transform = *parent_shelf.0;
    parent_transform.translation = actor_transform.translation;
    commands.entity(item_parent.0)
        .insert(parent_transform);
    commands.entity(owner.item_owner)
        .insert(*item_shelf.0);
    commands.entity(owner.item_owner)
        .insert(BlenderProp);
    commands.entity(actor).trigger(|entity| RemoveFromInventoryEvent { entity, item: owner.item_owner});
}*/

#[allow(clippy::complexity)]
fn drop_item_button_observer2(
    //trigger: On<Pointer<Click>>,
    trigger: On<PointerClick>,
    mut commands: Commands,
    parent_query: Query<&ChildOf>,
    childmenu_query:  Query<&ChildMenu>,
    owner_query: Query<&Owner>,
    inv_query: Query<Entity, With<Inventory>>,
    transform_query: Query<&GlobalTransform>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mesh_query: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    item_details_query: Query<&ItemDetails>,
) {
    trace!("OBSERVER: drop_item_button_observer");
    let Ok(button_parent) = parent_query.get(trigger.entity) else {
        error!("drop_item_button_observer: Failed to query ChildOf for button {}", trigger.entity);
        return;
    };
    let Ok(owner) = owner_query.get(button_parent.0) else {
        error!("drop_item_button_observer: Failed to query Owner for {}", button_parent.0);
        return;
    };
    let Ok(actor) = inv_query.get(owner.inv_owner) else {
        error!("drop_item_button_observer: Failed to query Entity With<Inventory> for {}", owner.inv_owner);
        return;
    };
    let Ok(actor_transform) = transform_query.get(owner.inv_owner) else {
        error!("drop_item_button_observer: Failed to query Transform for {}", owner.inv_owner);
        return;
    };
    let Ok(_childmenu) = childmenu_query.get(button_parent.0) else {
        error!("drop_item_button_observer: Failed to query ChildMenu for {}", button_parent.0);
        return;
    };
    let Ok(item_details) = item_details_query.get(owner.item_owner) else {
        error!("drop_item_button_observer: Failed to query ItemDetails for {}", owner.item_owner);
        return;
    };

    let mut mesh: Handle<Mesh>;
    let mut material: Handle<StandardMaterial>;

    if let Ok((mesh_handle, material_handle)) = mesh_query.get(owner.item_owner) {
        mesh = mesh_handle.0.clone();
        material = material_handle.0.clone();
    } else {
        mesh = meshes.add(Capsule3d::new(0.1, 0.1));
        material = materials.add(Color::WHITE);
    }
    
    let parent_object = commands.spawn((
            Transform::from_translation(actor_transform.translation()),
            Name::new(item_details.name.clone()),
            Visibility::Visible,
    )).id();

    let child_object = commands.spawn((
            Name::new(item_details.name.clone()),
            ColliderConstructor::ConvexHullFromMesh,
            RigidBody::Dynamic,
            Mesh3d(mesh),
            MeshMaterial3d(material),
            item_details.clone(),
            MiscItem,
    )).id();

    commands.entity(parent_object).add_child(child_object);

    commands.entity(actor).trigger(|entity| RemoveFromInventoryEvent { entity, item: owner.item_owner});
}

fn use_item_button_observer(
    //trigger: On<Pointer<Click>>,
    trigger: On<PointerClick>,
    mut commands: Commands,
    parent_query: Query<&ChildOf>,
    owner_query: Query<&Owner>,
    inv_query: Query<Entity, With<Inventory>>,
) {
    trace!("OBSERVER: use_item_button_observer");
    let Ok(parent) = parent_query.get(trigger.entity) else {
        error!("use_item_button_observer: Failed to query ChildOf for {}", trigger.entity);
        return;
    };
    let Ok(owner) = owner_query.get(parent.0) else {
        error!("use_item_button_observer: Failed to query Owner for {}", parent.0);
        return;
    };
    let Ok(actor) = inv_query.get(owner.inv_owner) else {
        error!("use_item_button_observer: Failed to query Entity for {}", owner.inv_owner);
        return;
    };

    //if let Ok(parent) = parent_query.get(trigger.entity)
    //&& let Ok(owner) = owner_query.get(parent.0)
    //&& let Ok(actor) = inv_query.get(owner.inv_owner) {
    commands.entity(owner.item_owner).trigger(|entity| UseEvent { entity, actor });
    //}
}
