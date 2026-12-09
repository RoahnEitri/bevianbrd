use bevy::{ prelude::* };

mod tools;
mod menu;
mod game;
mod states;

fn main() {
    App::new()
        .add_plugins(tools::ToolsPlugin)
        .add_plugins(states::StatesPlugin)
        .add_plugins(game::GameLogicPlugin)
        .add_plugins(menu::MainMenuPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup (
    mut commands: Commands,
) {
    commands.spawn(Camera2d);
}
