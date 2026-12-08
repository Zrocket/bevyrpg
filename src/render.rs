use std::{f32::consts::PI, time::Duration};

use bevy::{ecs::{lifecycle::HookContext, world::DeferredWorld}, image::CompressedImageFormats, light::{Skybox, light_consts::lux::{FULL_DAYLIGHT, MOONLESS_NIGHT}}, prelude::*, render::render_resource::TextureViewDescriptor};
use avian3d::{collision::collider::Collider};

use crate::{GameState, Player, PlayerCamera, PlayerController};

pub const RESOLUTION_HEIGHT: u32 = 720;
pub const RESOLUTION_WIDTH: u32 = 1280;

/// The state of the player camera
///
/// CameraState::Player -> camrea follows the player entity
/// CameraState::Independent -> camera is moving indipendently of the player entity
///
/// Usefull for more cinematic camera control
#[derive(Clone, Hash, Debug, Eq, PartialEq, Default, States)]
pub enum CameraState {
    #[default]
    Player,
    Independent,
}

#[derive(Resource)]
struct Cubemap {
    is_loaded: bool,
    index: usize,
    image_handle: Handle<Image>,
}

#[derive(Component)]
pub struct CameraConfig {
    pub height_offset: f32,
}

#[derive(Component)]
#[component(
    on_add = on_camera_interpolation_add,
    //on_remove = on_camera_interpolation_remove
)]
pub struct CameraInterpolation {
    pub duration: Duration,
    pub start_time: Duration,
    //pub start_pos: Transform,
    //pub desired_pos: Transform,
}

#[derive(Component)]
#[component(
    on_add = on_camera_interpolation_add,
    //on_remove = on_camera_interpolation_remove
)]
pub struct CameraInterpolation2 {
    pub duration: Duration,
    pub start_time: Duration,
    pub start_pos: Transform,
    pub desired_pos: Transform,
}

fn on_camera_interpolation_add(
    mut world: DeferredWorld,
    _context: HookContext,
) {
    let mut camera_state = world.resource_mut::<NextState<CameraState>>();
    camera_state.set(CameraState::Independent);
}

fn on_camera_interpolation_remove(
    mut world: DeferredWorld,
    _context: HookContext,
) {
    let mut camera_state = world.resource_mut::<NextState<CameraState>>();
    camera_state.set(CameraState::Player);
}


#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct CameraTarget;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct RenderPlayer {
    pub logical_entity: Entity,
}

pub struct GameRenderPlugin;
impl Plugin for GameRenderPlugin {
    fn build(&self, app: &mut App) {
        info!("GameRenderPlugin build");
        app
            .register_type::<RenderPlayer>()
            .register_type::<CameraTarget>()
            .add_systems(
            Update,
                //player_controller_render.run_if(in_state(GameState::Gameplay)),
                player_controller_render.run_if(in_state(CameraState::Player)
            ))
            .add_systems(Update, interpolate_camera.run_if(in_state(CameraState::Independent)))
            .add_systems(Update, interpolate_camera_2.run_if(in_state(CameraState::Independent)))
            .add_systems(Update, (setup_skybox, cubemap_loaded.after(setup_skybox).run_if(resource_exists::<Cubemap>)));
    }
}

fn setup_skybox(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    camera_query: Query<Entity, With<PlayerCamera>>,
    mut flag: Local<bool>,
) {
    if *flag == true {
        return;
    }
    if let Ok(entity) = camera_query.single() {
        commands.spawn((
                DirectionalLight {
                    illuminance: 32000.0,
                    shadow_maps_enabled: true,
                    //contact_shadows_enabled: true,
                    ..default()
                },
                //Transform::from_xyz(0.0, 20.0, 0.0).with_rotation(Quat::from_rotation_x(-PI / 4.)),
        ));

        //let skybox_handle = asset_server.load("cubemap.png");
        let skybox_handle = asset_server.load("Ryfjallet_cubemap.png");

        /*commands.insert_resource(GlobalAmbientLight {
            color: Color::WHITE,
            //brightness: FULL_DAYLIGHT,
            brightness: MOONLESS_NIGHT,
            //brightness: DARK_OVERCAST_DAY,
            ..default()
        });*/

        commands.entity(entity).insert(Skybox {
            image: Some(skybox_handle.clone()),
            brightness: 1000.0,
            ..default()
        });

        commands.insert_resource(Cubemap {
            is_loaded: false,
            index: 0,
            image_handle: skybox_handle,
        });

        *flag = true;
    }
}

fn cubemap_loaded(
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut cubemap: ResMut<Cubemap>,
    mut skyboxes: Query<&mut Skybox>,
) {
    if !cubemap.is_loaded && asset_server.load_state(&cubemap.image_handle).is_loaded() {
        let mut image = images.get_mut(&cubemap.image_handle).unwrap();
        // NOTE: PNGs do not have any metadata that could indicate they contain a cubemap texture,
        // so they appear as one texture. The following code reconfigurers the texture aas
        // necessary.
        if image.texture_descriptor.array_layer_count() == 1 {
            let layers = image.height() / image.width();
            image
                .reinterpret_stacked_2d_as_array(layers)
                .expect("asset should be 2d texture and height will always be evenly divisible with the given layers");
            image.texture_view_descriptor = Some(TextureViewDescriptor {
                dimension: Some(bevy::render::render_resource::TextureViewDimension::Cube),
                ..default()
            });
        }

        for mut skybox in &mut skyboxes {
            skybox.image = Some(cubemap.image_handle.clone());
        }

        cubemap.is_loaded = true;
    }
}

pub fn player_controller_render(
    //mut render_query: Query<(&mut Transform, &RenderPlayer), With<RenderPlayer>>,
    mut render_query: Query<(&mut Transform, &RenderPlayer)>,
    logical_query: Query<
        (&Transform, &Collider, &PlayerController, &CameraConfig),
        Without<RenderPlayer>,
    >,
) {
    trace!("SYSTEM: player_controller_render");

    for (mut render_transform, render_player) in render_query.iter_mut() {
        if let Ok((logical_transform, collider, controller, camera_config)) =
            logical_query.get(render_player.logical_entity)
        {
            let collider_offset = collider_y_offset(collider);
            let camera_offset = Vec3::Y * camera_config.height_offset;
            render_transform.translation =
                logical_transform.translation + collider_offset + camera_offset;
            render_transform.rotation =
                Quat::from_euler(EulerRot::YXZ, controller.yaw, controller.pitch, 0.0);
        } else {
            error!("player_controller_render: Failed to query renderplayer Transform, Collider, PlayerController and CameraConfig");
        }
    }
}

/// Returns the offset that puts a point at the center of the player transform to the bottom of the collider.
/// Needed for when we want to originate something at the foot of the player.
fn collider_y_offset(collider: &Collider) -> Vec3 {
    trace!("SYSTEM: collider_y_offset");
    let collider = collider.shape();
    Vec3::Y
        * if let Some(cylinder) = collider.as_cylinder() {
            cylinder.half_height
        } else if let Some(capsule) = collider.as_capsule() {
            capsule.half_height() + capsule.radius
        } else {
            panic!("Controller must use a cylinder or capsule collider")
        }
}

fn interpolate_camera(
    mut commands: Commands,
    time: Res<Time>,
    mut camera_query: Query<(Entity, &CameraInterpolation, &mut Transform, &mut RenderPlayer)>,
    logical_query: Query<
        (&Transform, &Collider, &PlayerController, &CameraConfig),
        Without<RenderPlayer>,
    >,
    mut camera_state: ResMut<NextState<CameraState>>,
) {
    for (
        camera_entity,
        camera_interp,
        mut camera_transform,
        render_player,
    ) in camera_query.iter_mut() {
        if let Ok((logical_transform, logical_collider, logical_controller, logical_camera_config)) = logical_query.get(render_player.logical_entity) {

            if camera_interp.duration <= time.elapsed() {
                commands.entity(camera_entity).remove::<CameraInterpolation>();
                camera_state.set(CameraState::Player);
                return;
            }

            let collider_offset = collider_y_offset(logical_collider);
            let camera_offset = Vec3::Y * logical_camera_config.height_offset;
            let desired_transform = logical_transform.translation + collider_offset + camera_offset;
            let desired_rotation = Quat::from_euler(EulerRot::YXZ, logical_controller.yaw, logical_controller.pitch, 0.0);
            let normalized_time = (time.elapsed() - camera_interp.start_time).div_duration_f32(camera_interp.duration - time.elapsed());
            let ease_function = EaseFunction::SmoothStep;

            if let Some(ease_normal) = ease_function.sample(normalized_time) {
                camera_transform.translation = camera_transform.translation.slerp(desired_transform, ease_normal);
                camera_transform.rotation = camera_transform.rotation.slerp(desired_rotation, ease_normal);
            } else {
                commands.entity(camera_entity).remove::<CameraInterpolation>();
                camera_state.set(CameraState::Player);
                return;
            }
        } else {
            error!("interpolate_camera: Failed to query Transform, Collider, PlayerController, CameraConfig for {}", render_player.logical_entity);
        }
    }
}

fn interpolate_camera_2(
    mut commands: Commands,
    time: Res<Time>,
    mut camera_query: Query<(Entity, &CameraInterpolation2, &mut Transform, &mut RenderPlayer)>,
    player_query: Query<Entity, With<Player>>,
    logical_query: Query<
        (&Collider, &CameraConfig),
        Without<RenderPlayer>,
    >,
) {
    for (
        camera_entity,
        camera_interp,
        mut camera_transform,
        render_player,
    ) in camera_query.iter_mut() {
        let Ok((logical_collider, logical_camera_config)) = logical_query.get(render_player.logical_entity) else {
            error!("interpolate_camera_2: Failed to query Collider, CameraConfig for {}", render_player.logical_entity);
            return;
        };
        let Ok(player_entity) = player_query.single() else {
            error!("interpolate_camera_2: Failed to query Player Entity");
            return;
        };

        if camera_interp.duration <= time.elapsed() {
            commands.entity(camera_entity).remove::<CameraInterpolation2>();
            return;
        }

        let collider_offset = collider_y_offset(logical_collider);
        let camera_offset = Vec3::Y * logical_camera_config.height_offset;
        let desired_transform = camera_interp.desired_pos.translation + collider_offset + camera_offset;
        let desired_rotation = camera_interp.desired_pos.rotation;
        let normalized_time = (time.elapsed() - camera_interp.start_time).div_duration_f32(camera_interp.duration - time.elapsed());
        let ease_function = EaseFunction::SmoothStep;

        if let Some(ease_normal) = ease_function.sample(normalized_time) {
            camera_transform.translation = camera_transform.translation.slerp(desired_transform, ease_normal);
            camera_transform.rotation = camera_transform.rotation.slerp(desired_rotation, ease_normal);
        } else {
            commands.entity(camera_entity).remove::<CameraInterpolation2>();
            return;
        }
    }
}
