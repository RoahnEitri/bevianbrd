use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{states::GameState, tools::saver::{SaveHandles, SaveResource, TomlData}};

pub struct ExitPlugin;

impl Plugin for ExitPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app
            .save_on_exit::<GameData>(GameState::ExitAndSave(true))
            .add_systems(OnEnter(GameState::ExitAndSave(true)), exit_setup)
            .add_systems(Update, check_for_saves.run_if(in_state(GameState::ExitAndSave(true))))
            .add_systems(OnEnter(GameState::ExitAndSave(false)), exit);
    }
}

fn exit_setup(mut cmd: Commands) {
    cmd.spawn_scene(
        bsn! {
            DespawnOnExit<GameState>(GameState::ExitAndSave(true))
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            BackgroundColor(Color::srgb(0.,0.,0.))
            Children [
                Text::new("Saving...")
                TextColor(Color::WHITE)
                TextFont { font_size: px(40) }
            ]
        }
    );
}

fn check_for_saves(
    save_handles: Res<SaveHandles>,
    mut app_exit: MessageWriter<AppExit>,
) {
    if save_handles.is_all_done() {
        app_exit.write(AppExit::Success);
    }
}

fn exit(mut app_exit: MessageWriter<AppExit>) {
    app_exit.write(AppExit::Success);
}


#[derive(Resource, Asset, TypePath, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct GameData {
    pub high_score: u32,
    // pub ui_scale: f32,
}

impl TomlData for GameData {
    const PATH: &'static str = "player_data.toml";
}

