use std::time::Duration;

use bevy::{
    app::{App, Plugin}, prelude::*, window::PrimaryWindow
};

use rand::{RngExt, rng};

use crate::{states::{InGameState, splash::GeneralUIAssets}, tools::ui::*};
use crate::states::splash::GameAssets;
use crate::states::GameState;

mod clear_game;


////////////
// Consts //
////////////


const PIPE_INITIAL_SPEED:   f32 = 200.;
const PIPE_HOLE_SIZE:       f32 = 250.;
const PIPE_FREQUENCY:       f32 = 2.5;      // In seconds
const PIPE_FREQUENCY_DIFF:  f32 = 0.5;
const PIPE_WIDTH:           f32 = 80.;
const PIPE_HEIGHT_PADDING:  f32 = 50.;

const BRD_SCALE:            f32 = 6.2;
const BRD_HITBOX_MODIFIER:  f32 = 0.75;     // Hitbox is a circle on brd with radius {}%
const JUMP_STRENGTH:        f32 = 460.;

const GRAVITY:              f32 = 13.;
const TERMINAL_VELOCITY:    f32 = 2500.;


/////////////////
// Game Plugin //
/////////////////


pub struct GameLogicPlugin;

impl Plugin for GameLogicPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins(clear_game::ClearGame)
            .add_systems(OnEnter(GameState::InGame), setup)
            .insert_resource(Score(0))
            .add_systems(PreUpdate, read_key.run_if(in_state(GameState::InGame)))
            .add_systems(FixedUpdate, (
                pipe_spawn,
                brd_movement,
                check_collisions
            ).run_if(in_state(GameState::InGame)))
            .add_systems(Update, (
                entity_movement,
                update_scoreboard.run_if(resource_changed::<Score>)
            ).run_if(in_state(GameState::InGame)));

        assert!(PIPE_FREQUENCY > PIPE_FREQUENCY_DIFF, "PIPE_FREQUENCY smaller than PIPE_FREQUENCY_DIFF");
    }
}


/////////////
// Structs //
/////////////


#[derive(Component, Clone, Default)]
struct Brd {
    upward_velocity: f32,
    pixel_size: u32,
}
struct PipeTimer(Timer);

impl Default for PipeTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(0.5, TimerMode::Once))
    }
}


#[derive(Component, Clone, Default)]
pub struct Collisible;

// Used to move entities
// field is speed
#[derive(Component, Clone, Default)]
pub struct Movable(f32);


#[derive(Component, Clone, Default)]
struct ScoreboardUi;

#[derive(Resource)]
struct Score(pub u32);

#[derive(Component, Default, Clone)]
struct PointGate;


#[derive(Component, Clone, Default)]
#[require(Collisible)]
struct PipePart;

#[derive(Component, Clone, Default, Debug)]
struct HitBox {
    position: Vec2,
    scale: Vec2,
}


///////////////////////
// Helping functions //
///////////////////////


fn build_pipe (translation: Vec3, scale: Vec3, image: Handle<Image>) -> impl Scene {
    bsn! {
        DespawnOnExit<GameState>(GameState::InGame)
        @recursive_image(4., scale.truncate(), image)
        PipePart
        Movable(PIPE_INITIAL_SPEED)
        Transform {
            translation,
            scale: Vec3 { x: 1., y: 1., z: 10. },
        }
        HitBox {
            position: {translation.truncate()},
            scale: {scale.truncate()},
        }
    }
}


//////////////////
// Systems etc. //
//////////////////


fn setup (
    mut commands: Commands,
    window_query: Single<&Window, With<PrimaryWindow>>,
    mut res: ResMut<Score>,
    game_assets: Res<GameAssets>,
    general_assets: Res<GeneralUIAssets>,
    image_assets: Res<Assets<Image>>,
) {
    let width = window_query.into_inner().width();

    // Resets score on replay.
    // Additionally renders number 0 in UI on start of the game,
    // otherwise ScoreboardUi would just display "Score: "
    res.0 = 0;

    let brd_image = image_assets.get(&game_assets.brd).expect("Splash screen should have loaded assets");
    let brd_pixel_size = brd_image.size_f32().x;

    // Brd Entity
    commands.spawn_scene(
        bsn! {
            DespawnOnExit<GameState>(GameState::InGame)
            Brd { pixel_size: 16 }
            Sprite { image: {game_assets.brd.clone()} }
            Transform {
                translation: Vec3::new(-width / 6., 0., 2.),
                scale: Vec3::splat(BRD_SCALE),
            }
            HitBox {
                position: Vec2::new(-width / 6., 0.),
                scale: Vec2::splat(brd_pixel_size * BRD_SCALE * BRD_HITBOX_MODIFIER)
            }
        }
    );

    let menu_texture = general_assets.menu_image.clone();

    commands.spawn_scene(
        bsn! {
            // Root node
            DespawnOnExit<GameState>(GameState::InGame)
            Node {
                width: percent(100),
                height: percent(100),
                padding: px(8),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Start,
                align_items: AlignItems::Start,
            }
            Children [
                @nine_slice_panel(4., 8., menu_texture)
                Text::new("Points: ")
                TextFont { font_size: px(30) }
                TextColor(TEXT_COLOR)
                TextLayout::justify(Justify::Center)

                ScoreboardUi
                Node { padding: UiRect::all(px(16)) }
                Children [
                    TextSpan::default()
                    TextFont { font_size: px(30) }
                    TextColor(TEXT_COLOR)
                ]
            ]
        }
    );
}


// Every N seconds:
// - Spawns pipe just beyond edge of the screen (window.width()), that spans
//   window height.
// - Spawns score increasing hitbox in pipe hole
// where N in PIPE_FREQUENCY +- PIPE_FREQUENCY_DIFF
fn pipe_spawn (
    mut commands: Commands,
    time: Res<Time>,
    mut timer: Local<PipeTimer>,
    window_query: Single<&Window, With<PrimaryWindow>>,
    game_assets: Res<GameAssets>
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() { return; }

    let delay = rng().random_range(-PIPE_FREQUENCY_DIFF..=PIPE_FREQUENCY_DIFF);

    timer.0.set_duration(Duration::from_secs_f32(PIPE_FREQUENCY + delay));
    timer.0.reset();

    let window = window_query.into_inner();
    let width = window.width();
    let height = 8000.0;        // Temporary solution or maybe not
    let mut hole_diff = window.height() / 2. - PIPE_HOLE_SIZE / 2. - PIPE_HEIGHT_PADDING;
    if hole_diff < 0.0 { hole_diff = 0.0; }
    let hole_height = rng().random_range(-hole_diff..=hole_diff);
    let upper_point = hole_height / 2. + (PIPE_HOLE_SIZE + height) / 4.;
    let lower_point = hole_height / 2. - (PIPE_HOLE_SIZE + height) / 4.;

    // scale should be larger that 0, for collisions and bounding box
    // PIPE_HOLE_POS_DIFF <= (height - PIPE_HOLE_SIZE) / 2
    // PIPE_HOLE_POS_DIFF >= (PIPE_HOLE_SIZE - height) / 2
    let pipe_image = game_assets.pipe_brick.clone();
    commands.spawn_scene_list(
        bsn_list! {
            @build_pipe(
                Vec3::new(width / 2. + PIPE_WIDTH, upper_point, 1.0),
                Vec3::new(PIPE_WIDTH, height - 2. * upper_point, 1.0),
                pipe_image.clone(),
            )
            --

            @build_pipe(
                Vec3::new(width / 2. + PIPE_WIDTH, lower_point, 1.0),
                Vec3::new(PIPE_WIDTH, height + 2. * lower_point, 1.0),
                pipe_image,
            )
            --

            DespawnOnExit<GameState>(GameState::InGame)
            Transform {
                translation: Vec3::new(width / 2. + 1.5 * PIPE_WIDTH, hole_height, 1.0),
                scale: Vec3::new(PIPE_WIDTH / 10., PIPE_HOLE_SIZE, 1.0)
            }
            HitBox {
                position: Vec2::new(width / 2. + 1.5 * PIPE_WIDTH, hole_height),
                scale: Vec2::new(PIPE_WIDTH / 10., PIPE_HOLE_SIZE),
            }
            Movable(PIPE_INITIAL_SPEED)
            PointGate
            Collisible

        }
    );
}


fn entity_movement (
    time: Res<Time>,
    mut commands: Commands,
    mut pipes: Query<(Entity, &mut Transform, Option<&mut HitBox>, &Movable)>,
    window_query: Single<&Window, With<PrimaryWindow>>,
) {
    let window = window_query.into_inner();
    for (id, mut transform, maybe_hitbox, speed) in &mut pipes {
        let dx = speed.0 * time.delta_secs();

        transform.translation.x -= dx;
        if let Some(mut hitbox) = maybe_hitbox {
            hitbox.position.x -= dx;
        }

        if transform.translation.x < -window.width() / 2. - PIPE_WIDTH {
            commands.entity(id).despawn();
        }
    }
}


fn read_key (
    brd: Single<&mut Brd>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    let jump: bool = keyboard_input.any_just_pressed([KeyCode::Space, KeyCode::KeyZ]);
    let mut brd = brd.into_inner();

    if jump {
        brd.upward_velocity = JUMP_STRENGTH;
    }
}


fn brd_movement (
    time: Res<Time>,
    sprite_position: Single<(&mut Transform, &mut HitBox, &mut Brd)>,
) {
    let (mut transform, mut hitbox, mut brd) = sprite_position.into_inner();

    brd.upward_velocity -= GRAVITY;
    let dy = brd.upward_velocity * time.delta_secs();

    transform.translation.y += dy;
    hitbox.position.y += dy;

    if brd.upward_velocity < -TERMINAL_VELOCITY {
        brd.upward_velocity = -TERMINAL_VELOCITY;
        hitbox.position.y = -TERMINAL_VELOCITY;
    }
}


fn check_collisions (
    mut commands: Commands,
    brd: Single<&HitBox, With<Brd>>,
    mut score: ResMut<Score>,
    half_pipes: Query<(Entity, &HitBox, Option<&PointGate>), With<Collisible>>,
    mut game_state: ResMut<NextState<InGameState>>,
) {
    let brd_hitbox = brd.into_inner();

    for (id, pipe_transform, maybe_gate) in &half_pipes {
        let pipe_box = Aabb2d::new(
            pipe_transform.position,
            pipe_transform.scale / 2.
        );

        let brd_bound = BoundingCircle::new(brd_hitbox.position, brd_hitbox.scale.x / 2.);

        if let Some(_) = maybe_gate && brd_bound.intersects(&pipe_box) {
            score.0 += 1;
            commands.entity(id).despawn();
            continue;
        }

        if brd_bound.intersects(&pipe_box) {
            game_state.set(InGameState::ClearGame);
        }
    }
}


fn update_scoreboard (
    score: Res<Score>,
    scoreboard: Single<Entity, With<ScoreboardUi>>,
    mut writer: TextUiWriter,
) {
    *writer.text(*scoreboard, 1) = score.0.to_string();
}
