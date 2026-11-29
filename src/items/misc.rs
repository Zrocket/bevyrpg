use avian_pickup::{input::{AvianPickupAction, AvianPickupInput}, /*prop::HeldProp*/};
use avian3d::{collision::collider::Collider, dynamics::rigid_body::RigidBody, prelude::{RigidBodyDisabled, CollisionLayers, LayerMask}};
use bevy::{camera::visibility, color::palettes::css::CRIMSON, ecs::{lifecycle::HookContext, world::DeferredWorld}, prelude::*};

use crate::{AddToInventoryEvent, InspectEvent, Interactable, InteractionEvent, ItemDetails, PickupEvent, Shelf, UiInspect, widgets};

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
#[component(on_add = on_misc_add)]
#[require(
    Interactable,
    CollisionLayers::new(crate::CollisionLayer::Prop, LayerMask::ALL),
    Name::new("ElevatorCurve"),
)]
#[type_path("api")]
pub struct MiscItem;

fn on_misc_add(
    mut world: DeferredWorld,
    context: HookContext,
) {
    trace!("HOOK: on_misc_add");
    world.commands()
        .entity(context.entity)
        //.observe(misc_interaction_observer)
        .observe(misc_interaction_observer2)
        .observe(misc_pickup_observer)
        .observe(misc_inspection_observer);
}

pub struct MiscItemPlugin;

impl Plugin for MiscItemPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<MiscItem>();
    }
}

fn misc_interaction_observer(
    trigger: On<InteractionEvent>,
    mut commands: Commands,
    parent_query: Query<&ChildOf>,
    transform_query: Query<&Transform>,
    mut visibility_query: Query<&mut Visibility>,
    //_held_prop_query: Query<&HeldProp>,
) {
    trace!("OBSERVER: misc_interaction_observer");
    let actor = trigger.event().actor;
    let Ok(parent) = parent_query.get(trigger.event().entity) else {
        error!("misc_interaction_observer: Failed to query ChildOf for {}", trigger.entity);
        return;
    };
    let Ok(parent_transform) = transform_query.get(parent.0) else {
        error!("misc_interaction_observer: Failed to query Transform for {}", parent.0);
        return;
    };
    let Ok(mut parent_visibility) = visibility_query.get_mut(parent.0) else {
        error!("misc_interaction_observer: Failed to query Visibility for {}", parent.0);
        return;
    };
    let Ok(item_transform) = transform_query.get(trigger.event().entity) else {
        error!("misc_interaction_observer: Failed to query Transform for {}", trigger.entity);
        return;
    };

    *parent_visibility = Visibility::Hidden;
    commands.entity(parent.0).insert(Shelf(Box::new(parent_transform.clone())));
    commands.entity(trigger.event().entity).insert(Shelf(Box::new(item_transform.clone())));
    commands.entity(parent.0).remove::<GlobalTransform>();
    commands.entity(parent.0).remove::<Transform>();
    commands.entity(trigger.event().entity).remove::<GlobalTransform>();
    commands.entity(trigger.event().entity).remove::<Transform>();
    commands.entity(trigger.event().entity).remove::<Collider>();
    commands.entity(actor).trigger(|entity| AddToInventoryEvent { entity, item: trigger.event().entity });
}

fn misc_interaction_observer2(
    trigger: On<InteractionEvent>,
    mut commands: Commands,
    parent_query: Query<&ChildOf>,
    transform_query: Query<&Transform>,
    mut visibility_query: Query<&mut Visibility>,
    item_details_query: Query<&ItemDetails>,
    //_held_prop_query: Query<&HeldProp>,
    mesh_query: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
) {
    trace!("OBSERVER: misc_interaction_observer");

    let actor = trigger.event().actor;
    let Ok(parent_object) = parent_query.get(trigger.event().entity) else {
        error!("misc_interaction_observer: Failed to query ChildOf for {}", trigger.entity);
        return;
    };
    let Ok(item_details) = item_details_query.get(trigger.event().entity) else {
        error!("misc_interaction_observer: Failed to query ItemDetails for {}", trigger.entity);
        return;
    };
    let Ok((mesh_handle, material_handle)) = mesh_query.get(trigger.entity) else {
        return;
    };

    let new_item = commands.spawn((
            item_details.clone(),
            mesh_handle.clone(),
            material_handle.clone(),
            Visibility::Hidden,
    )).id();

    commands.entity(actor).trigger(|entity| AddToInventoryEvent { entity, item: new_item});
    commands.entity(parent_object.0).despawn();
}

pub(crate) fn misc_pickup_observer(
    trigger: On<PickupEvent>,
    mut commands: Commands,
    mut avian_pickup_input_writer: MessageWriter<AvianPickupInput>,
    //_held_prop_query: Query<&HeldProp>,
) {
    trace!("OBSERVER: misc_pickup_observer");
    let actor = trigger.event().actor;
    commands.entity(trigger.event().entity).remove::<RigidBodyDisabled>();
    avian_pickup_input_writer.write(AvianPickupInput { actor, action: AvianPickupAction::Pull });
}

pub(crate) fn misc_inspection_observer(
    trigger: On<InspectEvent>,
    name_query: Query<&ItemDetails>,
    mut commands: Commands,
) {
    trace!("OBSERVER: misc_inspection_observer");
    if let Ok(name) = name_query.get(trigger.entity) {
        commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(5.),
                    height: Val::Percent(5.),
                    left: Val::Percent(55.),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_self: AlignSelf::Center,
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                BackgroundColor(CRIMSON.into()),
                UiInspect,
                children![
                    widgets::label(name.name.clone()),
                ]
        ));
    } else {
        error!("misc_inspection_observer: Failed to query ItemDetails for {}", trigger.entity);
    }
}
