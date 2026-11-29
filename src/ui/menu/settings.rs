use bevy::prelude::*;

use super::widgets;

use crate::{MenuState, MetaState};

#[derive(Component, Reflect)]
pub struct UiSettings;

pub struct SettingsMenuUiPlugin;
impl Plugin for SettingsMenuUiPlugin {
    fn build(&self, app: &mut bevy::app::App) {
       app
           .register_type::<UiSettings>()
           .add_systems(OnEnter(MenuState::Settings), spawn_settings_menu);
    }
}

fn spawn_settings_menu(
    mut commands: Commands,
    mut meta_state: Res<State<MetaState>>,
) {
    if meta_state.get() == &MetaState::Gameplay {
        commands.spawn((
                widgets::ui_root("Settings Menu"),
                DespawnOnExit(MenuState::Settings),
                GlobalZIndex(2),
                UiSettings,
                children![
                    widgets::button("Gameplay Settings", enter_gameplay_settings_menu),
                    widgets::button("Controller Settings", enter_controller_settings_menu),
                    widgets::button("Video Settings", enter_video_settings_menu),
                    widgets::button("Sound Settings", enter_sound_settings_menu),
                    widgets::button("Load Game", enter_load_game_menu),
                    widgets::button("Save Game", enter_save_game_menu),
                    widgets::button("Back", exit_settings_menu),
                ]
        ));
    } else {
        commands.spawn((
                widgets::ui_root("Settings Menu"),
                DespawnOnExit(MenuState::Settings),
                GlobalZIndex(2),
                UiSettings,
                children![
                    widgets::button("Gameplay Settings", enter_gameplay_settings_menu),
                    widgets::button("Controller Settings", enter_controller_settings_menu),
                    widgets::button("Video Settings", enter_video_settings_menu),
                    widgets::button("Sound Settings", enter_sound_settings_menu),
                    widgets::button("Back", exit_settings_menu),
                ]
        ));
    }
}

fn exit_settings_menu(
    //_: On<Pointer<Click>>,
    _: On<PointerClick>,
    meta_state: Res<State<MetaState>>,
    mut pause_menu_state: ResMut<NextState<MenuState>>,
) {
    match meta_state.get() {
        MetaState::Splash => {},
        MetaState::MainMenu => pause_menu_state.set(MenuState::MainMenu),
        MetaState::Gameplay => pause_menu_state.set(MenuState::PauseMenu),
    }
}

fn enter_sound_settings_menu(
    //_: On<Pointer<Click>>,
    _: On<PointerClick>,
    mut pause_menu_state: ResMut<NextState<MenuState>>,
) {
    pause_menu_state.set(MenuState::SoundSettings);
}

fn enter_load_game_menu(
    //_: On<Pointer<Click>>,
    _: On<PointerClick>,
    mut pause_menu_state: ResMut<NextState<MenuState>>,
) {
    pause_menu_state.set(MenuState::LoadGame);
}

fn enter_save_game_menu(
    //_: On<Pointer<Click>>,
    _: On<PointerClick>,
    mut pause_menu_state: ResMut<NextState<MenuState>>,
) {
    pause_menu_state.set(MenuState::SaveGame);
}

fn enter_video_settings_menu(
    //_: On<Pointer<Click>>,
    _: On<PointerClick>,
    mut pause_menu_state: ResMut<NextState<MenuState>>,
) {
    pause_menu_state.set(MenuState::VideoSettings);
}

fn enter_controller_settings_menu(
    //_: On<Pointer<Click>>,
    _: On<PointerClick>,
    mut pause_menu_state: ResMut<NextState<MenuState>>,
) {
    pause_menu_state.set(MenuState::ControllerSettings);
}

fn enter_gameplay_settings_menu(
    //_: On<Pointer<Click>>,
    _: On<PointerClick>,
    mut pause_menu_state: ResMut<NextState<MenuState>>,
) {
    pause_menu_state.set(MenuState::GameplaySettings);
}
