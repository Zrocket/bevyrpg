use avian3d::spatial_query::SpatialQuery;
use bevy::{ecs::{lifecycle::HookContext, world::DeferredWorld}, prelude::*};

#[derive(Component)]
#[require(
    Name::new("Hacking"),
    crate::RoverAttachment,
)]
#[component(on_add = on_hacking_add)]
pub struct HackingAttachment;

fn on_hacking_add(
    mut world: DeferredWorld,
    context: HookContext,
) {
    world.commands()
        .entity(context.entity)
        .observe(use_hacking_observer);
}

#[derive(EntityEvent)]
pub struct HackingEvent{ pub entity: Entity }

pub struct HackingAttachmentPlugin;
impl Plugin for HackingAttachmentPlugin {
    fn build(&self, app: &mut App) {
       app;
    }
}

fn use_hacking_observer(
    _trigger: On<crate::UseRoverAttachmentEvent>,
    mut commands: Commands,
    rover_query: Query<Entity, With<crate::Rover>>,
    transform_query: Query<&GlobalTransform, With<crate::RoverCamera>>,
    ray_caster: SpatialQuery,
) {
    let Ok(rover_entity) = rover_query.single() else {
        error!("use_hacking_observer: Failed to query Entity for Rover");
        return;
    };
    let Ok(camera_transform) = transform_query.single() else {
        error!("use_hacking_observer: Failed to query GlobalTransform for RoverCamera");
        return;
    };

    let camera_position = camera_transform.translation();
    let direction = camera_transform.forward().normalize();
    if let Some(ray_data) = ray_caster.cast_ray(
        camera_position,
        Dir3::new_unchecked(direction),
        500.0,
        true,
        &avian3d::spatial_query::SpatialQueryFilter::default().with_excluded_entities([rover_entity])
    ) {
        commands.entity(ray_data.entity).trigger(|entity| HackingEvent { entity });
    }
}
