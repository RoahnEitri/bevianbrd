use bevy::{
    picking::hover::Hovered,
    ui::Pressed,
    ui_widgets::Button,
    prelude::*,
};

use crate::states::exit::GameData;
use crate::tools::ui::*;
use crate::states::splash::GeneralUIAssets;
use crate::states::GameState;

mod menu_settings;


pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(GameState::MainMenu), setup_menu)
            .add_systems(Update, button_states.run_if(in_state(GameState::MainMenu)));
    }
}



fn node_wth_text(font_size: FontSize, text: String) -> impl Scene {
    bsn! {
        Node { padding: UiRect::all(Val::VMin(1.5)) }

        Text::new(text)
        TextFont { font_size }
        TextColor(TEXT_COLOR)
        TextLayout::no_wrap().with_justify(Justify::Center)
    }
}


fn setup_menu(
    mut cmd: Commands,
    general_assets: Res<GeneralUIAssets>,
    game_data: Res<GameData>,
) {
    let menu_texture = general_assets.menu_image.clone();

    let button_texture = general_assets.button_image.clone();
    let button_layout = general_assets.button_layout.clone();

    let best_score_str = format!("Best Score: {}", game_data.high_score);

    cmd.spawn_scene(
        bsn! {
            // Root node
            DespawnOnExit<GameState>(GameState::MainMenu)
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            Children [
                @nine_slice_panel(2., 8., menu_texture.clone())
                @node_wth_text(FontSize::VMin(5.), best_score_str)
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::VMin(3.),
                }
                Children [
                    TextSpan::default()
                    TextFont { font_size: px(30) }
                    TextColor(TEXT_COLOR)
                ]

                --
                @nine_slice_panel(4., 8., menu_texture.clone())
                Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceEvenly,
                    width: Val::Vw(40.),
                    height: Val::Vh(40.),
                }

                Children [
                    // Title
                    @nine_slice_panel(2., 8., menu_texture.clone())
                    @node_wth_text(FontSize::VMin(5.), "The Title".to_string())
                    --

                    // Play Button
                    @nine_slice_button(4., 8., button_texture.clone(), button_layout.clone(), 0)
                    on(|trigger: On<PointerClick>, mut game_state: ResMut<NextState<GameState>>, query: Query<(), With<LockedButton>>| {
                        if !query.contains(trigger.entity)
                            { game_state.set(GameState::InGame) }
                    })
                    @node_wth_text(FontSize::VMin(5.), "Some(Button)".to_string())
                    --

                    // Quit Button
                    @nine_slice_button(4., 8., button_texture, button_layout, 0)
                    @node_wth_text(FontSize::VMin(5.), "Leave (Quit)".to_string())
                    on(|_: On<PointerClick>, mut game_state: ResMut<NextState<GameState>>| {
                        game_state.set(GameState::ExitAndSave(true));
                    })

                ]
            ]
        }
    );
}


fn button_states(
    mut button_query: Query<(
        &Hovered,
        Has<Pressed>,
        Has<LockedButton>,
        &mut ImageNode),
        With<Button>>
) {
    for (hovered, pressed, locked, mut image) in &mut button_query {
        let Some(atlas) = &mut image.texture_atlas else { continue };

        if locked {
            atlas.index = 3;
        } else if pressed {
            atlas.index = 1;
        } else if hovered.get() {
            atlas.index = 2;
        } else {
            atlas.index = 0;
        }
    }
}
