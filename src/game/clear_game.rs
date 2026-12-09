use bevy::prelude::*;

use crate::{game::Score, states::{GameState, InGameState, exit::GameData}};



pub struct ClearGame;

impl Plugin for ClearGame {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(InGameState::ClearGame), clear);
    }
}

fn clear(
    mut bst_scr: ResMut<GameData>,
    cur_scr: Res<Score>,
    mut game_state: ResMut<NextState<GameState>>,
) {
    if cur_scr.0 > bst_scr.high_score
        { bst_scr.high_score = cur_scr.0; }

    game_state.set(GameState::MainMenu);
}
