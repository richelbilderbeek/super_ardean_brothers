//! The flashbang: a power-up that, when triggered, shows the 2D view for 5 seconds,
//! after which it fades out gradually, in 5 seconds.
//! A flashbang is triggered by holding the action key (Space by default) for 3 seconds, in the game and in any menu.
//! In Beginner mode, a player starts with 3 flashbangs.
//! In Expert mode, the player has no flashbangs and cannot pick up flashbangs.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/flashbang.svg" alt="flashbang" width="48">

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::physics::Body;
use crate::players::Players;
use bevy::prelude::*;

/// How long the action key must be held to trigger a flashbang, in seconds
pub const FLASHBANG_HOLD_SECONDS: f32 = 3.0;

/// How long the 2D view is fully shown after triggering a flashbang, in seconds
pub const FLASHBANG_SHOWN_SECONDS: f32 = 5.0;

/// How long the 2D view then takes to fade out, in seconds
pub const FLASHBANG_FADE_SECONDS: f32 = 5.0;

/// How long the 2D view is shown after triggering a flashbang, in seconds: fully, then fading out
pub const FLASHBANG_SECONDS: f32 = FLASHBANG_SHOWN_SECONDS + FLASHBANG_FADE_SECONDS;

/// The number of flashbangs a player starts with, in Beginner mode
pub const START_FLASHBANGS: usize = 3;

/// The mode of the game
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    /// With flashbangs
    #[default]
    Beginner,
    /// Without flashbangs
    Expert,
}

/// The number of flashbangs of the player that plays: none in Expert mode
#[must_use]
pub fn flashbangs(players: &Players, mode: GameMode) -> usize {
    match mode {
        GameMode::Beginner => players.flashbangs[players.current],
        GameMode::Expert => 0,
    }
}

/// A flashbang, as an item that a crate creates. It is stationary
#[derive(Component, Debug)]
pub struct Flashbang;

/// How long the action key is held, and whether this holding already triggered a flashbang
#[derive(Resource, Debug, Default)]
pub struct FlashbangHold {
    pub seconds: f32,
    pub triggered: bool,
}

/// How long the 2D view is still shown, after triggering a flashbang, in seconds
#[derive(Resource, Debug, Default)]
pub struct FlashbangTime(pub f32);

/// Is the 2D view shown because of a flashbang?
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct FlashbangShown(pub bool);

/// Marks the sound played when the player takes or triggers a flashbang
#[derive(Component)]
pub struct FlashbangSound;

/// How long the white flash of a flashbang lasts, in seconds
pub const FLASH_SECONDS: f32 = 0.3;

/// The white flash over the whole screen when a flashbang is triggered,
/// and how long it still lasts, in seconds
#[derive(Component, Debug)]
pub struct FlashbangFlash(pub f32);

pub struct FlashbangPlugin;

impl Plugin for FlashbangPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameMode>()
            .init_resource::<FlashbangHold>()
            .init_resource::<FlashbangTime>()
            .init_resource::<FlashbangShown>()
            .add_systems(
                Update,
                (
                    hold_space_for_flashbang.run_if(resource_exists::<Players>),
                    show_flashbang,
                    fade_flash,
                    fade_two_d_view,
                    pick_up_flashbangs
                        .run_if(in_state(AppState::Playing))
                        .run_if(resource_exists::<Players>),
                )
                    .chain(),
            );
    }
}

/// Holding the action key for 3 seconds triggers a flashbang, if the player has one
fn hold_space_for_flashbang(
    mut commands: Commands,
    asset_server: Option<Res<AssetServer>>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Option<Res<crate::controls::KeyBindings>>,
    mode: Res<GameMode>,
    state: Option<Res<State<AppState>>>,
    mut players: ResMut<Players>,
    mut hold: ResMut<FlashbangHold>,
    mut flashbang_time: ResMut<FlashbangTime>,
) {
    // In a menu screen, the player has an infinite amount of flashbangs
    let in_a_menu = state.is_some_and(|state| {
        matches!(
            state.get(),
            AppState::Menu | AppState::About | AppState::Options
        )
    });
    let action = bindings.map_or(KeyCode::Space, |bindings| {
        bindings.key(crate::controls::Action::Act)
    });
    if !keys.pressed(action) {
        hold.seconds = 0.0;
        hold.triggered = false;
        return;
    }
    hold.seconds += time.delta_secs();
    if hold.seconds >= FLASHBANG_HOLD_SECONDS && !hold.triggered {
        hold.triggered = true;
        if in_a_menu || flashbangs(&players, *mode) > 0 {
            let current = players.current;
            if !in_a_menu {
                players.flashbangs[current] -= 1;
            }
            flashbang_time.0 = FLASHBANG_SECONDS;
            bang(&mut commands, asset_server.as_deref());
        }
    }
}

/// The bang and the white flash of a flashbang
pub fn bang(commands: &mut Commands, asset_server: Option<&AssetServer>) {
    commands.spawn((
        FlashbangFlash(FLASH_SECONDS),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        GlobalZIndex(i32::MAX - 1),
    ));
    if let Some(asset_server) = asset_server {
        commands.spawn((
            FlashbangSound,
            AudioPlayer::<AudioSource>::new(asset_server.load("sounds/flashbang.ogg")),
            PlaybackSettings::DESPAWN,
        ));
    }
}

/// After triggering a flashbang, the 2D view is shown for 10 seconds: fully, then fading out
fn show_flashbang(
    time: Res<Time>,
    mut flashbang_time: ResMut<FlashbangTime>,
    mut shown: ResMut<FlashbangShown>,
) {
    flashbang_time.0 = (flashbang_time.0 - time.delta_secs()).max(0.0);
    let now = flashbang_time.0 > 0.0;
    if shown.0 != now {
        shown.0 = now;
    }
}

/// The white flash fades away quickly
fn fade_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut flashes: Query<(Entity, &mut FlashbangFlash, &mut BackgroundColor)>,
) {
    for (entity, mut flash, mut color) in &mut flashes {
        flash.0 -= time.delta_secs();
        if flash.0 <= 0.0 {
            commands.entity(entity).try_despawn();
        } else {
            color.0 = Color::WHITE.with_alpha(flash.0 / FLASH_SECONDS);
        }
    }
}

/// After a flashbang, the 2D view is shown fully for 5 seconds, then fades out gradually in 5 seconds.
/// When it is gone, its sprites are drawn fully again, for when the 2D view is shown otherwise
fn fade_two_d_view(
    flashbang_time: Res<FlashbangTime>,
    two_d_view: Option<Res<crate::developer::TwoDView>>,
    views: Query<&Children, With<crate::game::RegularView>>,
    mut sprites: Query<&mut Sprite>,
    mut faded: Local<bool>,
) {
    let alpha = if flashbang_time.0 > 0.0 && !two_d_view.is_some_and(|view| view.0) {
        (flashbang_time.0 / FLASHBANG_FADE_SECONDS).min(1.0)
    } else {
        1.0
    };
    if alpha >= 1.0 && !*faded {
        return;
    }
    *faded = alpha < 1.0;
    for children in &views {
        for child in children.iter() {
            if let Ok(mut sprite) = sprites.get_mut(child) {
                sprite.color.set_alpha(alpha);
            }
        }
    }
}

/// Spawn a flashbang, that is stationary
pub fn spawn_flashbang(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    let size = Vec2::splat(crate::level::TILE_SIZE);
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Flashbang,
        Body::new(position, size),
        Sprite {
            image: assets.flashbang.clone(),
            custom_size: Some(size),
            ..default()
        },
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// A player in Beginner mode that touches a flashbang gets one more flashbang.
/// In Expert mode, a player cannot pick up flashbangs
fn pick_up_flashbangs(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mode: Res<GameMode>,
    mut all_players: ResMut<Players>,
    players: Query<&Body, With<crate::game::Player>>,
    items: Query<(Entity, &Body), (With<Flashbang>, Without<crate::game::Player>)>,
) {
    if *mode == GameMode::Expert {
        return;
    }
    for player in &players {
        for (entity, item) in &items {
            if player.overlaps(item) {
                commands.entity(entity).try_despawn();
                let current = all_players.current;
                all_players.flashbangs[current] += 1;
                commands.spawn((
                    DespawnOnExit(AppState::Playing),
                    FlashbangSound,
                    AudioPlayer::new(assets.extra_life_sound.clone()),
                    PlaybackSettings::DESPAWN,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LevelPath;
    use crate::game::tests_support::{flat_level, set_player};
    use crate::level::{TILE_SIZE, Tile};
    use crate::test_utils::*;

    fn play() -> App {
        let mut app = test_app();
        let path = temp_level_path("flashbang");
        flat_level().save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    fn count_of_flashbangs(app: &App) -> usize {
        flashbangs(
            app.world().resource::<Players>(),
            *app.world().resource::<GameMode>(),
        )
    }

    fn shown(app: &App) -> bool {
        app.world().resource::<FlashbangShown>().0
    }

    /// Hold Space for a number of updates of 0.02 seconds
    fn hold_space(app: &mut App, updates: usize) {
        hold(app, KeyCode::Space);
        for _ in 0..updates {
            app.update();
        }
        release(app, KeyCode::Space);
        app.update();
    }

    /// Tests R4.1: The game has two modes: 'Beginner' and 'Expert'. The game starts in Beginner mode
    #[test]
    fn the_game_starts_in_beginner_mode() {
        let app = test_app();
        assert_eq!(*app.world().resource::<GameMode>(), GameMode::Beginner);
        assert_ne!(GameMode::Beginner, GameMode::Expert);
    }

    /// Tests R11.5: In Beginner mode, a player starts with 3 flashbangs.
    /// In Expert mode, the player has no flashbangs and cannot pick up flashbangs
    #[test]
    fn a_player_starts_with_3_flashbangs_in_beginner_mode_and_none_in_expert_mode() {
        let mut app = play();
        assert_eq!(count_of_flashbangs(&app), START_FLASHBANGS);
        assert_eq!(START_FLASHBANGS, 3);
        app.insert_resource(GameMode::Expert);
        assert_eq!(count_of_flashbangs(&app), 0);
        // A flashbang cannot be picked up
        let player = player_position(&mut app);
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_flashbang(&mut app.world_mut().commands(), &assets, player);
        app.world_mut().flush();
        app.update();
        assert_eq!(count::<Flashbang>(&mut app), 1);
        assert_eq!(
            app.world().resource::<Players>().flashbangs[0],
            START_FLASHBANGS
        );
        // Nor triggered
        hold_space(&mut app, 200);
        assert!(!shown(&app));
    }

    fn player_position(app: &mut App) -> Vec2 {
        app.world_mut()
            .query_filtered::<&Body, With<crate::game::Player>>()
            .single(app.world())
            .unwrap()
            .position
    }

    /// Tests R11.6: A crate with a flashbang creates a flashbang.
    /// A player in Beginner mode that touches a flashbang gets one more flashbang.
    /// Each level has 2 crates with a flashbang, of the second kind, in its ground
    #[test]
    fn a_flashbang_gives_one_more_flashbang() {
        // Standing on a crate with a flashbang and pressing Down
        let mut level = flat_level();
        level.set_tile(2, 13, Tile::FlashbangBlockUp);
        let mut app = test_app();
        let path = temp_level_path("flashbang_block");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        for _ in 0..30 {
            app.update();
        }
        press(&mut app, KeyCode::ArrowDown);
        app.update();
        // The flashbang appears above it, where the player takes it at once
        assert_eq!(count::<Flashbang>(&mut app), 0);
        assert_eq!(count_of_flashbangs(&app), START_FLASHBANGS + 1);
        assert_eq!(count::<FlashbangSound>(&mut app), 1);
        // A flashbang somewhere else stays where it is
        let assets = app.world().resource::<GameAssets>().clone();
        let start = Vec2::new(20.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        spawn_flashbang(&mut app.world_mut().commands(), &assets, start);
        app.world_mut().flush();
        for _ in 0..30 {
            app.update();
        }
        let item = *app
            .world_mut()
            .query_filtered::<&Body, With<Flashbang>>()
            .single(app.world())
            .unwrap();
        assert_eq!(item.position, start);
        set_player(&mut app, start + Vec2::new(0.0, 8.0), Vec2::ZERO);
        app.update();
        assert_eq!(count_of_flashbangs(&app), START_FLASHBANGS + 2);
        // Each level has 2 crates with a flashbang
        for number in 1..=crate::level::LEVEL_COUNT {
            let level = crate::level::Level::load(crate::level::level_path(number)).unwrap();
            assert_eq!(
                level.find(Tile::FlashbangBlockUp).len(),
                2,
                "level {number}"
            );
        }
    }

    /// Tests R11.7: A flashbang is triggered by holding the action key for 3 seconds, in the game
    /// and in any menu
    /// Tests R11.7.3: When a flashbang is triggered, [the 2D view](#7-the-2d-view) is shown for 5
    /// seconds, after which it fades out gradually, in 5 seconds
    /// Tests R11.7.4: In the game, triggering a flashbang uses it up
    /// Tests R11.7.5: A player without flashbangs cannot trigger a flashbang
    #[test]
    fn holding_space_for_3_seconds_triggers_a_flashbang() {
        let mut app = play();
        // Holding it shorter does nothing
        hold_space(&mut app, 100);
        assert!(!shown(&app));
        assert_eq!(count_of_flashbangs(&app), 3);
        // Holding it for 3 seconds shows the 2D view
        hold(&mut app, KeyCode::Space);
        for _ in 0..151 {
            app.update();
        }
        assert!(shown(&app));
        assert_eq!(count_of_flashbangs(&app), 2);
        // Holding it longer does not use up another
        for _ in 0..100 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        assert_eq!(count_of_flashbangs(&app), 2);
        // The 2D view is shown fully for 5 seconds, then fades out in 5 seconds
        let tile_alpha = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Sprite, With<crate::assets::TileCell>>()
                .iter(app.world())
                .map(|sprite| sprite.color.alpha())
                .fold(0.0, f32::max)
        };
        // 2 + 2 seconds after it was triggered
        for _ in 0..100 {
            app.update();
        }
        assert!((tile_alpha(&mut app) - 1.0).abs() < 0.001);
        // 7.5 seconds after it was triggered: halfway fading out
        for _ in 0..175 {
            app.update();
        }
        let alpha = tile_alpha(&mut app);
        assert!(alpha > 0.3 && alpha < 0.7, "{alpha}");
        // 10 seconds after it was triggered, the 2D view is hidden again
        for _ in 0..130 {
            app.update();
        }
        assert!(!shown(&app));
        // The 2D view is shown in the game
        hold_space(&mut app, 151);
        let visibility = *app
            .world_mut()
            .query_filtered::<&Visibility, With<crate::game::RegularView>>()
            .single(app.world())
            .unwrap();
        assert_eq!(visibility, Visibility::Inherited);
        // Without flashbangs, nothing happens
        app.world_mut().resource_mut::<Players>().flashbangs[0] = 0;
        for _ in 0..550 {
            app.update();
        }
        hold_space(&mut app, 200);
        assert!(!shown(&app));
        // In a menu too
        let mut app = test_app();
        hold_space(&mut app, 151);
        assert!(shown(&app));
    }

    /// Tests R11.7.1: when a flashbang is triggered, a sound is played and the screen flashes white,
    /// after which the 2D view is shown
    #[test]
    fn a_flashbang_flashes_white_and_the_two_d_view_fades_away() {
        let mut app = play();
        hold(&mut app, KeyCode::Space);
        for _ in 0..151 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        assert!(shown(&app));
        assert_eq!(count::<FlashbangSound>(&mut app), 1);
        assert_eq!(count::<FlashbangFlash>(&mut app), 1);
        let flash_alpha = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&BackgroundColor, With<FlashbangFlash>>()
                .single(app.world())
                .unwrap()
                .0
                .alpha()
        };
        let first = flash_alpha(&mut app);
        app.update();
        assert!(flash_alpha(&mut app) < first);
        // The flash is gone soon
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(count::<FlashbangFlash>(&mut app), 0);
        assert!(shown(&app));
    }

    /// Tests R13.1.4: In each menu screen, the player can use a flashbang
    /// Tests R11.7.2: a flashbang can also be triggered in the 'About' screen, as in the main menu
    #[test]
    fn a_flashbang_can_be_triggered_in_the_about_screen() {
        for menu in [AppState::Menu, AppState::About, AppState::Options] {
            let mut app = test_app();
            if menu != AppState::Menu {
                go_to(&mut app, menu);
            }
            hold_space(&mut app, 151);
            assert!(shown(&app), "{menu:?}");
            assert_eq!(state(&app), menu);
        }
    }

    /// Tests R13.1.5: In each menu screen, the player has an infinite amount of flashbangs
    #[test]
    fn menu_screens_have_infinite_flashbangs() {
        for menu in [AppState::Menu, AppState::About, AppState::Options] {
            let mut app = test_app();
            if menu != AppState::Menu {
                go_to(&mut app, menu);
            }
            // Also without flashbangs, and also in Expert mode
            app.insert_resource(GameMode::Expert);
            app.world_mut().resource_mut::<Players>().flashbangs = [0, 0];
            hold_space(&mut app, 151);
            assert!(shown(&app), "{menu:?}");
            assert_eq!(app.world().resource::<Players>().flashbangs, [0, 0]);
        }
    }
}
