
use bevy::prelude::*;

use super::widgets;

use crate::{BootStrap, MenuState, MetaState};

#[derive(Component, Reflect)]
pub struct UiError;

pub struct ErrorMenuUiPlugin;
impl Plugin for ErrorMenuUiPlugin {
    fn build(&self, app: &mut bevy::app::App) {
       app
           .register_type::<UiError>()
           .add_systems(OnEnter(MenuState::Settings), spawn_error_menu);
    }
}

fn spawn_error_menu(
    mut commands: Commands,
    mut meta_state: Res<State<MetaState>>,
) {
    commands.spawn((
            widgets::ui_root("Error"),
            DespawnOnExit(BootStrap::Error),
            GlobalZIndex(2),
            UiError,
            children![
                widgets::button("Exit", exit_error_menu),
            ]
    ));
}

fn exit_error_menu(
    //_: On<Pointer<Click>>,
    _: On<PointerClick>,
    mut pause_menu_state: ResMut<NextState<BootStrap>>,
) {
}
