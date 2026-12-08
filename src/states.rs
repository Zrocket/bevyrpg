use avian3d::prelude::*;
use bevy::{diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin}, prelude::*};
use bevy_asset_loader::loading_state::{LoadingState, LoadingStateAppExt};
use iyes_progress::{ProgressPlugin, ProgressTracker};

pub struct StatesPlugin;

impl Plugin for StatesPlugin {
    fn build(&self, app: &mut App) {
        app
            .register_type::<MetaState>()
            .register_type::<GameLoadingState>()
            .register_type::<BootStrap>()
            .register_type::<GameState>()
            .register_type::<UiState>()
            .register_type::<MenuState>()
            .init_state::<BootStrap>()
            .init_state::<MenuState>()
            .init_state::<UiState>()
            .add_sub_state::<GameState>()
            .add_sub_state::<MetaState>()
            .add_plugins((
                ProgressPlugin::<BootStrap>::new(),
                FrameTimeDiagnosticsPlugin::default(),
            ))
            .add_loading_state(
                LoadingState::new(BootStrap::Preload)
                    .continue_to_state(BootStrap::Loading)
                    .on_failure_continue_to_state(BootStrap::Error)
            )
            .add_loading_state(
                LoadingState::new(BootStrap::Loading)
                    .continue_to_state(BootStrap::Postload)
                    .on_failure_continue_to_state(BootStrap::Error)
            )
            .add_loading_state(
                LoadingState::new(BootStrap::Postload)
                    .continue_to_state(BootStrap::Finished)
                    .on_failure_continue_to_state(BootStrap::Error)
            )
            .add_systems(Update, pause_game.run_if(in_state(MetaState::Gameplay)));
    }
}

/// The initial bootstrap state
///
/// In charge of boostraping everything the game needs before anything else is run
#[derive(Clone, Hash, Debug, Eq, PartialEq, Default, States, Reflect)]
pub enum BootStrap {
    #[default]
    Preload,
    Loading,
    Postload,
    Finished,
    Error,
}

/// MetaState
#[derive(Clone, Hash, Debug, Eq, PartialEq, Default, SubStates, Reflect)]
#[source(BootStrap = BootStrap::Finished)]
pub enum MetaState {
    Splash,
    #[default]
    MainMenu,
    Gameplay,
}

#[derive(Clone, Hash, Debug, Eq, PartialEq, Default, States, Reflect)]
pub enum GameLoadingState {
    #[default]
    Preload,
    Loading,
    Postload,
    Finished,
}

#[derive(Clone, Hash, Debug, Eq, PartialEq, Default, SubStates, Reflect)]
#[source(MetaState = MetaState::Gameplay)]
pub enum GameState {
    #[default]
    Gameplay,
    Paused,
    GameOver,
    Loading
}

#[derive(Clone, Hash, Debug, Eq, PartialEq, Default, States, Reflect)]
pub enum UiState {
    #[default]
    Off,
    Inventory,
    Stats,
    QuestLog,
    Equiptment,
}

#[derive(Clone, Hash, Debug, Eq, PartialEq, Default, States, Reflect)]
pub enum MenuState {
    Off,
    Settings,
    ControllerSettings,
    KeyBindings,
    Credits,
    GameplaySettings,
    SoundSettings,
    VideoSettings,
    #[default]
    MainMenu,
    PauseMenu,
    LoadGame,
    SaveGame,
}

fn pause_game(
    key: Res<ButtonInput<KeyCode>>,
    game_state: ResMut<State<GameState>>,
    mut  game_state_setter: ResMut<NextState<GameState>>,
    mut  menu_state_setter: ResMut<NextState<MenuState>>,
    mut physics_time: ResMut<Time<Physics>>,
) {
    trace!("SYSTEM: pause_game");
    if key.just_pressed(KeyCode::Comma) {
        match game_state.get() {
            GameState::Gameplay => {
                game_state_setter.set(GameState::Paused);
                menu_state_setter.set(MenuState::PauseMenu);
                physics_time.pause();
            },
            GameState::Paused   => {
                game_state_setter.set(GameState::Gameplay);
                menu_state_setter.set(MenuState::Off);
                physics_time.unpause();
            },
            _                   => {}
        }
    }
}
