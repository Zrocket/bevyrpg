use bevy::{color::palettes::css::RED, ecs::{lifecycle::HookContext, world::DeferredWorld}, pbr::{ExtendedMaterial, MaterialExtension}, prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

use crate::{ApplicatorAttachment, ApplicatorEvent, ApplicatorSubstance, GameState, ItemId};

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct DissolveMaterial {
    // We need to ensure that the bindings of the base material and the extension do not conflict,
    // so we start from binding slot 100, leaving slots 0-99 for the base material.
    #[uniform(100)]
    pub tick: f32,
}
impl DissolveMaterial {
    fn new() -> Self {
        Self {
            tick: 0.,
        }
    }
}

impl MaterialExtension for DissolveMaterial {
    fn prepass_fragment_shader() -> ShaderRef {
        //"shaders/dissolve_material_prepass1.wgsl".into()
        "shaders/dissolve_material_prepass1.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        //"shaders/dissolve_material1.wgsl".into()
        "shaders/dissolve_material1.wesl".into()
        //"shaders/test.wesl".into()
    }

    //fn deferred_vertex_shader() -> ShaderRef {
    //    "shaders/test.wesl".into()
    //}
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct DisssolveTest;

fn replace_fungus_material(
    mut commands: Commands,
    mut dissolve_materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, DissolveMaterial>>>,
    fungus_query: Query<Entity, (With<DisssolveTest>, With<MeshMaterial3d<StandardMaterial>>)>,
) {
    for fungus in fungus_query.iter() {
        let material_handle = dissolve_materials.add( ExtendedMaterial {
                base: StandardMaterial {
                    base_color: RED.into(),
                    //double_sided: true,
                    //cull_mode: None,
                    opaque_render_method: bevy::material::OpaqueRendererMethod::Auto,
                    //alpha_mode: AlphaMode::Mask(0.5),
                    ..default()
                },
                extension: DissolveMaterial::new(),
        });
        commands.entity(fungus).remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(material_handle));
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, DissolveMaterial>>>,
) {
    // sphere
    let entity = commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.0))),
        MeshMaterial3d(materials.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: RED.into(),
                // can be used in forward or deferred mode
                opaque_render_method: bevy::material::OpaqueRendererMethod::Auto,
                // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                // in forward mode, the output can also be modified after lighting is applied.
                // see the fragment shader `extended_material.wesl` for more info.
                // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                ..Default::default()
            },
            extension: DissolveMaterial::new(),
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ))
    .id();
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(
    crate::Drillable("Fungus".into()),
)]
#[component(on_add = on_fungus_add)]
pub struct Fungus;

fn on_fungus_add(
    mut world: DeferredWorld,
    context: HookContext,
) {
    world.commands()
        .entity(context.entity)
        .observe(fungus_applicator_event_observer);
}

pub struct FungusPlugin;
impl Plugin for FungusPlugin {
    fn build(&self, app: &mut App) {
       app
           .register_type::<Fungus>()
           .register_type::<DisssolveTest>()
           .add_systems(OnEnter(GameState::Gameplay), setup)
           .add_systems(OnEnter(GameState::Gameplay), replace_fungus_material)
           .add_systems(Update, update_dissolve_ticker.run_if(in_state(GameState::Gameplay)))
           .add_plugins(MaterialPlugin::<ExtendedMaterial<StandardMaterial, DissolveMaterial>>::default());
    }
}

fn update_dissolve_ticker(
    mut commands: Commands,
    material_query: Query<(Entity, &MeshMaterial3d<ExtendedMaterial<StandardMaterial, DissolveMaterial>>)>,
    mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, DissolveMaterial>>>,
    time: Res<Time>,
    //mut materials: ResMut<Assets<DissolveMaterial>>,
) {
    for (entity, material) in material_query {
        if let Some(mut tmp) = materials.get_mut(&material.0) {
            tmp.extension.tick += time.delta_secs();
            if tmp.extension.tick >= 5.0 {
                commands.entity(entity).despawn();
            }
        }
    }
}

fn fungus_applicator_event_observer(
    trigger: On<ApplicatorEvent>,
    mut commands: Commands,
    mut dissolve_materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, DissolveMaterial>>>,
    //applicable_query: Query<&crate::Applicable>,
    rover_query: Query<Entity, With<crate::Rover>>,
    applicator_attachment_query: Query<&ApplicatorAttachment>,
    substance_query: Query<(&ApplicatorSubstance, &ItemId)>,
) {
    trace!("OBSERVER: funngus_applicator_event_observer");
    //let Ok(applicable) = applicable_query.get(trigger.entity) else {
    //    error!("fungus_applicator_event_observer: Failed to query Applicable for {}", trigger.entity);
    //    return;
    //};
    let Ok(rover) = rover_query.single() else {
        error!("fungus_applicator_event_observer: Failed to query Rover");
        return;
    };
    let Ok(applicator_attachment) = applicator_attachment_query.single() else {
        error!("fungus_applicator_event_observer: Failed to query ApplicatorAttachment");
        return;
    };
    if applicator_attachment.0.is_some() {
        let Ok((substance, item_id)) = substance_query.get(applicator_attachment.0.unwrap()) else {
            error!("fungus_applicator_event_observer: Failed to query ApplicatorSubstance and ItemId");
            return;
        };
        if item_id.0 == "colloidal_copper" {
            let material_handle = dissolve_materials.add( ExtendedMaterial {
                    base: StandardMaterial {
                        base_color: RED.into(),
                        //double_sided: true,
                        //cull_mode: None,
                        opaque_render_method: bevy::material::OpaqueRendererMethod::Auto,
                        //alpha_mode: AlphaMode::Mask(0.5),
                        ..default()
                    },
                    extension: DissolveMaterial::new(),
            });
            commands.entity(trigger.entity).remove::<MeshMaterial3d<StandardMaterial>>()
                .insert(MeshMaterial3d(material_handle));
        }
    }
}
