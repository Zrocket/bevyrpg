use bevy::{camera::visibility, ecs::{lifecycle::HookContext, world::DeferredWorld}, input::common_conditions::input_just_pressed, light::light_consts::lumens::VERY_LARGE_CINEMA_LIGHT, prelude::*};

#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(on_add = on_light_flicker_add)]
pub struct LightFlicker {
    freq: f32,
}

fn on_light_flicker_add(
    mut world: DeferredWorld,
    context: HookContext,
) {
    world.commands()
        .entity(context.entity);
}

pub struct CeilingLightPlugin;
impl Plugin for CeilingLightPlugin {
    fn build(&self, app: &mut App) {
        app
            .register_type::<LightFlicker>()
            .add_systems(Update, toggle_light.run_if(input_just_pressed(KeyCode::KeyX)));
    }
}

fn toggle_light(
    mut commands: Commands,
    mut light_query: Query<(Entity, Option<&mut PointLight>, &mut Visibility), With<LightFlicker>>,
    key: Res<ButtonInput<KeyCode>>,
) {
    if let Ok((light_entity, Some(mut point_light), mut visibility)) = light_query.single_mut() {
        if point_light.intensity == 0. {
            point_light.intensity = VERY_LARGE_CINEMA_LIGHT;
            *visibility = Visibility::Visible;
        } else {
            point_light.intensity = 0.;
            *visibility = Visibility::Hidden;
        }
    } else {
        error!("toggle_light: Failed to query Entity and PointLight for LightFlicker");
    }
}
