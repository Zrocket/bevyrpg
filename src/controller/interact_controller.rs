use crate::player::Player;
use crate::{GameState, InspectEvent, Interact2Action, InteractAction, InteractionEvent, PickupEvent, PlayerCamera, PlayerFlashlight, UnInspectMessage};
use avian_pickup::interaction::HeldBy;
use avian3d::prelude::*;
use avian_pickup::{
    input::AvianPickupInput,
    //prop::HeldProp,
};
use bevy::prelude::*;
use bevy_enhanced_input::prelude::{Fire};

pub struct InteractControllerPlugin;
impl Plugin for InteractControllerPlugin {
    fn build(&self, app: &mut App) {
       app
           .add_observer(manage_interact)
           .add_observer(manage_interact2)
           .add_systems(Update,
               (
                   manage_inspect.run_if(in_state(GameState::Gameplay)),
                   player_raycast.run_if(in_state(GameState::Gameplay)),
                   )
            );
    }
}

#[derive(Debug, Component, Reflect)]
#[reflect(Component)]
pub struct RayHit(pub Option<Entity>);

#[allow(clippy::type_complexity)]
pub fn player_raycast(
    //camera_query: Query<(&Camera, &GlobalTransform), (Without<HeldProp>, With<PlayerCamera>)>,
    camera_query: Query<(&Camera, &GlobalTransform), (Without<HeldBy>, With<PlayerCamera>)>,
    window_query: Query<&Window>,
    ray_caster: SpatialQuery,
    mut player_query: Query<(Entity, &mut RayHit), With<Player>>,
    mut flashlight_query: Query<Entity, With<PlayerFlashlight>>,
) {
    trace!("SYSTEM: player_raycast");
    let Ok((player, mut ray_hit)) = player_query.single_mut() else {
        error!("player_raycast: Failed to query player Entity and RayHit");
        return;
    };
    let Ok(flashlight) = flashlight_query.single_mut() else {
        error!("player_raycast: Failed to query playerflashlight Entity");
        return;
    };
    let Ok(window) = window_query.single() else {
        error!("player_raycast: Failed to query Window");
        return;
    };

    for (camera, global_transform) in camera_query.iter() {
        let center_window = camera.viewport_to_world(global_transform, Vec2 { y: (window.resolution.height() / 2.), x: (window.resolution.width() / 2.)}).unwrap();
        let camera_position = global_transform.translation();
        let camera_direction = global_transform.forward();
        if let Some(ray_data) = ray_caster.cast_ray(
            center_window.origin,
            center_window.direction,
            5.0,
            true,
            &SpatialQueryFilter::default().with_excluded_entities([player, flashlight]),
        ) {
            let _ray_hit_point = camera_position + camera_direction * ray_data.distance;
            ray_hit.0 = Some(ray_data.entity);
        } else {
            ray_hit.0 = None;
        }
    }
}

fn manage_interact(
    _trigger: On<Fire<InteractAction>>,
    mut commands: Commands,
    player: Query<(Entity, &RayHit), With<Player>>,
    mut avian_pickup_input_writer: MessageWriter<AvianPickupInput>,
    //held_prop_query: Query<&HeldProp>,
    held_prop_query: Query<&HeldBy>,
) {
    trace!("SYSTEM: manage_interact");
    if let Ok((player, ray_hit)) = player.single() {
        if let Ok(_held_prop) = held_prop_query.single() {
            avian_pickup_input_writer.write(
                AvianPickupInput { actor: player, action: avian_pickup::input::AvianPickupAction::Drop }
            );
            return
        }
        if let Some(entity) = ray_hit.0 {
            commands.entity(entity).trigger(|entity| InteractionEvent { entity, actor: player });
        }
    } else {
        trace!("manage_interact: Failed to query player Entity and RayHit");
    }
}

fn manage_interact2(
    _trigger: On<Fire<Interact2Action>>,
    mut commands: Commands,
    player: Query<(Entity, &RayHit), With<Player>>,
    mut avian_pickup_input_writer: MessageWriter<AvianPickupInput>,
    //held_prop_query: Query<&HeldProp>,
    held_prop_query: Query<&HeldBy>,
) {
    trace!("SYSTEM: manage_interact2");
    if let Ok((player, ray_hit)) = player.single() {
        if let Ok(_held_prop) = held_prop_query.single() {
            avian_pickup_input_writer.write(
                AvianPickupInput { actor: player, action: avian_pickup::input::AvianPickupAction::Drop }
            );
            return
        }
        if let Some(entity) = ray_hit.0 {
            commands.entity(entity).trigger(|entity| PickupEvent { entity, actor: player });
        }
    } else {
        trace!("manage_interact2: Failed to query player Entity and RayHit");
    }
}

pub fn manage_inspect(
    mut commands: Commands,
    player: Query<(Entity, &RayHit), With<Player>>,
    //held_prop_query: Query<&HeldProp>,
    held_prop_query: Query<&HeldBy>,
    mut uninspect_message_writer: MessageWriter<UnInspectMessage>,
) {
    trace!("SYSTEM: manage_inspect");
    uninspect_message_writer.write(UnInspectMessage);
    if let Ok(_held_prop) = held_prop_query.single() {
        return;
    }
    if let Ok((player, ray_hit)) = player.single() && let Some(entity) = ray_hit.0 {
        commands.entity(entity).trigger(|entity| InspectEvent { entity, actor: player });
    } else {
        trace!("manage_inspect: Failed to query player Entity and RayHit");
    }
}
