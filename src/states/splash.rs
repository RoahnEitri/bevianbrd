use bevy::{prelude::*};


use crate::states::GameState;
use crate::states::exit::*;
use crate::tools::loader::{LoadResource, ResourceHandles};

pub(super) struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(GameState::Splash), splash_setup)
            .add_systems(Update, check_for_assets.run_if(in_state(GameState::Splash)))
            .load_resource::<GameAssets>()
            .load_resource::<GeneralUIAssets>()
            .load_toml_data::<GameData>();
    }
}


fn splash_setup(
    mut cmd: Commands,
) {
    cmd.spawn_scene(
        bsn! {
            DespawnOnExit<GameState>(GameState::Splash)
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            BackgroundColor(Color::srgb(0.,0.,0.))
            Children [
                Text::new("Loading...")
                TextColor(Color::WHITE)
                TextFont { font_size: px(40) }
            ]
        }
    );
}


fn check_for_assets(
    res_handles: Res<ResourceHandles>,
    mut game_state: ResMut<NextState<GameState>>,
    mut counter: Local<u32>,
) {
    #[cfg(debug_assertions)]
    println!("Splash State. Tick: {:?}", *counter);
    *counter += 1;
    if res_handles.is_all_done() {
        game_state.set(GameState::MainMenu);
    }
}


#[derive(Resource, Asset, Clone, Reflect)]
#[reflect(Resource)]
pub struct GameAssets {
    #[dependency]
    pub brd: Handle<Image>,
    pub pipe_brick: Handle<Image>,
    // pub background: Vec<Handle<Image>>,
}

impl FromWorld for GameAssets {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            brd: assets.load("bevianbrd_sprite_bird.png"),
            pipe_brick: assets.load("bevianbrd_sprite_brick.png"),
        }
    }
}


#[derive(Resource, Asset, Clone, Reflect)]
#[reflect(Resource)]
pub struct GeneralUIAssets {
    #[dependency]
    pub button_image: Handle<Image>,
    #[dependency]
    pub button_layout: Handle<TextureAtlasLayout>,

    #[dependency]
    pub menu_image: Handle<Image>,
}

impl FromWorld for GeneralUIAssets {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let button_image = assets.load("bevianbrd_general-button_v2.png");
        let menu_image = assets.load("bevianbrd_general-menu.png");

        let layout_button = TextureAtlasLayout::from_grid(UVec2::new(12, 12), 2, 2, None, None);

        let button_layout = assets.add(layout_button);
        Self {
            button_image,
            button_layout,
            menu_image,
        }
    }
}

