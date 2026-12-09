use bevy::{app::Plugin, state::{app::AppExtStates, state::{States, SubStates}}};

pub(crate) mod splash;
pub(crate) mod exit;


pub struct StatesPlugin;

impl Plugin for StatesPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app
            .init_state::<GameState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<MenuState>()
            .add_plugins(splash::SplashPlugin)
            .add_plugins(exit::ExitPlugin);

    }
}



// States of game
// For more info: https://docs.rs/bevy/latest/bevy/state/index.html
#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum GameState {
    #[default]
    Splash,
    MainMenu,
    InGame,
    ExitAndSave(bool),
}


#[derive(SubStates, Default, Debug, Hash, PartialEq, Eq, Clone)]
#[source(GameState = GameState::InGame)]
pub enum InGameState {
    #[default]
    Running,
    Paused,
    ClearGame,
}



// TODO: Finish below
#[derive(SubStates, Default, Debug, Hash, PartialEq, Eq, Clone)]
#[source(GameState = GameState::MainMenu)]
pub enum MenuState {
    #[default]
    Main,
    Settings,
}
