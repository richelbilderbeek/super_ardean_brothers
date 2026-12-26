//! Playing a level.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-21_screens/game.png" alt="Game screen" width="384">
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-21_screens/dying.png" alt="Dying" width="384">
//! <img src="https://richelbilderbeek.github.io/punl/images/two_d_view.png" alt="The 2D view" width="384">
//!
//! The sprites:
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/cross.svg" alt="cross" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/extra_life.svg" alt="extra_life" width="48">

use crate::MainCamera;
use crate::app_state::{AppState, escape_to_menu, screen};
use crate::assets::{GameAssets, TileCell, refresh_tiles, spawn_tiles, sprite_of, track_frame};
use crate::controls::{Action, KeyBindings};
use crate::developer::TwoDView;
use crate::enemies::{EnemyKind, enemies_in, spawn_enemy};
use crate::level::{LEVEL_COUNT, Level, TILE_SIZE, Tile, level_path, menu_level_path};
use crate::level_start::go_to_level_of;
use crate::music::Music;
use crate::physics::{
    BOUNCE_SPEED, Body, Contact, Controls, apply_controls, contact, tile_center, walk_step,
};
use crate::plant_enemy::{PLANT_HEIGHT, PLANT_SHY_DISTANCE, PLANT_WIDTH, PlantEnemy, plants_in};
use crate::players::Players;
use crate::svg::outlined_text;
use bevy::prelude::*;
use std::path::PathBuf;

/// The width of the visible part of a level, in pixels, as in a famous platform game
pub const VIEW_WIDTH: f32 = 256.0;
/// The height of the visible part of a level, in pixels, as in a famous platform game
pub const VIEW_HEIGHT: f32 = 240.0;
/// Enemies start moving when they are this close to the player, in pixels
pub const ACTIVATION_DISTANCE: f32 = VIEW_WIDTH;
/// A player or enemy below this height has fallen into a pit, in pixels
pub const DEATH_HEIGHT: f32 = -2.0 * TILE_SIZE;
/// The longest time step used, in seconds, to prevent moving through walls
pub const MAX_DELTA_SECONDS: f32 = 1.0 / 30.0;
/// The size of a player, an nsana: 1 block wide and 2 blocks high, in pixels
pub const PLAYER_SIZE: Vec2 = Vec2::new(TILE_SIZE, 2.0 * TILE_SIZE);
/// The zoom at the start: the player fills half of the height of the screen
pub const DEFAULT_ZOOM: f32 = 2.0 * PLAYER_SIZE.y / VIEW_HEIGHT;
/// The zoom in debug mode, as in a famous platform game:
/// in a 768 x 720 window, the screen is about 20 blocks wide
pub const REGULAR_ZOOM: f32 = 20.0 * TILE_SIZE * 720.0 / 768.0 / VIEW_HEIGHT;
/// How much one zoom step changes the size of what is shown
pub const ZOOM_STEP: f32 = 1.25;
/// The smallest zoom: things are shown at most this many times bigger
pub const MIN_ZOOM: f32 = DEFAULT_ZOOM / 4.0;
/// The biggest zoom: things are shown at most this many times smaller
pub const MAX_ZOOM: f32 = 4.0;

/// Everything that is not shown in the Ardean View: the tiles and the enemies.
/// It is only shown in debug mode
#[derive(Component)]
pub struct RegularView;

/// The player
#[derive(Component, Debug, Default)]
pub struct Player {
    pub on_ground: bool,
}

/// The track of the player or an item, which turns when it moves
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Track {
    /// How far the track moved clockwise, in pixels
    pub distance: f32,
}

/// How long the regular view is shown after the player died, in seconds
pub const DEATH_SECONDS: f32 = 5.0;
/// How long the player is invincible after being hit while big, in seconds
pub const INVINCIBLE_SECONDS: f32 = 5.0;
/// How long the player is shown or hidden while flickering, in seconds
pub const FLICKER_SECONDS: f32 = 0.1;
/// The text shown when the player died
/// The text shown when the player died, in a language
#[must_use]
pub fn death_text(language: crate::locale::Language) -> String {
    crate::locale::tr(language, "you-died")
}

/// The player died: the time until the level restarts
#[derive(Resource, Debug)]
pub struct Death(pub Timer);

impl Death {
    #[must_use]
    pub fn new() -> Self {
        Death(Timer::from_seconds(DEATH_SECONDS, TimerMode::Once))
    }
}

impl Default for Death {
    fn default() -> Self {
        Death::new()
    }
}

/// How long the song plays after a level is cleared, in seconds
pub const LEVEL_CLEARED_SECONDS: f32 = 5.0;

/// The level is cleared: the time until the next screen
#[derive(Resource, Debug)]
pub struct LevelCleared(pub Timer);

impl LevelCleared {
    #[must_use]
    pub fn new() -> Self {
        LevelCleared(Timer::from_seconds(LEVEL_CLEARED_SECONDS, TimerMode::Once))
    }
}

impl Default for LevelCleared {
    fn default() -> Self {
        LevelCleared::new()
    }
}

/// Marks the song played when a level is cleared
#[derive(Component)]
pub struct LevelClearedMusic;

/// Marks the text shown when the player died
#[derive(Component)]
pub struct DeathText;

/// Marks the song played when the player died
#[derive(Component)]
pub struct DeathMusic;

/// The player touched something that hurts, see `hurt_players`
#[derive(Component)]
pub struct Hurt;

/// Marks the sound played when the player jumps on an enemy
#[derive(Component)]
pub struct StompSound;

/// Marks the sound played when the player takes a cross and gets thick skin
#[derive(Component)]
pub struct GrowSound;

/// Marks the sound played when the player is hit, yet invincible
#[derive(Component)]
pub struct HitSound;

/// The player cannot be hurt: the time until it can be hurt again
#[derive(Component, Debug)]
pub struct Invincible(pub Timer);

/// A cross: an item that comes out of a crate. It does not move.
/// When the player touches it, the player gets thick skin
#[derive(Component, Debug)]
pub struct Cross;

/// The level, at the top right of the game screen
#[derive(Component)]
pub struct LevelText;

/// The lives left, at the bottom left of the game screen
#[derive(Component)]
pub struct LivesDisplay;

/// The control keys at the bottom left of the game screen: Escape, left and right
#[derive(Component)]
pub struct ControlKeys;

/// The color of the image of a control key that is active: pressed or clicked
pub const ACTIVE_KEY_COLOR: Color = Color::srgb(1.0, 0.8, 0.2);

/// The control keys at the bottom right of the game screen: the action key, up and down
#[derive(Component)]
pub struct JumpKey;

/// The image of a control key, for an action
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ControlKey(pub Action);

/// The image of the Escape key, above the left and right keys
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct EscapeKey;

/// The height of the image of a control key, in pixels
pub const CONTROL_KEY_SIZE: f32 = 24.0;

/// The top of the level text at the top right of the game screen, in pixels
pub const HUD_TOP: f32 = 28.0;
/// The height of a row of the level, the lives and the flashbangs at the top right, in pixels
pub const HUD_ROW: f32 = 44.0;

/// The height of the images of the left, right, up and down keys: twice as big as the other keys,
/// to be easy to press on a tablet
pub const BIG_CONTROL_KEY_SIZE: f32 = 2.0 * CONTROL_KEY_SIZE + 8.0;

/// The empty space between the key on top and the row of big keys, in pixels
pub const CONTROL_KEY_GAP: f32 = 16.0;

/// The node of the image of a key, as big as that image
fn key_node(image: &Image) -> Node {
    let size = image.size_f32();
    Node {
        width: px(size.x),
        height: px(size.y),
        ..default()
    }
}

/// A corner with control keys: a column with a key on top, some empty space, then a row of big keys
fn control_key_corner(left: bool) -> Node {
    Node {
        position_type: PositionType::Absolute,
        bottom: px(4),
        left: if left { px(4) } else { Val::Auto },
        right: if left { Val::Auto } else { px(4) },
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(CONTROL_KEY_GAP),
        ..default()
    }
}

/// Show the control keys, only as the images of those keys, so that the game can be played on a tablet:
/// at the bottom left, the Escape key above the left and right keys;
/// at the bottom right, the action key above the up and down keys.
/// Pressing these does the same as pressing the keys
fn spawn_control_keys(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    bindings: &KeyBindings,
    state: AppState,
) {
    let mut key = |action: Action, size: f32| {
        let image = crate::key_text::key_image(bindings.key(action), size);
        let node = key_node(&image);
        (
            ControlKey(action),
            bevy::ui_widgets::Button,
            ImageNode::new(images.add(image)),
            node,
        )
    };
    let (left, right) = (
        key(Action::Left, BIG_CONTROL_KEY_SIZE),
        key(Action::Right, BIG_CONTROL_KEY_SIZE),
    );
    let (up, down) = (
        key(Action::Up, BIG_CONTROL_KEY_SIZE),
        key(Action::Down, BIG_CONTROL_KEY_SIZE),
    );
    let act = key(Action::Act, CONTROL_KEY_SIZE);
    let escape_image = crate::key_text::key_image(KeyCode::Escape, CONTROL_KEY_SIZE);
    let escape = (
        EscapeKey,
        bevy::ui_widgets::Button,
        key_node(&escape_image),
        ImageNode::new(images.add(escape_image)),
    );
    let row = || Node {
        flex_direction: FlexDirection::Row,
        column_gap: px(8),
        ..default()
    };
    commands.spawn((
        DespawnOnExit(state),
        ControlKeys,
        control_key_corner(true),
        children![escape, (row(), children![left, right])],
    ));
    commands.spawn((
        DespawnOnExit(state),
        JumpKey,
        control_key_corner(false),
        children![act, (row(), children![up, down])],
    ));
}

/// The control keys are shown in the game and in the menu screens
fn shows_control_keys(state: Res<State<AppState>>) -> bool {
    matches!(
        state.get(),
        AppState::Playing | AppState::Menu | AppState::About | AppState::Options
    )
}

/// In the menu screens, the control keys are shown as in the game
fn spawn_menu_control_keys(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    bindings: Res<KeyBindings>,
    state: Res<State<AppState>>,
) {
    spawn_control_keys(&mut commands, &mut images, &bindings, *state.get());
}

/// A control key that is active, as it is pressed on the keyboard or clicked, is highlighted
fn highlight_active_keys(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    mut control_keys: Query<(&ControlKey, &mut ImageNode)>,
    mut escape_keys: Query<&mut ImageNode, (With<EscapeKey>, Without<ControlKey>)>,
) {
    let color = if keys.pressed(KeyCode::Escape) {
        ACTIVE_KEY_COLOR
    } else {
        Color::WHITE
    };
    for mut image in &mut escape_keys {
        if image.color != color {
            image.color = color;
        }
    }
    for (control_key, mut image) in &mut control_keys {
        let color = if keys.pressed(bindings.key(control_key.0)) {
            ACTIVE_KEY_COLOR
        } else {
            Color::WHITE
        };
        if image.color != color {
            image.color = color;
        }
    }
}

/// Playing with a gamepad, and showing the 2D view sprites in the 2D view
pub struct GamepadAnd2dViewPlugin;

impl Plugin for GamepadAnd2dViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            press_gamepad_keys.after(bevy::input::InputSystems),
        )
        .add_systems(PostUpdate, use_2d_view_sprites);
    }
}

/// Does a sprite have a version for the 2D view, which also shows its insides?
/// Every sprite that the Ardean View sees has one, see `assets/sprites_2d`.
/// The map of the continent and the houses are not seen by the Ardean View
#[must_use]
pub fn has_a_2d_view_version(path: &str) -> bool {
    path.strip_prefix("sprites/")
        .and_then(|name| name.strip_suffix(".svg"))
        .is_some_and(|name| name != "arde" && !name.starts_with("house_"))
}

/// The 2D view shows the versions of the sprites for the 2D view, which also show their insides.
/// The Ardean View only uses the outlines, see `crate::ardean_view`
pub fn use_2d_view_sprites(
    asset_server: Res<AssetServer>,
    mut sprites: Query<&mut Sprite, (Changed<Sprite>, Without<crate::opening::Balloon>)>,
) {
    for mut sprite in &mut sprites {
        let Some(path) = sprite.image.path().map(ToString::to_string) else {
            continue;
        };
        if has_a_2d_view_version(&path) {
            sprite.image = asset_server.load(path.replacen("sprites/", "sprites_2d/", 1));
        }
    }
}

/// Pressing the image of a control key, with a mouse or on a touch screen,
/// does the same as pressing that key on a keyboard
fn press_control_keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    control_keys: Query<(&ControlKey, Has<bevy::ui::Pressed>)>,
    escape_keys: Query<Has<bevy::ui::Pressed>, With<EscapeKey>>,
    mut held: Local<Vec<Action>>,
    mut escape_held: Local<bool>,
) {
    let escape_pressed = escape_keys.iter().any(|pressed| pressed);
    if escape_pressed && !*escape_held {
        keys.press(KeyCode::Escape);
    } else if !escape_pressed && *escape_held {
        keys.release(KeyCode::Escape);
    }
    *escape_held = escape_pressed;
    for (control_key, pressed) in &control_keys {
        let action = control_key.0;
        let key = bindings.key(action);
        let was_held = held.contains(&action);
        if pressed && !was_held {
            keys.press(key);
            held.push(action);
        } else if !pressed && was_held {
            keys.release(key);
            held.retain(|other| *other != action);
        }
    }
}

/// How far an analog stick must be pushed to count as pressing a direction,
/// so that a gamepad lying on a table does not move the player
pub const STICK_DEAD_ZONE: f32 = 0.5;

/// The actions that a gamepad presses: the D-pad and the left stick for the directions,
/// the lower face button (A on most gamepads) for the action key
fn gamepad_actions(gamepad: &bevy::input::gamepad::Gamepad) -> Vec<Action> {
    use bevy::input::gamepad::GamepadButton;
    let stick = gamepad.left_stick();
    [
        (
            Action::Left,
            GamepadButton::DPadLeft,
            stick.x < -STICK_DEAD_ZONE,
        ),
        (
            Action::Right,
            GamepadButton::DPadRight,
            stick.x > STICK_DEAD_ZONE,
        ),
        (Action::Up, GamepadButton::DPadUp, stick.y > STICK_DEAD_ZONE),
        (
            Action::Down,
            GamepadButton::DPadDown,
            stick.y < -STICK_DEAD_ZONE,
        ),
        (Action::Act, GamepadButton::South, false),
    ]
    .into_iter()
    .filter(|&(_, button, stick)| stick || gamepad.pressed(button))
    .map(|(action, _, _)| action)
    .collect()
}

/// Pressing a button of a gamepad does the same as pressing the key of that action on a
/// keyboard. The Start button does the same as Escape
fn press_gamepad_keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    gamepads: Query<&bevy::input::gamepad::Gamepad>,
    mut held: Local<Vec<Action>>,
    mut start_held: Local<bool>,
) {
    let actions: Vec<Action> = gamepads.iter().flat_map(gamepad_actions).collect();
    for action in Action::ALL {
        let key = bindings.key(action);
        let pressed = actions.contains(&action);
        let was_held = held.contains(&action);
        if pressed && !was_held {
            keys.press(key);
            held.push(action);
        } else if !pressed && was_held {
            keys.release(key);
            held.retain(|other| *other != action);
        }
    }
    let start = gamepads
        .iter()
        .any(|gamepad| gamepad.pressed(bevy::input::gamepad::GamepadButton::Start));
    if start && !*start_held {
        keys.press(KeyCode::Escape);
    } else if !start && *start_held {
        keys.release(KeyCode::Escape);
    }
    *start_held = start;
}

/// The number of lives left, followed by an 'x'
#[derive(Component)]
pub struct LivesText;

/// The smaller image of the player, after the number of lives
#[derive(Component)]
pub struct LivesImage;

/// The flashbangs of the player, at the bottom right of the game screen, in Beginner mode
#[derive(Component)]
pub struct FlashbangDisplay;

/// The number of flashbangs, followed by an 'x'
#[derive(Component)]
pub struct FlashbangText;

/// The text of the flashbangs: their number and an 'x'
fn flashbang_text(players: &Players) -> String {
    format!(
        "{}x",
        crate::flashbang::flashbangs(players, crate::flashbang::GameMode::Beginner)
    )
}

/// In developer mode, F5 gives the player an extra life, an extra flashbang and an extra key
fn developer_extra_life(keys: Res<ButtonInput<KeyCode>>, mut players: ResMut<Players>) {
    if keys.just_pressed(KeyCode::F5) {
        let current = players.current;
        players.lives[current] += 1;
        players.flashbangs[current] += 1;
        // A key is kept per level: take the first level without a key
        let level = (1..).find(|level| !players.keys[current].contains(level));
        players.keys[current].extend(level);
    }
}

/// The text of the lives left: their number and an 'x'
fn lives_text(players: &Players) -> String {
    format!("{}x", players.lives())
}

/// Show the level at the top right of the game screen,
/// and the lives left at the bottom left
#[allow(clippy::too_many_arguments)]
fn spawn_hud(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    players: Res<Players>,
    level_number: Res<LevelNumber>,
    mode: Option<Res<crate::flashbang::GameMode>>,
    bindings: Res<KeyBindings>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    language: Res<crate::locale::Language>,
) {
    spawn_control_keys(&mut commands, &mut images, &bindings, AppState::Playing);
    // In Beginner mode, the flashbangs at the top right, below the lives.
    // In Expert mode and in the tutorial, these are never shown
    if tutorial.is_none() && mode.is_none_or(|mode| *mode == crate::flashbang::GameMode::Beginner) {
        let text = outlined_text(&mut images, &flashbang_text(&players), 32.0);
        commands
            .spawn((
                DespawnOnExit(AppState::Playing),
                FlashbangDisplay,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(HUD_TOP + 2.0 * HUD_ROW),
                    right: px(12),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    ..default()
                },
            ))
            .with_children(|row| {
                row.spawn((FlashbangText, text));
                row.spawn((
                    ImageNode::new(asset_server.load("sprites/flashbang.svg")),
                    Node {
                        width: px(32),
                        height: px(32),
                        ..default()
                    },
                ));
            });
    }
    // In the tutorial, the level and the lives are not shown
    if tutorial.is_some() {
        return;
    }
    let level = crate::locale::text(
        *language,
        "level",
        &[("level", &crate::players::level_name(level_number.0))],
    );
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        LevelText,
        outlined_text(&mut images, &level, 32.0),
        Node {
            position_type: PositionType::Absolute,
            top: px(HUD_TOP),
            right: px(12),
            ..default()
        },
    ));
    let lives = outlined_text(&mut images, &lives_text(&players), 32.0);
    let sprite = asset_server.load(format!("sprites/player_{}.svg", players.number()));
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            LivesDisplay,
            Node {
                position_type: PositionType::Absolute,
                top: px(HUD_TOP + HUD_ROW),
                right: px(12),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn((LivesText, lives));
            row.spawn((
                LivesImage,
                ImageNode::new(sprite),
                Node {
                    width: px(32),
                    height: px(32),
                    ..default()
                },
            ));
        });
}

/// The number of lives left changes, for example after taking an extra life,
/// and so does the number of flashbangs
fn update_lives_text(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    players: Res<Players>,
    texts: Query<
        (Entity, &crate::svg::OutlinedText, Has<FlashbangText>),
        Or<(With<LivesText>, With<FlashbangText>)>,
    >,
) {
    for (entity, shown, is_flashbang) in &texts {
        let text = if is_flashbang {
            flashbang_text(&players)
        } else {
            lives_text(&players)
        };
        if shown.0 != text {
            commands
                .entity(entity)
                .try_insert(outlined_text(&mut images, &text, 32.0));
        }
    }
}

/// A walking enemy
#[derive(Component, Debug)]
pub struct WalkEnemy {
    /// -1.0 for walking left, 1.0 for walking right
    pub direction: f32,
    /// The type of walker enemy, by its spikes
    pub kind: crate::walkers::WalkerKind,
}

/// The level being played
#[derive(Resource, Debug, Clone)]
pub struct CurrentLevel(pub Level);

/// The path of the level to play. For now, only level 1 can be reached.
#[derive(Resource, Debug, Clone)]
pub struct LevelPath(pub PathBuf);

impl Default for LevelPath {
    fn default() -> Self {
        LevelPath(PathBuf::from(level_path(1)))
    }
}

/// The number of the level that is played, from 1 to `LEVEL_COUNT`
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelNumber(pub usize);

impl Default for LevelNumber {
    fn default() -> Self {
        LevelNumber(1)
    }
}

pub struct GamePlayPlugin;

impl Plugin for GamePlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelPath>()
            .init_resource::<LevelNumber>()
            .add_systems(OnEnter(AppState::Menu), start_again_at_level_1)
            .add_systems(OnEnter(AppState::Playing), (setup_level, spawn_hud))
            .add_systems(OnEnter(AppState::Menu), spawn_menu_control_keys)
            .add_systems(OnEnter(AppState::About), spawn_menu_control_keys)
            .add_systems(OnEnter(AppState::Options), spawn_menu_control_keys)
            .add_systems(
                PreUpdate,
                press_control_keys
                    .after(bevy::input::InputSystems)
                    .run_if(shows_control_keys),
            )
            .add_systems(Update, highlight_active_keys.run_if(shows_control_keys))
            .add_systems(
                Update,
                (
                    developer_extra_life
                        .run_if(in_state(AppState::Playing))
                        .run_if(crate::developer::in_developer_mode),
                    update_lives_text
                        .run_if(in_state(AppState::Playing))
                        .run_if(resource_changed::<Players>),
                )
                    .chain(),
            )
            .add_systems(OnExit(AppState::Playing), remove_level)
            // A menu screen shows its level as soon as the images of the game are loaded
            .add_systems(
                Update,
                setup_menu_level
                    .run_if(in_a_menu)
                    .run_if(not(resource_exists::<CurrentLevel>))
                    .run_if(resource_exists::<GameAssets>),
            )
            .add_systems(OnExit(AppState::Menu), remove_level)
            .add_systems(OnExit(AppState::About), remove_level)
            .add_systems(OnExit(AppState::Options), remove_level)
            .add_systems(OnExit(AppState::Opening), remove_level)
            .add_systems(
                Update,
                (
                    (
                        player_controls,
                        trigger_question_blocks_up,
                        move_player,
                        extra_life_contacts,
                        enemy_contacts,
                        hurt_players,
                        cross_contacts,
                        check_fall,
                        check_finish,
                    )
                        .chain()
                        .run_if(not(resource_exists::<crate::houses::InHouse>))
                        .run_if(not(resource_exists::<Death>))
                        .run_if(not(resource_exists::<LevelCleared>)),
                    (
                        start_dying.run_if(resource_added::<Death>),
                        wait_after_death.run_if(resource_exists::<Death>),
                        flicker_while_invincible,
                        start_level_cleared.run_if(resource_added::<LevelCleared>),
                        wait_after_level_cleared.run_if(resource_exists::<LevelCleared>),
                    ),
                    (
                        drive_track,
                        zoom.run_if(crate::developer::in_developer_mode),
                        escape_to_menu,
                    ),
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<CurrentLevel>),
            )
            // What happens in every screen that shows a level
            .add_systems(
                Update,
                (
                    (
                        (
                            (move_walk_enemies, crate::walkers::walk_over_each_other).chain(),
                            move_plants,
                        ),
                        plants_push_enemies,
                    )
                        .chain()
                        .run_if(not(resource_exists::<crate::houses::InHouse>))
                        .run_if(not(resource_exists::<Death>))
                        .run_if(not(resource_exists::<LevelCleared>)),
                    update_tile_sprites.run_if(resource_exists_and_changed::<CurrentLevel>),
                    sync_transforms,
                    follow_player,
                    zoom_for_two_d_view,
                    show_regular_view,
                    show_player_insides,
                    put_items_in_regular_view,
                )
                    .chain()
                    // The camera follows the player after the player moved
                    .after(move_player)
                    .run_if(in_a_scene)
                    .run_if(resource_exists::<CurrentLevel>),
            );
    }
}

/// Load the level, spawn the player, the enemies and the tiles
/// The screens that show a level: the game, the menu screens and the opening sequence.
/// In the menu screens, the character is invisible and flies
pub const SCENES: [AppState; 5] = [
    AppState::Playing,
    AppState::Menu,
    AppState::About,
    AppState::Options,
    AppState::Opening,
];

/// Is a level shown in the current screen?
#[must_use]
pub fn in_a_scene(state: Option<Res<State<AppState>>>) -> bool {
    state.is_some_and(|state| SCENES.contains(state.get()))
}

fn setup_level(
    mut commands: Commands,
    level_path: Res<LevelPath>,
    assets: Res<GameAssets>,
    players: Option<Res<Players>>,
    number: Res<LevelNumber>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    // A player that finished the previous level with thick skin keeps it
    let thick_skin = players.is_some_and(|players| players.thick_skin[players.current]);
    match Level::load(&level_path.0) {
        Ok(level) => {
            let city = crate::houses::is_city(number.0);
            spawn_level(
                &mut commands,
                &assets,
                level,
                AppState::Playing,
                false,
                city,
            );
            if thick_skin {
                commands.queue(|world: &mut World| {
                    let mut query = world.query_filtered::<Entity, With<Player>>();
                    let players: Vec<Entity> = query.iter(world).collect();
                    for player in players {
                        world.entity_mut(player).insert(ThickSkin);
                    }
                });
            }
        }
        Err(error) => {
            error!("Cannot load level {}: {error}", level_path.0.display());
            next_state.set(AppState::Menu);
        }
    }
}

/// The menu screens, and the names of their levels
pub const MENU_SCENES: [(AppState, &str); 3] = [
    (AppState::Menu, "menu"),
    (AppState::About, "about"),
    (AppState::Options, "controls"),
];

/// Is a menu screen shown?
#[must_use]
pub fn in_a_menu(state: Option<Res<State<AppState>>>) -> bool {
    state.is_some_and(|state| MENU_SCENES.iter().any(|(menu, _)| menu == state.get()))
}

/// Show the level of a menu screen, seen by an invisible, flying character
fn setup_menu_level(mut commands: Commands, assets: Res<GameAssets>, state: Res<State<AppState>>) {
    for (menu, name) in MENU_SCENES {
        if menu == *state.get() {
            let level =
                Level::load(menu_level_path(name)).expect("The menu levels are part of the game");
            spawn_level(&mut commands, &assets, level, menu, true, false);
        }
    }
}

/// Show a level, in a screen. A flying character is invisible, and does not move
pub fn spawn_level(
    commands: &mut Commands,
    assets: &GameAssets,
    mut level: Level,
    state: AppState,
    flying: bool,
    city: bool,
) {
    let regular_view = commands
        .spawn((
            DespawnOnExit(state),
            RegularView,
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    for (column, row) in level.find(Tile::PlayerStart) {
        // The feet of the player are at the bottom of its start tile
        let start =
            tile_center(&level, column, row) + Vec2::new(0.0, (PLAYER_SIZE.y - TILE_SIZE) / 2.0);
        let player = commands
            .spawn((
                DespawnOnExit(state),
                Player::default(),
                Track::default(),
                Body::new(start, PLAYER_SIZE),
                Sprite {
                    custom_size: Some(PLAYER_SIZE),
                    ..sprite_of(&assets.player_frames[0])
                },
                Transform::from_translation(start.extend(2.0)),
                children![(
                    PlayerInsides,
                    Sprite {
                        custom_size: Some(PLAYER_SIZE),
                        ..sprite_of(&assets.player_insides[0])
                    },
                    // Below the outline of the player
                    Transform::from_xyz(0.0, 0.0, -0.01),
                    Visibility::Hidden,
                )],
            ))
            .id();
        if flying {
            commands
                .entity(player)
                .try_insert((Flying, Visibility::Hidden));
        }
        level.set_tile(column, row, Tile::Empty);
    }
    crate::mobs::spawn_mobs(commands, assets, &mut level, regular_view, state);
    crate::zar_hyet::spawn_zar_hyets(commands, assets, &mut level, regular_view, state);
    for (column, row) in level.find(Tile::Nsana) {
        let nsana = crate::nsana::spawn_nsana(commands, assets, tile_center(&level, column, row));
        commands
            .entity(nsana)
            .try_insert((ChildOf(regular_view), DespawnOnExit(state)));
        level.set_tile(column, row, Tile::Empty);
    }
    for (kind, position) in enemies_in(&level) {
        let enemy = spawn_enemy(commands, assets, kind, position);
        commands
            .entity(enemy)
            .try_insert((ChildOf(regular_view), DespawnOnExit(state)));
    }
    // The tiles of enemies are gone: a balat_srar and a Mil Dwili were in water,
    // a Tahti Neml in the ground
    for kind in EnemyKind::ALL {
        let left = if matches!(kind, EnemyKind::BalatSrar | EnemyKind::MilDwili) {
            Tile::Water
        } else if kind == EnemyKind::TahtiNeml {
            // A Tahti Neml burrows in the ground
            Tile::Ground
        } else {
            Tile::Empty
        };
        for (column, row) in level.find(kind.tile()) {
            level.set_tile(column, row, left);
        }
    }
    for (x, block_top) in plants_in(&level) {
        let plant = PlantEnemy::new(block_top);
        let center = plant.center(x);
        commands.spawn((
            DespawnOnExit(state),
            ChildOf(regular_view),
            Body::new(center, Vec2::new(PLANT_WIDTH, PLANT_HEIGHT)),
            Sprite {
                image: assets.plant_enemy.clone(),
                custom_size: Some(Vec2::new(PLANT_WIDTH, PLANT_HEIGHT)),
                ..default()
            },
            Transform::from_translation(center.extend(0.5)),
            plant,
        ));
    }
    spawn_tiles(commands, &level, assets, regular_view);
    if state == AppState::Playing {
        crate::houses::spawn_houses(commands, assets, &level, city, regular_view);
    }
    commands.insert_resource(CurrentLevel(level));
}

/// The character of a menu screen: invisible, and flying
#[derive(Component)]
pub struct Flying;

fn remove_level(mut commands: Commands) {
    commands.remove_resource::<CurrentLevel>();
    commands.remove_resource::<Death>();
    commands.remove_resource::<LevelCleared>();
    commands.remove_resource::<crate::houses::InHouse>();
}

/// The controls from the keys pressed
#[must_use]
pub fn read_controls(keys: &ButtonInput<KeyCode>, bindings: &KeyBindings) -> Controls {
    Controls {
        left: keys.pressed(bindings.key(Action::Left)),
        right: keys.pressed(bindings.key(Action::Right)),
        jump: keys.pressed(bindings.key(Action::Up)),
        down: keys.pressed(bindings.key(Action::Down)),
    }
}

fn player_controls(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    level_number: Res<LevelNumber>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    mut players: Query<(
        &mut Body,
        &Player,
        Has<crate::tahti_neml::Poisoned>,
        Has<crate::balat_srar::Energized>,
        Has<crate::nsana::Ducking>,
    )>,
) {
    let controls = read_controls(&keys, &bindings);
    let wind = crate::wind::wind_of(level_number.0, tutorial.is_some());
    for (mut body, player, poisoned, energized, ducking) in &mut players {
        // A main character that ducks can only wait, or use a flashbang
        if ducking {
            body.velocity.x = 0.0;
            continue;
        }
        apply_controls(&mut body.velocity, controls, player.on_ground);
        // The poison of a Tahti Neml makes the player slower
        if poisoned {
            body.velocity.x *= crate::tahti_neml::POISON_SLOWDOWN;
        }
        // The energy of a Balat Srar makes the player faster
        if energized {
            body.velocity.x *= crate::balat_srar::ENERGY_SPEEDUP;
        }
        // The wind makes walking with it faster, and against it slower
        if body.velocity.x != 0.0 {
            body.velocity.x += wind;
        }
    }
}

/// The item of a crate, at a position
fn spawn_item(commands: &mut Commands, assets: &GameAssets, block: Tile, position: Vec2) {
    match block {
        Tile::ExtraLifeBlock | Tile::ExtraLifeBlockUp => {
            spawn_extra_life(commands, assets, position);
        }
        Tile::PowerUpBlock | Tile::PowerUpBlockUp => {
            spawn_cross(commands, assets, position);
        }
        Tile::FlashbangBlockUp => {
            crate::flashbang::spawn_flashbang(commands, assets, position);
        }
        _ => {}
    }
}

/// The player found the key of a house, of which there is one in a level:
/// a player that lost a life and opens the same crate again does not get a second key
fn find_key(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    language: crate::locale::Language,
    level: usize,
    players: &mut Players,
    sound: &Handle<AudioSource>,
) {
    let current = players.current;
    if !players.keys[current].insert(level) {
        return;
    }
    let text = match players.keys[current].len() {
        1 => "house-key-1",
        2 => "house-key-2",
        _ => "house-key-3",
    };
    crate::houses::say(commands, images, language, text, 4.0);
    play_sound(commands, crate::houses::KeySound, sound);
}

/// A crate of the second kind is triggered by standing on it and pressing Down:
/// it turns into a regular solid block, and its item appears above it.
/// A block with a cross is not opened by a player that already has thick skin.
/// In Expert mode, a crate with a flashbang is not opened
fn trigger_question_blocks_up(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<crate::flashbang::GameMode>,
    bindings: Res<KeyBindings>,
    assets: Res<GameAssets>,
    mut level: ResMut<CurrentLevel>,
    mut images: ResMut<Assets<Image>>,
    language: Res<crate::locale::Language>,
    number: Res<LevelNumber>,
    mut all_players: ResMut<Players>,
    players: Query<(&Body, &Player, Has<ThickSkin>)>,
) {
    if !keys.just_pressed(bindings.key(Action::Down)) {
        return;
    }
    for (body, player, thick_skin) in &players {
        if !player.on_ground {
            continue;
        }
        let column = (body.position.x / TILE_SIZE).floor() as i32;
        let world_row = ((body.position.y - body.size.y / 2.0 - 0.5) / TILE_SIZE).floor() as i32;
        let row = level.0.height() as i32 - 1 - world_row;
        let block = level.0.tile(column, row);
        if !matches!(
            block,
            Tile::QuestionUp
                | Tile::PowerUpBlockUp
                | Tile::ExtraLifeBlockUp
                | Tile::FlashbangBlockUp
                | Tile::KeyBlockUp
        ) || (thick_skin && block == Tile::PowerUpBlockUp)
            || (*mode == crate::flashbang::GameMode::Expert && block == Tile::FlashbangBlockUp)
        {
            continue;
        }
        level
            .0
            .set_tile(column as usize, row as usize, Tile::Ground);
        if block == Tile::KeyBlockUp {
            find_key(
                &mut commands,
                &mut images,
                *language,
                number.0,
                &mut all_players,
                &assets.key_sound,
            );
        }
        let above = tile_center(&level.0, column as usize, row as usize) + Vec2::Y * TILE_SIZE;
        spawn_item(&mut commands, &assets, block, above);
    }
}

pub fn move_player(
    time: Res<Time>,
    level: Res<CurrentLevel>,
    mut players: Query<(&mut Body, &mut Player)>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (mut body, mut player) in &mut players {
        let result = crate::physics::step_in_quicksand(&mut body, &level.0, delta_seconds);
        player.on_ground = result.on_ground;
        // An invisible wall at the left of the level
        let left = body.size.x / 2.0;
        if body.position.x < left {
            body.position.x = left;
            body.velocity.x = body.velocity.x.max(0.0);
        }
    }
}

/// Spawn a cross, that does not move
pub fn spawn_cross(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Cross,
        Track::default(),
        Body::new(position, Vec2::splat(TILE_SIZE)),
        sprite_of(&assets.cross_frames[0]),
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// An extra life: an item that is stationary, and gives one more life
#[derive(Component)]
pub struct ExtraLife;

/// Marks the sound played when the player takes an extra life
#[derive(Component)]
pub struct ExtraLifeSound;

/// Spawn an extra life, that is stationary
pub fn spawn_extra_life(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        ExtraLife,
        Body::new(position, Vec2::splat(TILE_SIZE)),
        sprite_of(&assets.extra_life),
        Transform::from_translation(position.extend(1.5)),
    ));
}

/// Plants rise out of the ground and go back, but not while the player is near
fn move_plants(
    time: Res<Time>,
    players: Query<&Body, With<Player>>,
    mut plants: Query<(&mut PlantEnemy, &mut Body, &mut Transform), Without<Player>>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (mut plant, mut body, mut transform) in &mut plants {
        let x = body.position.x;
        let player_is_near = players
            .iter()
            .any(|player| (player.position.x - x).abs() < PLANT_SHY_DISTANCE);
        plant.update(delta_seconds, player_is_near);
        body.position = plant.center(x);
        transform.translation.y = body.position.y;
    }
}

/// A plant never overlaps with an enemy: it pushes an enemy on top of it upwards,
/// and an enemy that walks into it turns around
#[allow(clippy::type_complexity)]
fn plants_push_enemies(
    plants: Query<(&Body, &PlantEnemy)>,
    mut enemies: Query<
        (&mut Body, Option<&mut WalkEnemy>),
        (
            Or<(With<WalkEnemy>, With<crate::enemies::Enemy>)>,
            Without<PlantEnemy>,
            Without<Player>,
        ),
    >,
) {
    for (plant_body, plant) in &plants {
        let Some(exposed) = plant.exposed(plant_body.position.x) else {
            continue;
        };
        for (mut body, walker) in &mut enemies {
            if !body.overlaps(&exposed) {
                continue;
            }
            let reach = (body.size + exposed.size) / 2.0;
            let distance = body.position - exposed.position;
            let overlap = reach - distance.abs();
            // An enemy above the block of the plant: the plant rises under it,
            // or it lands on the plant
            let above_the_block = body.position.y - body.size.y / 2.0
                >= exposed.position.y - exposed.size.y / 2.0 - 1.0;
            let landed = distance.y > 0.0 && overlap.y <= overlap.x;
            if landed || (above_the_block && overlap.x >= body.size.x / 2.0) {
                // On top of the plant: pushed upwards
                body.position.y = exposed.position.y + reach.y;
                body.velocity.y = body.velocity.y.max(0.0);
            } else {
                // Walked into the plant: back out, and turn around
                let side = if distance.x >= 0.0 { 1.0 } else { -1.0 };
                body.position.x = exposed.position.x + side * reach.x;
                if let Some(mut walker) = walker {
                    walker.direction = side;
                }
            }
        }
    }
}

/// Touching an extra life gives one more life
fn extra_life_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players_lives: ResMut<Players>,
    players: Query<&Body, With<Player>>,
    extra_lives: Query<(Entity, &Body), (With<ExtraLife>, Without<Player>)>,
) {
    for player in &players {
        for (entity, extra_life) in &extra_lives {
            if player.overlaps(extra_life) {
                commands.entity(entity).try_despawn();
                let current = players_lives.current;
                players_lives.lives[current] += 1;
                commands.spawn((
                    DespawnOnExit(AppState::Playing),
                    ExtraLifeSound,
                    AudioPlayer::new(assets.extra_life_sound.clone()),
                    PlaybackSettings::DESPAWN,
                ));
            }
        }
    }
}

/// The player has thick skin: its outline is twice as thick.
/// A player with thick skin that is hit loses its thick skin, instead of dying
#[derive(Component, Debug)]
pub struct ThickSkin;

/// When a player without thick skin touches a cross, the player gets thick skin
fn cross_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    players: Query<(Entity, &Body, Has<ThickSkin>), With<Player>>,
    crosses: Query<(Entity, &Body), (With<Cross>, Without<Player>)>,
) {
    for (player_entity, player, thick_skin) in &players {
        for (entity, cross) in &crosses {
            // A player can only get thick skin once
            if player.overlaps(cross) && !thick_skin {
                commands.entity(entity).try_despawn();
                commands.spawn((
                    DespawnOnExit(AppState::Playing),
                    GrowSound,
                    AudioPlayer::new(assets.grow_sound.clone()),
                    PlaybackSettings::DESPAWN,
                ));
                commands.entity(player_entity).try_insert(ThickSkin);
            }
        }
    }
}

pub fn move_walk_enemies(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<CurrentLevel>,
    level_number: Res<LevelNumber>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    players: Query<&Body, With<Player>>,
    mut walk_enemies: Query<
        (
            Entity,
            &mut Body,
            &mut WalkEnemy,
            Has<crate::walkers::LyingDown>,
        ),
        Without<Player>,
    >,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    let wind = crate::wind::wind_of(level_number.0, tutorial.is_some());
    for player in &players {
        for (entity, mut body, mut walk_enemy, lying) in &mut walk_enemies {
            // A walker that lies down does not walk
            if !lying && (body.position.x - player.position.x).abs() < ACTIVATION_DISTANCE {
                walk_step(
                    &mut body,
                    &mut walk_enemy.direction,
                    &level.0,
                    delta_seconds,
                    wind,
                );
            }
            // An invisible wall at the left of the level: a walker turns around there
            let left = body.size.x / 2.0;
            if body.position.x < left {
                body.position.x = left;
                walk_enemy.direction = 1.0;
            }
            // A walker that falls off the level dies, as does a walker with its head in quicksand
            if body.position.y < DEATH_HEIGHT
                || crate::physics::head_under_quicksand(&level.0, &body)
            {
                commands.entity(entity).try_despawn();
            }
        }
    }
}

fn enemy_contacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut players: Query<(Entity, &mut Body), With<Player>>,
    level: Res<CurrentLevel>,
    mut spikes: Query<&mut crate::spikes::Spike>,
    mut walk_enemies: Query<(Entity, &mut Body, &mut WalkEnemy), Without<Player>>,
    plants: Query<(Entity, &Body, &PlantEnemy), (Without<Player>, Without<WalkEnemy>)>,
) {
    // Walker enemies stab with their spikes, plants cannot be jumped on:
    // only the part out of the ground counts
    let enemies: Vec<(Entity, Body, Option<(crate::walkers::WalkerKind, f32)>)> = walk_enemies
        .iter()
        .map(|(entity, body, walker)| (entity, *body, Some((walker.kind, walker.direction))))
        .chain(plants.iter().filter_map(|(entity, body, plant)| {
            plant
                .exposed(body.position.x)
                .map(|exposed| (entity, exposed, None))
        }))
        .collect();
    for (player_entity, mut player) in &mut players {
        for (entity, enemy, walker) in &enemies {
            let entity = *entity;
            let touch = match walker {
                Some((kind, direction)) => {
                    crate::walkers::walker_contact(*kind, &player, enemy, *direction)
                }
                None => match contact(&player, enemy) {
                    Contact::Stomp => Contact::Hurt,
                    touch => touch,
                },
            };
            match touch {
                Contact::Stomp => {
                    commands.entity(entity).try_despawn();
                    player.velocity.y = BOUNCE_SPEED;
                    play_sound(&mut commands, StompSound, &assets.stomp_sound);
                }
                Contact::Hurt => {
                    commands.entity(player_entity).try_insert(Hurt);
                    // A walker enemy stabbed the player with a spike
                    if walker.is_some() {
                        crate::spikes::spawn_spike(
                            &mut commands,
                            &mut spikes,
                            entity,
                            enemy,
                            &player,
                        );
                    }
                }
                Contact::None => {
                    let mut bounced = *player;
                    let away = crate::physics::bounce_off(&mut bounced, enemy);
                    // The player pushes a walker away, at its side, if there is room for it
                    if away != 0.0
                        && let Ok((_, mut body, _)) = walk_enemies.get_mut(entity)
                    {
                        let mut pushed = *body;
                        pushed.position.x -= bounced.position.x - player.position.x;
                        if !crate::physics::touches_solid(&level.0, &pushed) {
                            *body = pushed;
                            continue;
                        }
                    }
                    // Else the player bounces off the enemy, and a walker walks away from the player
                    *player = bounced;
                    if away != 0.0
                        && let Ok((_, _, mut walk_enemy)) = walk_enemies.get_mut(entity)
                    {
                        walk_enemy.direction = -away;
                    }
                }
            }
        }
    }
}

/// Play a sound once, while playing
pub fn play_sound(commands: &mut Commands, marker: impl Component, sound: &Handle<AudioSource>) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        marker,
        AudioPlayer::new(sound.clone()),
        PlaybackSettings::DESPAWN,
    ));
}

/// The player touched something that hurts: an invincible player is not hurt,
/// a player with thick skin loses its thick skin,
/// and a player without thick skin dies. A player that was hurt is invincible for a while
fn hurt_players(
    mut commands: Commands,
    assets: Res<GameAssets>,
    players: Query<(Entity, Has<Invincible>, Has<ThickSkin>), (With<Player>, With<Hurt>)>,
) {
    for (player_entity, invincible, thick_skin) in &players {
        commands.entity(player_entity).try_remove::<Hurt>();
        if invincible {
            continue;
        }
        if !thick_skin {
            commands.insert_resource(Death::new());
            continue;
        }
        commands
            .entity(player_entity)
            .try_remove::<ThickSkin>()
            .try_insert(Invincible(Timer::from_seconds(
                INVINCIBLE_SECONDS,
                TimerMode::Once,
            )));
        play_sound(&mut commands, HitSound, &assets.hit_sound);
    }
}

/// The player dies when falling down, into a pit or off the level
fn check_fall(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    players: Query<&Body, With<Player>>,
) {
    for body in &players {
        // Falling out of the level kills the player, as does having its head under quicksand
        if body.position.y < DEATH_HEIGHT || crate::physics::head_under_quicksand(&level.0, body) {
            commands.insert_resource(Death::new());
        }
    }
}

/// The level is cleared when the player touches a finish block.
/// F4 skips to the next level directly
fn check_finish(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    level: Res<CurrentLevel>,
    level_number: Res<LevelNumber>,
    mut all_players: ResMut<Players>,
    mut next_state: ResMut<NextState<AppState>>,
    players: Query<(&Body, &Player, Has<ThickSkin>)>,
    developer_mode: Option<Res<crate::developer::DeveloperMode>>,
) {
    // In developer mode, F4 skips to the next level
    if crate::developer::in_developer_mode(developer_mode) && keys.just_pressed(KeyCode::F4) {
        let current = all_players.current;
        all_players.thick_skin[current] = players.iter().any(|(_, _, thick_skin)| thick_skin);
        go_to_next_level(
            &mut commands,
            level_number.0,
            &mut all_players,
            &mut next_state,
            AppState::Playing,
        );
        return;
    }
    for (body, _, _) in &players {
        if crate::physics::touches_tile(&level.0, body, Tile::Finish) {
            commands.insert_resource(LevelCleared::new());
        }
    }
}

/// The level is cleared: play the happy song and pause the music
fn start_level_cleared(
    mut commands: Commands,
    assets: Res<GameAssets>,
    music: Query<&AudioSink, With<Music>>,
) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        LevelClearedMusic,
        AudioPlayer::new(assets.level_cleared_music.clone()),
        PlaybackSettings::DESPAWN,
    ));
    music.iter().for_each(bevy::audio::AudioSinkPlayback::pause);
}

/// After the happy song, show the 'Start level' screen for the next level,
/// or win the game after the last level
#[allow(clippy::too_many_arguments)]
fn wait_after_level_cleared(
    mut commands: Commands,
    time: Res<Time>,
    mut cleared: ResMut<LevelCleared>,
    level_number: Res<LevelNumber>,
    mut players: ResMut<Players>,
    mut next_state: ResMut<NextState<AppState>>,
    thick_skins: Query<(), (With<Player>, With<ThickSkin>)>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    mut menu: ResMut<crate::menu::Menu>,
) {
    if cleared.0.tick(time.delta()).just_finished() {
        commands.remove_resource::<LevelCleared>();
        // After the tutorial, back to the menu, ready for a game for one player
        if tutorial.is_some() {
            commands.remove_resource::<crate::level_start::TutorialPlaying>();
            menu.choose_game_type(crate::menu::MenuItem::OnePlayer);
            next_state.set(AppState::Menu);
            return;
        }
        // A player that finished the level with thick skin keeps it in the next level
        let current = players.current;
        players.thick_skin[current] = !thick_skins.is_empty();
        go_to_next_level(
            &mut commands,
            level_number.0,
            &mut players,
            &mut next_state,
            AppState::LevelStart,
        );
    }
}

/// This player goes to the next level, and with two players, the other player plays next.
/// It starts in a state: the 'Start level' screen, or playing at once.
/// After the last level, the game is won
fn go_to_next_level(
    commands: &mut Commands,
    level_number: usize,
    players: &mut Players,
    next_state: &mut NextState<AppState>,
    start: AppState,
) {
    if level_number < LEVEL_COUNT {
        let current = players.current;
        players.levels[current] = level_number + 1;
        players.next();
        go_to_level_of(players, commands);
        next_state.set(start);
    } else {
        next_state.set(AppState::GameWon);
    }
}

/// In the menu, a new game starts at level 1
fn start_again_at_level_1(mut commands: Commands) {
    commands.insert_resource(LevelNumber::default());
    commands.insert_resource(LevelPath::default());
}

/// The player died: show 'You died', play the death song and pause the music
fn start_dying(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    assets: Res<GameAssets>,
    music: Query<&AudioSink, With<Music>>,
    language: Res<crate::locale::Language>,
) {
    let text = outlined_text(&mut images, &death_text(*language), 48.0);
    commands
        .spawn(screen(AppState::Playing, Color::NONE))
        .with_children(|parent| {
            parent.spawn((DeathText, text));
        });
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        DeathMusic,
        AudioPlayer::new(assets.death_music.clone()),
        PlaybackSettings::DESPAWN,
    ));
    music.iter().for_each(bevy::audio::AudioSinkPlayback::pause);
}

/// After the player died, wait, then restart the level and the music
/// A player without lives left gets the 'Game Over' screen.
/// Else, the player loses a life, and with two players, the other player plays next
fn wait_after_death(
    mut commands: Commands,
    time: Res<Time>,
    mut death: ResMut<Death>,
    mut players: ResMut<Players>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !death.0.tick(time.delta()).just_finished() {
        return;
    }
    commands.remove_resource::<Death>();
    // In the tutorial, a player has infinite lives
    if tutorial.is_some() {
        next_state.set(AppState::LevelStart);
        return;
    }
    if players.die() {
        next_state.set(AppState::GameOver);
        return;
    }
    let player = players.current;
    players.next();
    if players.current != player {
        go_to_level_of(&players, &mut commands);
    }
    next_state.set(AppState::LevelStart);
}

fn flicker_while_invincible(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(Entity, &mut Invincible, &mut Visibility), With<Player>>,
) {
    for (entity, mut invincible, mut visibility) in &mut players {
        invincible.0.tick(time.delta());
        let flicker = (invincible.0.elapsed_secs() / FLICKER_SECONDS) as u32 % 2 == 1;
        *visibility = if flicker {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if invincible.0.is_finished() {
            *visibility = Visibility::Inherited;
            commands.entity(entity).try_remove::<Invincible>();
        }
    }
}

fn update_tile_sprites(
    level: Res<CurrentLevel>,
    mut tiles: Query<(&TileCell, &mut Sprite, &mut Visibility)>,
) {
    refresh_tiles(&level.0, &mut tiles);
}

fn sync_transforms(mut bodies: Query<(&Body, &mut Transform), Changed<Body>>) {
    for (body, mut transform) in &mut bodies {
        transform.translation.x = body.position.x;
        transform.translation.y = body.position.y;
    }
}

/// The track of the player or a cross turns with its speed:
/// clockwise when moving to the right, counter-clockwise when moving to the left
fn drive_track(
    time: Res<Time>,
    assets: Res<GameAssets>,
    players: Res<Players>,
    colour_blind: Option<Res<crate::colour_blind::ColourBlind>>,
    mut tracks: Query<(&Body, &mut Track, &mut Sprite, Has<Cross>, Has<ThickSkin>)>,
) {
    let delta_seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    // Player 1 is Yendred, player 2 is Drabk
    let drabk = players.number() == 2;
    let colour_blind = colour_blind.is_some_and(|colour_blind| colour_blind.0);
    for (body, mut track, mut sprite, is_cross, thick_skin) in &mut tracks {
        track.distance += body.velocity.x * delta_seconds;
        let regular = [
            &assets.player_frames,
            &assets.player_2_frames,
            &assets.player_thick_frames,
            &assets.player_2_thick_frames,
        ];
        let which = usize::from(drabk) + 2 * usize::from(thick_skin);
        let crosses = [&assets.cross_frames, &assets.cross_colour_blind_frames];
        let players = [regular[which], &assets.player_colour_blind_frames[which]];
        let frames = if is_cross {
            crosses[usize::from(colour_blind)]
        } else {
            players[usize::from(colour_blind)]
        };
        sprite.image = frames[track_frame(track.distance)].clone();
    }
}

/// The insides of a player, shown in the 2D view below its outline.
/// The insides do not move: only the outline of a player needs animation frames
#[derive(Component)]
pub struct PlayerInsides;

/// The insides of the players are only shown in the 2D view
fn show_player_insides(
    assets: Res<GameAssets>,
    players: Res<Players>,
    insides: Option<Res<ShowsInsides>>,
    colour_blind: Option<Res<crate::colour_blind::ColourBlind>>,
    mut shown: Query<(&mut Sprite, &mut Visibility), With<PlayerInsides>>,
) {
    let visible = insides.is_some_and(|insides| insides.0);
    let drabk = players.number() == 2;
    let colour_blind = colour_blind.is_some_and(|colour_blind| colour_blind.0);
    let image = &assets.player_insides[usize::from(drabk) + 2 * usize::from(colour_blind)];
    for (mut sprite, mut visibility) in &mut shown {
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if sprite.image != *image {
            sprite.image = image.clone();
        }
    }
}

/// Keep the player in the center of the screen
fn follow_player(
    players: Query<&Body, With<Player>>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    for mut camera in &mut cameras {
        for body in &players {
            camera.translation.x = body.position.x;
            camera.translation.y = body.position.y;
        }
    }
}

/// The new zoom: zooming in shows things bigger, zooming out shows things smaller.
/// The zoom is the size of what is shown, where 1.0 is the normal size.
#[must_use]
pub fn zoomed(zoom: f32, zoom_in: bool) -> f32 {
    let new_zoom = if zoom_in {
        zoom / ZOOM_STEP
    } else {
        zoom * ZOOM_STEP
    };
    new_zoom.clamp(MIN_ZOOM, MAX_ZOOM)
}

/// The regular view is only shown in debug mode
/// Items are only shown in the regular view:
/// outside of debug mode, the Ardean View shows where they are
fn put_items_in_regular_view(
    mut commands: Commands,
    views: Query<Entity, With<RegularView>>,
    items: Query<
        Entity,
        (
            Or<(With<Cross>, With<ExtraLife>, With<crate::enemies::Enemy>)>,
            Without<ChildOf>,
        ),
    >,
) {
    for view in &views {
        for item in &items {
            commands.entity(item).try_insert(ChildOf(view));
        }
    }
}

/// The regular view is shown in developer mode, after triggering a flashbang,
/// after the player died, and while the level is cleared
fn show_regular_view(
    house: Option<Res<crate::houses::InHouse>>,
    two_d_view: Res<TwoDView>,
    flashbang: Option<Res<crate::flashbang::FlashbangShown>>,
    death: Option<Res<Death>>,
    cleared: Option<Res<LevelCleared>>,
    mut views: Query<&mut Visibility, With<RegularView>>,
    mut commands: Commands,
) {
    let flashbang = flashbang.is_some_and(|shown| shown.0);
    let shown =
        two_d_view.0 || flashbang || death.is_some() || cleared.is_some() || house.is_some();
    for mut visibility in &mut views {
        *visibility = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    commands.insert_resource(ShowsInsides(shown));
}

/// Is the 2D view shown, so that the insides of the main character are shown?
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct ShowsInsides(pub bool);

/// In debug mode, use the regular zoom of a famous platform game.
/// Else, zoom so that the player fills half of the screen's height
/// This is done when debug mode is turned on or off, also outside of the game,
/// and when a level starts
fn zoom_for_two_d_view(
    house: Option<Res<crate::houses::InHouse>>,
    two_d_view: Res<TwoDView>,
    flashbang: Res<crate::flashbang::FlashbangShown>,
    death: Option<Res<Death>>,
    cleared: Option<Res<LevelCleared>>,
    mut was_dead: Local<bool>,
    players: Query<(&Body, Ref<Player>)>,
    mut projections: Query<&mut Projection, With<MainCamera>>,
) {
    // When the player dies or clears the level, zoom out, so that the player can see the 2D view
    let dead = death.is_some() || cleared.is_some() || house.is_some();
    let death_changed = dead != *was_dead;
    *was_dead = dead;
    for (player, added) in &players {
        if !two_d_view.is_changed()
            && !flashbang.is_changed()
            && !death_changed
            && !added.is_added()
        {
            continue;
        }
        for mut projection in &mut projections {
            if let Projection::Orthographic(orthographic) = &mut *projection {
                orthographic.scale = if two_d_view.0 || flashbang.0 || dead {
                    REGULAR_ZOOM
                } else {
                    DEFAULT_ZOOM * player.size.y / PLAYER_SIZE.y
                };
            }
        }
    }
}

/// In developer mode, F2 zooms in, F3 zooms out
fn zoom(
    keys: Res<ButtonInput<KeyCode>>,
    mut projections: Query<&mut Projection, With<MainCamera>>,
) {
    for mut projection in &mut projections {
        if let Projection::Orthographic(orthographic) = &mut *projection {
            if keys.just_pressed(KeyCode::F2) {
                orthographic.scale = zoomed(orthographic.scale, true);
            }
            if keys.just_pressed(KeyCode::F3) {
                orthographic.scale = zoomed(orthographic.scale, false);
            }
        }
    }
}

/// Helpers for the tests of other modules
#[cfg(test)]
pub mod tests_support {
    use super::*;

    /// A flat level of 40 columns, with ground at rows 13 and 14,
    /// and the player starting at column 2, row 12
    #[must_use]
    pub fn flat_level() -> Level {
        let mut level = Level::new(40, 15);
        for column in 0..40 {
            level.set_tile(column, 13, Tile::Ground);
            level.set_tile(column, 14, Tile::Ground);
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        level
    }

    /// Put the player somewhere, moving at a velocity
    ///
    /// # Panics
    ///
    /// When there is not exactly one player
    pub fn set_player(app: &mut App, position: Vec2, velocity: Vec2) {
        let mut query = app.world_mut().query_filtered::<&mut Body, With<Player>>();
        let mut body = query.single_mut(app.world_mut()).unwrap();
        body.position = position;
        body.velocity = velocity;
    }

    /// The body of the player
    ///
    /// # Panics
    ///
    /// When there is not exactly one player
    pub fn player_body(app: &mut App) -> Body {
        let mut query = app.world_mut().query_filtered::<&Body, With<Player>>();
        *query.single(app.world()).unwrap()
    }

    /// Has the player died?
    pub fn died(app: &App) -> bool {
        app.world().get_resource::<Death>().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests R7.3.1: On every screen, also in the 'Opening sequence', the insides of the main
    /// character are only shown when the 2D view is shown, such as after a flashbang or in 2D
    /// view mode. Otherwise, the main character is shown as its outline only
    #[test]
    fn the_insides_of_the_main_character_are_only_shown_in_the_2d_view() {
        let mut app = play(&small_level());
        app.update();
        let image = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Sprite, With<Player>>()
                .single(app.world())
                .unwrap()
                .image
                .clone()
        };
        let assets = app.world().resource::<GameAssets>().clone();
        assert!(assets.player_frames.contains(&image(&mut app)));
        let hidden = *app
            .world_mut()
            .query_filtered::<&Visibility, With<PlayerInsides>>()
            .single(app.world())
            .unwrap();
        assert_eq!(hidden, Visibility::Hidden);
        // In 2D view mode, the insides are shown
        press(&mut app, KeyCode::F1);
        app.update();
        app.update();
        assert!(assets.player_frames.contains(&image(&mut app)));
        let insides = |app: &mut App| {
            *app.world_mut()
                .query_filtered::<&Visibility, With<PlayerInsides>>()
                .single(app.world())
                .unwrap()
        };
        assert_eq!(insides(&mut app), Visibility::Inherited);
        // In the opening sequence, the main character holding the balloon too
        let mut app = test_app();
        go_to(&mut app, AppState::Opening);
        for _ in 0..3 {
            app.update();
        }
        let balloon = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Sprite, With<crate::opening::Balloon>>()
                .single(app.world())
                .unwrap()
                .image
                .path()
                .map(ToString::to_string)
        };
        assert_eq!(
            balloon(&mut app).as_deref(),
            Some("sprites/player_1_balloon.svg")
        );
        press(&mut app, KeyCode::F1);
        app.update();
        app.update();
        assert_eq!(
            balloon(&mut app).as_deref(),
            Some("sprites_2d/player_1_balloon.svg")
        );
    }

    /// Tests R7.3: The 2D view shows a different version of the sprites. These 2D view sprites
    /// have the same outline, but do have features on the insides
    #[test]
    fn the_2d_view_shows_the_2d_view_sprites() {
        let mut app = play(&level_with_finish());
        for _ in 0..3 {
            app.update();
        }
        // The players, the cross and the walkers are drawn from their 2D view sprites
        for (source, name) in crate::assets::TRACK_SOURCES
            .iter()
            .zip(["player_1", "cross", "player_2"])
        {
            let file = std::fs::read_to_string(format!("assets/sprites_2d/{name}.svg")).unwrap();
            assert_eq!(*source, file);
        }
        for sprite in crate::enemies::MovingSprite::ALL {
            assert!(sprite.svg_2d().contains("fill-opacity"), "{sprite:?}");
        }
        // Every sprite of the 2D view that has a 2D view version shows that version
        let paths: Vec<String> = app
            .world_mut()
            .query::<&Sprite>()
            .iter(app.world())
            .filter_map(|sprite| sprite.image.path().map(ToString::to_string))
            .collect();
        assert_ne!(paths.len(), 0);
        for path in paths {
            assert!(
                !path.starts_with("sprites/") || !has_a_2d_view_version(&path),
                "{path}"
            );
        }
        // These have the same outline, with insides
        let outline = std::fs::read_to_string("assets/sprites/player_1.svg").unwrap();
        let insides = std::fs::read_to_string("assets/sprites_2d/player_1.svg").unwrap();
        let segments = |svg: &str| {
            svg.lines()
                .filter(|line| line.contains(r#"class="segment""#))
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(segments(&outline), segments(&insides));
        assert!(insides.contains("fill-opacity"));
    }
    use crate::test_utils::*;

    /// A level with a floor, a player start, a `walk_enemy` and a pit.
    /// The pit is at columns 30 and 31.
    fn small_level() -> Level {
        let mut level = Level::new(40, 15);
        for column in 0..40 {
            if column != 30 && column != 31 {
                level.set_tile(column, 13, Tile::Ground);
                level.set_tile(column, 14, Tile::Ground);
            }
        }
        level.set_tile(2, 12, Tile::PlayerStart);
        // A walker enemy that hurts from both sides, and can be jumped on
        level.set_tile(20, 12, Tile::HorizontalWalker);
        level
    }

    fn play(level: &Level) -> App {
        let mut app = test_app();
        let path = temp_level_path("play");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    fn player_body(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    fn set_player_body(app: &mut App, body: Body) {
        let mut query = app.world_mut().query_filtered::<&mut Body, With<Player>>();
        *query.single_mut(app.world_mut()).unwrap() = body;
    }

    fn camera_position(app: &mut App) -> Vec2 {
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<MainCamera>>();
        query.single(app.world()).unwrap().translation.truncate()
    }

    /// Helps to test R12.3: The outline of an enemy that walks (not one that flies, floats or swims)
    #[test]
    fn a_walk_enemy_has_a_moving_outline() {
        let mut app = play(&small_level());
        // Near the player, so that it walks
        let player = player_body(&mut app);
        let mut query = app
            .world_mut()
            .query_filtered::<&mut Body, With<WalkEnemy>>();
        query.single_mut(app.world_mut()).unwrap().position.x = player.position.x + 4.0 * TILE_SIZE;
        for _ in 0..30 {
            app.update();
        }
        let (outline, image) = {
            let (outline, sprite) = app
                .world_mut()
                .query_filtered::<(&crate::enemies::MovingOutline, &Sprite), With<WalkEnemy>>()
                .single(app.world())
                .unwrap();
            (*outline, sprite.image.clone())
        };
        // It walks to the left, so its outline moves counter-clockwise
        assert!(outline.distance < 0.0);
        let frames = &app.world().resource::<GameAssets>().moving_outline_frames
            [crate::enemies::MovingSprite::HorizontalWalker as usize];
        assert_eq!(image, frames[track_frame(outline.distance)]);
    }

    /// Tests R7.2: The 2D view is shown at the zoom in which the screen is around 20 blocks wide
    /// Tests R7.2.1: When the 2D view is hidden, the zoom is set back, so that the player is half
    /// the screen tall
    /// Tests R7.2.2: The zoom of the 2D view is the same wherever the 2D view is shown: in the
    /// menu, in the game or elsewhere
    #[test]
    fn two_d_view_uses_the_regular_zoom_and_back() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::F1);
        app.update();
        assert!((main_camera_zoom(&mut app) - REGULAR_ZOOM).abs() < 0.0001);
        press(&mut app, KeyCode::F1);
        app.update();
        assert!((main_camera_zoom(&mut app) - DEFAULT_ZOOM).abs() < 0.0001);
    }

    #[test]
    fn two_d_view_turned_on_before_playing_zooms_out_the_game() {
        let mut app = test_app();
        let path = temp_level_path("debug_before_playing");
        small_level().save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        press(&mut app, KeyCode::F1);
        go_to(&mut app, AppState::Playing);
        app.update();
        assert!((main_camera_zoom(&mut app) - REGULAR_ZOOM).abs() < 0.0001);
    }

    #[test]
    fn two_d_view_stays_zoomed_out_after_the_level_restarts() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::F1);
        app.update();
        go_to(&mut app, AppState::Menu);
        go_to(&mut app, AppState::Playing);
        app.update();
        assert!((main_camera_zoom(&mut app) - REGULAR_ZOOM).abs() < 0.0001);
        // Without debug mode, a new level has the default zoom
        press(&mut app, KeyCode::F1);
        app.update();
        let player = player_body(&mut app);
        add_cross(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        go_to(&mut app, AppState::Menu);
        go_to(&mut app, AppState::Playing);
        app.update();
        assert!((main_camera_zoom(&mut app) - DEFAULT_ZOOM).abs() < 0.0001);
    }

    /// Helps to test R7.2: The 2D view is shown at the zoom in which the screen is around 20 blocks wide
    #[test]
    fn the_regular_zoom_shows_about_20_blocks_wide() {
        let width = REGULAR_ZOOM * VIEW_HEIGHT * 768.0 / 720.0;
        assert!((width / TILE_SIZE - 20.0).abs() < 0.5);
    }

    fn regular_view_visibility(app: &mut App) -> Visibility {
        let mut query = app
            .world_mut()
            .query_filtered::<&Visibility, With<RegularView>>();
        *query.single(app.world()).unwrap()
    }

    /// Tests R6.3: The Ardean View is the only view, unless (1) the player uses a flashbang,
    /// or (2) the 2D view is shown in developer mode
    #[test]
    fn regular_view_is_hidden_in_normal_mode() {
        let mut app = play(&small_level());
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
        // After using a flashbang, it is shown
        app.world_mut()
            .resource_mut::<crate::flashbang::FlashbangTime>()
            .0 = 1.0;
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
        // In developer mode, with F1
        let mut app = play(&small_level());
        press(&mut app, KeyCode::F1);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
    }

    /// Helps to test R7.1: The 2D view shows the level as a regular 2D platform game would
    #[test]
    fn two_d_view_shows_the_regular_view() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::F1);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
        press(&mut app, KeyCode::F1);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
    }

    /// Helps to test R7.1: The 2D view shows the level as a regular 2D platform game would
    #[test]
    fn tiles_and_enemies_are_part_of_the_regular_view() {
        let mut app = play(&small_level());
        let root = app
            .world_mut()
            .query_filtered::<Entity, With<RegularView>>()
            .single(app.world())
            .unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<&ChildOf, Or<(With<TileCell>, With<WalkEnemy>)>>();
        let parents: Vec<Entity> = query.iter(app.world()).map(ChildOf::parent).collect();
        assert_eq!(parents.len(), 40 * 15 + 1);
        assert!(parents.iter().all(|&parent| parent == root));
        // The player is not part of the regular view: it is always shown
        let mut query = app
            .world_mut()
            .query_filtered::<Option<&ChildOf>, With<Player>>();
        assert!(query.single(app.world()).unwrap().is_none());
    }

    /// Helps to test R18.2: Every level has its own song, which plays when the level starts
    #[test]
    fn start_plays_level_1() {
        assert_eq!(LevelPath::default().0, PathBuf::from(level_path(1)));
    }

    /// Tests R2.2: It is a game inspired by the book 'The Planiverse' by A.K. Dewdney
    #[test]
    fn playing_level_1_spawns_player_enemies_and_tiles() {
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        assert_eq!(count::<Player>(&mut app), 1);
        assert_eq!(count::<WalkEnemy>(&mut app), 3);
        assert_eq!(count::<TileCell>(&mut app), 200 * 15);
    }

    #[test]
    fn only_the_lives_the_flashbangs_and_the_level_are_shown_while_playing() {
        let mut app = play(&small_level());
        app.update();
        let mut texts: Vec<String> = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, Without<crate::developer::DeveloperText>>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .filter(|text| text != "Punl it is")
            .collect();
        texts.sort();
        // Only the lives, the flashbangs and the level, besides what the main character says
        assert_eq!(texts, vec!["3x", "3x", "Level 1"]);
    }

    /// Tests R13.12: The level is displayed in the top-right corner of the game screen, above the number of lives.
    /// The level is displayed as 'Level [level number]', e.g. 'Level 1'
    #[test]
    fn the_level_is_shown_at_the_top_right() {
        let mut app = play(&small_level());
        app.update();
        let (text, node) = {
            let (text, node) = app
                .world_mut()
                .query_filtered::<(&crate::svg::OutlinedText, &Node), With<LevelText>>()
                .single(app.world())
                .unwrap();
            (text.0.clone(), node.clone())
        };
        assert_eq!(text, "Level 1");
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_ne!(node.top, Val::Auto);
        assert_ne!(node.right, Val::Auto);
    }

    /// Tests R13.15: In the tutorial, the corner of the game screen where the level and the number
    /// of lives are displayed is empty: it does not display the level, nor the word 'Tutorial',
    /// nor the number of lives, as in the tutorial a player has infinite lives
    #[test]
    fn the_tutorial_corner_is_empty() {
        let mut app = test_app();
        let path = temp_level_path("tutorial_hud");
        small_level().save(&path).unwrap();
        app.insert_resource(LevelPath(path))
            .insert_resource(crate::level_start::TutorialPlaying);
        go_to(&mut app, AppState::Playing);
        app.update();
        assert_eq!(count::<LevelText>(&mut app), 0);
        assert_eq!(count::<LivesDisplay>(&mut app), 0);
    }

    /// Tests R16.16: When playing the tutorial level, neither the level, nor the number of lives,
    /// nor the number of flashbangs is shown, as these are all irrelevant in that level
    #[test]
    fn the_tutorial_shows_no_level_lives_or_flashbangs() {
        let mut app = test_app();
        let path = temp_level_path("tutorial_no_hud");
        small_level().save(&path).unwrap();
        app.insert_resource(LevelPath(path))
            .insert_resource(crate::level_start::TutorialPlaying);
        go_to(&mut app, AppState::Playing);
        app.update();
        let mut texts = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<LevelText>>();
        assert!(
            texts
                .iter(app.world())
                .all(|text| !text.0.chars().any(|character| character.is_ascii_digit()))
        );
        assert_eq!(count::<LivesDisplay>(&mut app), 0);
        assert_eq!(count::<FlashbangDisplay>(&mut app), 0);
    }

    /// Tests R13.13: In the same corner where the level is displayed, under it, the number of lives
    /// is displayed
    /// Tests R13.13.1: The number of lives is displayed as (1) their number, (2) an 'x' and (3) a
    /// smaller image of the player, e.g. '1x' and an image of Yendred if player 1 has 1 life left
    #[test]
    fn the_lives_are_shown_under_the_level() {
        let mut app = play(&small_level());
        app.update();
        let lives_text = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&crate::svg::OutlinedText, With<LivesText>>()
                .single(app.world())
                .unwrap()
                .0
                .clone()
        };
        assert_eq!(lives_text(&mut app), "3x");
        let node = app
            .world_mut()
            .query_filtered::<&Node, With<LivesDisplay>>()
            .single(app.world())
            .unwrap()
            .clone();
        assert_eq!(node.position_type, PositionType::Absolute);
        let level = app
            .world_mut()
            .query_filtered::<&Node, With<LevelText>>()
            .single(app.world())
            .unwrap()
            .clone();
        assert_eq!(node.right, level.right);
        let (Val::Px(top), Val::Px(level_top)) = (node.top, level.top) else {
            panic!("The tops are in pixels");
        };
        assert!(top >= level_top + 32.0);
        let image = app
            .world_mut()
            .query_filtered::<&ImageNode, With<LivesImage>>()
            .single(app.world())
            .unwrap()
            .image
            .clone();
        assert_eq!(image.path().unwrap().to_string(), "sprites/player_1.svg");
        // Taking an extra life shows one more
        let player = player_body(&mut app);
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_extra_life(&mut app.world_mut().commands(), &assets, player.position);
        app.world_mut().flush();
        app.update();
        app.update();
        assert_eq!(lives_text(&mut app), "4x");
    }

    #[test]
    fn markers_are_removed_from_the_played_level() {
        let app = play(&small_level());
        let level = &app.world().resource::<CurrentLevel>().0;
        assert_eq!(level.find(Tile::PlayerStart), [] as [(usize, usize); 0]);
        assert_eq!(level.find(Tile::WalkEnemy), [] as [(usize, usize); 0]);
    }

    #[test]
    fn missing_level_goes_back_to_the_menu() {
        let mut app = test_app();
        app.insert_resource(LevelPath(PathBuf::from("missing.tmx")));
        go_to(&mut app, AppState::Playing);
        app.update();
        assert_eq!(state(&app), AppState::Menu);
    }

    #[test]
    fn player_walks_right() {
        let mut app = play(&small_level());
        let start = player_body(&mut app).position.x;
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..10 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowRight);
        assert!(player_body(&mut app).position.x > start);
    }

    #[test]
    fn player_walks_left() {
        let mut app = play(&small_level());
        let start = player_body(&mut app).position.x;
        hold(&mut app, KeyCode::ArrowLeft);
        for _ in 0..5 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowLeft);
        assert!(player_body(&mut app).position.x < start);
    }

    fn track(app: &mut App) -> Track {
        *app.world_mut()
            .query_filtered::<&Track, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    fn add_cross(app: &mut App, position: Vec2) {
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_cross(&mut app.world_mut().commands(), &assets, position);
        app.world_mut().flush();
    }

    fn cross_body(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Cross>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R11.2: Like the player, the cross is colored in alternating reds. The cross does not move
    #[test]
    fn a_cross_does_not_move() {
        let mut app = play(&small_level());
        let start = Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        add_cross(&mut app, start);
        for _ in 0..60 {
            app.update();
            assert_eq!(cross_body(&mut app).position, start);
        }
        // Alternating reds
        let svg = std::fs::read_to_string("assets/sprites/cross.svg").unwrap();
        let reds: std::collections::HashSet<String> = crate::outline::outline_segments(&svg)
            .iter()
            .map(|segment| segment.color.to_srgba())
            .inspect(|color| assert!(color.red > 2.0 * color.green.max(color.blue)))
            .map(|color| format!("{color:?}"))
            .collect();
        assert!(reds.len() >= 2);
    }

    /// Helps to test R9.10: When the player touches a cross, the player gets thick skin, with a 1 second sound effect
    #[test]
    fn a_player_gets_thick_skin_only_once() {
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_cross(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        let big = player_body(&mut app);
        add_cross(&mut app, big.position + Vec2::new(4.0, 0.0));
        app.update();
        // Nothing happens: the player stays as big, the cross stays
        assert_eq!(player_body(&mut app).size, big.size);
        assert_eq!(count::<Cross>(&mut app), 1);
        assert_eq!(count::<GrowSound>(&mut app), 1);
    }

    /// A small level with a `plant_enemy` block at column 10
    fn level_with_a_plant() -> Level {
        let mut level = small_level();
        level.set_tile(10, 13, Tile::PlantEnemy);
        level
    }

    fn plant(app: &mut App) -> PlantEnemy {
        app.world_mut()
            .query::<&PlantEnemy>()
            .single(app.world())
            .unwrap()
            .clone()
    }

    /// Let the plant be fully out of the ground
    fn raise_plant(app: &mut App) {
        let mut query = app.world_mut().query::<&mut PlantEnemy>();
        let mut plant = query.single_mut(app.world_mut()).unwrap();
        plant.out = PLANT_HEIGHT;
        plant.phase = crate::plant_enemy::PlantPhase::Up;
        plant.timer = Timer::from_seconds(100.0, TimerMode::Once);
    }

    /// Tests R12.12: A plant enemy is always visible, also when it hides in the ground
    #[test]
    fn a_plant_block_has_a_plant_that_comes_out() {
        let mut app = play(&level_with_a_plant());
        assert_eq!(count::<PlantEnemy>(&mut app), 1);
        assert_eq!(plant(&mut app).out, 0.0);
        let hidden = *app
            .world_mut()
            .query_filtered::<&Visibility, With<PlantEnemy>>()
            .single(app.world())
            .unwrap();
        // A plant that hides in the ground can still be seen
        assert_eq!(hidden, Visibility::Inherited);
        // The plant is drawn as big as its image
        let size = app
            .world_mut()
            .query_filtered::<&Sprite, With<PlantEnemy>>()
            .single(app.world())
            .unwrap()
            .custom_size;
        assert_eq!(size, Some(Vec2::new(PLANT_WIDTH, PLANT_HEIGHT)));
        for _ in 0..((crate::plant_enemy::PLANT_HIDDEN_SECONDS / 0.02) as usize + 60) {
            app.update();
        }
        assert!(plant(&mut app).out > 0.0);
    }

    #[test]
    fn a_plant_does_not_come_out_when_the_player_is_on_its_block() {
        let mut app = play(&level_with_a_plant());
        let mut body = player_body(&mut app);
        body.position = Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        set_player_body(&mut app, body);
        for _ in 0..((crate::plant_enemy::PLANT_HIDDEN_SECONDS / 0.02) as usize + 60) {
            app.update();
        }
        assert_eq!(plant(&mut app).out, 0.0);
    }

    fn walker_body(app: &mut App) -> (Body, f32) {
        let (body, walker) = app
            .world_mut()
            .query::<(&Body, &WalkEnemy)>()
            .single(app.world())
            .unwrap();
        (*body, walker.direction)
    }

    fn set_walker(app: &mut App, position: Vec2, direction: f32) {
        let mut query = app.world_mut().query::<(&mut Body, &mut WalkEnemy)>();
        let (mut body, mut walker) = query.single_mut(app.world_mut()).unwrap();
        body.position = position;
        body.velocity = Vec2::ZERO;
        walker.direction = direction;
    }

    /// Tests R12.13.2: a `plant_enemy` that comes out of the ground never overlaps with an enemy:
    /// an enemy on top of it is pushed upwards by the plant
    #[test]
    fn a_plant_pushes_an_enemy_on_top_of_it_upwards() {
        let mut app = play(&level_with_a_plant());
        let (walker, _) = walker_body(&mut app);
        // The walker stands on the block of the plant
        set_walker(
            &mut app,
            Vec2::new(10.5 * TILE_SIZE, 2.0 * TILE_SIZE + walker.size.y / 2.0),
            1.0,
        );
        raise_plant(&mut app);
        app.update();
        let (walker, _) = walker_body(&mut app);
        let exposed = plant(&mut app).exposed(10.5 * TILE_SIZE).unwrap();
        assert!(!walker.overlaps(&exposed), "{walker:?} {exposed:?}");
        assert!(walker.position.y > exposed.position.y);
    }

    /// Tests R12.13.3: an enemy that walks into a `plant_enemy` turns around
    #[test]
    fn an_enemy_that_walks_into_a_plant_turns_around() {
        let mut app = play(&level_with_a_plant());
        raise_plant(&mut app);
        app.update();
        let (walker, _) = walker_body(&mut app);
        // The walker walks to the left, into the plant, from its right
        let x = 10.5 * TILE_SIZE + PLANT_WIDTH / 2.0 + walker.size.x / 2.0 - 1.0;
        set_walker(
            &mut app,
            Vec2::new(x, 2.0 * TILE_SIZE + walker.size.y / 2.0),
            -1.0,
        );
        app.update();
        let (walker, direction) = walker_body(&mut app);
        assert_eq!(direction, 1.0);
        let exposed = plant(&mut app).exposed(10.5 * TILE_SIZE).unwrap();
        assert!(!walker.overlaps(&exposed), "{walker:?} {exposed:?}");
    }

    #[test]
    fn jumping_on_a_plant_hurts_the_player() {
        let mut app = play(&level_with_a_plant());
        raise_plant(&mut app);
        app.update();
        let mut body = player_body(&mut app);
        body.position = Vec2::new(10.5 * TILE_SIZE, 2.0 * TILE_SIZE + PLANT_HEIGHT + 6.0);
        body.velocity = Vec2::new(0.0, -100.0);
        set_player_body(&mut app, body);
        for _ in 0..5 {
            app.update();
        }
        assert!(died(&app));
        assert_eq!(count::<PlantEnemy>(&mut app), 1);
    }

    /// A small level where the player stands on a tile, at the top of the ground
    fn stand_on(tile: Tile) -> App {
        let mut level = small_level();
        level.set_tile(2, 13, tile);
        play(&level)
    }

    /// Tests R10.2: A crate is in the ground. The player opens it by standing on it and pressing Down,
    /// after which it turns into a ground block, and its item appears above it.
    /// Jumping does not open it
    #[test]
    fn a_question_block_up_is_triggered_by_pressing_down_on_it() {
        // Jumping does not trigger it
        let mut app = stand_on(Tile::QuestionUp);
        hold(&mut app, KeyCode::ArrowUp);
        for _ in 0..40 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowUp);
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 13),
            Tile::QuestionUp
        );
        // Pressing Down while jumping above it does not trigger it
        hold(&mut app, KeyCode::ArrowUp);
        for _ in 0..3 {
            app.update();
        }
        press(&mut app, KeyCode::ArrowDown);
        release(&mut app, KeyCode::ArrowUp);
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 13),
            Tile::QuestionUp
        );
        for _ in 0..80 {
            app.update();
        }
        // Pressing Down on it does: it turns into a regular solid block
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 13),
            Tile::Ground
        );
        // Pressing Down elsewhere does nothing
        let mut app = play(&small_level());
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(count::<ThickSkin>(&mut app), 0);
    }

    /// Open the crate under the player, and let the player take its item
    fn open_crate(tile: Tile) -> App {
        let mut app = stand_on(tile);
        press(&mut app, KeyCode::ArrowDown);
        app.update();
        assert_eq!(
            app.world().resource::<CurrentLevel>().0.tile(2, 13),
            Tile::Ground
        );
        app
    }

    /// Tests R11.1: Power-ups are never shown on-screen.
    /// There are three types of power-ups: crosses, flashbangs and extra lives
    #[test]
    fn power_ups_are_never_shown_on_screen() {
        for tile in [
            Tile::PowerUpBlockUp,
            Tile::ExtraLifeBlockUp,
            Tile::FlashbangBlockUp,
        ] {
            let mut app = stand_on(tile);
            press(&mut app, KeyCode::ArrowDown);
            let shown = |app: &mut App| {
                let mut query = app.world_mut().query_filtered::<&Visibility, Or<(
                    With<Cross>,
                    With<ExtraLife>,
                    With<crate::flashbang::Flashbang>,
                )>>();
                query
                    .iter(app.world())
                    .filter(|visibility| **visibility != Visibility::Hidden)
                    .count()
            };
            assert_eq!(shown(&mut app), 0, "{tile:?}");
            app.update();
            assert_eq!(shown(&mut app), 0, "{tile:?}");
        }
    }

    /// Tests R10.2.1: turn into a ground block, without an item
    #[test]
    fn an_empty_crate_turns_into_a_ground_block() {
        let mut app = open_crate(Tile::QuestionUp);
        assert_eq!(count::<ThickSkin>(&mut app), 0);
        assert_eq!(app.world().resource::<Players>().lives(), 3);
    }

    /// Tests R10.2.2: create a cross
    #[test]
    fn a_crate_creates_a_cross() {
        // The cross appears above it, where the player takes it at once
        let mut app = open_crate(Tile::PowerUpBlockUp);
        assert_eq!(count::<ThickSkin>(&mut app), 1);
    }

    /// Tests R10.2.3: create an extra life
    #[test]
    fn a_crate_creates_an_extra_life() {
        let app = open_crate(Tile::ExtraLifeBlockUp);
        assert_eq!(app.world().resource::<Players>().lives(), 4);
    }

    /// Tests R10.2.4: create a flashbang. Its tile is `flashbang_block_up`, see 'Flashbang'
    #[test]
    fn a_crate_creates_a_flashbang() {
        let app = open_crate(Tile::FlashbangBlockUp);
        assert_eq!(
            app.world().resource::<Players>().flashbangs[0],
            crate::flashbang::START_FLASHBANGS + 1
        );
    }

    /// Give the player thick skin, or take it away
    fn set_thick_skin(app: &mut App, thick: bool) {
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        if thick {
            app.world_mut().entity_mut(player).insert(ThickSkin);
        } else {
            app.world_mut().entity_mut(player).remove::<ThickSkin>();
        }
    }

    /// Tests R10.2.8: a crate that creates a cross is not opened when the player
    /// already has thick skin. It can be opened once the player has lost its thick skin
    #[test]
    fn a_cross_block_is_not_opened_by_a_player_with_thick_skin() {
        let tile = |app: &App, row| app.world().resource::<CurrentLevel>().0.tile(2, row);
        // The second kind, in the ground
        let mut app = stand_on(Tile::PowerUpBlockUp);
        set_thick_skin(&mut app, true);
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(tile(&app, 13), Tile::PowerUpBlockUp);
        set_thick_skin(&mut app, false);
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(tile(&app, 13), Tile::Ground);
    }

    /// Tests R11.6.1: In Expert mode, crates with a flashbang are not opened
    #[test]
    fn in_expert_mode_a_flashbang_crate_is_not_opened() {
        use crate::flashbang::GameMode;
        let tile = |app: &App| app.world().resource::<CurrentLevel>().0.tile(2, 13);
        let mut app = stand_on(Tile::FlashbangBlockUp);
        app.insert_resource(GameMode::Expert);
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(tile(&app), Tile::FlashbangBlockUp);
        app.insert_resource(GameMode::Beginner);
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(tile(&app), Tile::Ground);
    }

    fn add_extra_life(app: &mut App, position: Vec2) {
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_extra_life(&mut app.world_mut().commands(), &assets, position);
        app.world_mut().flush();
    }

    /// Tests R11.4: The extra life, `extra_life.svg`, is a heart in greens, that is stationary
    #[test]
    fn an_extra_life_is_stationary() {
        let mut app = play(&small_level());
        let start = Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        add_extra_life(&mut app, start);
        for _ in 0..60 {
            app.update();
            let body = *app
                .world_mut()
                .query_filtered::<&Body, With<ExtraLife>>()
                .single(app.world())
                .unwrap();
            assert_eq!(body.position, start);
        }
    }

    /// Tests R9.9: When the player touches an extra life, the player gets one more life, with a sound
    #[test]
    fn touching_an_extra_life_gives_one_more_life() {
        let mut app = play(&small_level());
        assert_eq!(app.world().resource::<Players>().lives(), 3);
        let player = player_body(&mut app);
        add_extra_life(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        assert_eq!(count::<ExtraLife>(&mut app), 0);
        assert_eq!(app.world().resource::<Players>().lives(), 4);
        assert_eq!(count::<ExtraLifeSound>(&mut app), 1);
        // The player does not change
        assert_eq!(player_body(&mut app).size, player.size);
    }

    /// Helps to test R7.1: The 2D view shows the level as a regular 2D platform game would
    #[test]
    fn items_are_part_of_the_regular_view() {
        let mut app = play(&small_level());
        let assets = app.world().resource::<GameAssets>().clone();
        spawn_extra_life(
            &mut app.world_mut().commands(),
            &assets,
            Vec2::new(100.0, 100.0),
        );
        app.world_mut().flush();
        add_cross(&mut app, Vec2::new(10.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        add_extra_life(&mut app, Vec2::new(12.5 * TILE_SIZE, 2.5 * TILE_SIZE));
        app.update();
        let root = app
            .world_mut()
            .query_filtered::<Entity, With<RegularView>>()
            .single(app.world())
            .unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<&ChildOf, Or<(With<Cross>, With<ExtraLife>)>>();
        let parents: Vec<Entity> = query.iter(app.world()).map(ChildOf::parent).collect();
        assert_eq!(parents, vec![root, root, root]);
    }

    /// Tests R9.10: When the player touches a cross, the player gets thick skin:
    /// its sprite keeps the same size, but its outline is twice as thick
    #[test]
    fn touching_a_cross_gives_the_player_thick_skin() {
        let mut app = play(&small_level());
        let zoom = main_camera_zoom(&mut app);
        let player = player_body(&mut app);
        add_cross(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        assert_eq!(count::<Cross>(&mut app), 0);
        assert_eq!(count::<GrowSound>(&mut app), 1);
        assert_eq!(count::<ThickSkin>(&mut app), 1);
        assert_eq!(player_body(&mut app).size, player.size);
        let mut query = app.world_mut().query_filtered::<&Sprite, With<Player>>();
        assert_eq!(
            query.single(app.world()).unwrap().custom_size,
            Some(player.size)
        );
        assert!((main_camera_zoom(&mut app) - zoom).abs() < 0.0001);
        // The outline is twice as thick
        app.update();
        let image = player_image(&mut app);
        let assets = app.world().resource::<GameAssets>();
        assert!(assets.player_thick_frames.contains(&image));
        assert!(
            crate::assets::thick_svg(crate::assets::PLAYER_SVG).contains("stroke-width=\"1.5\"")
        );
        // A player can only get thick skin once
        let position = player_body(&mut app).position;
        add_cross(&mut app, position);
        app.update();
        assert_eq!(count::<GrowSound>(&mut app), 1);
    }

    fn walk(app: &mut App, key: KeyCode, updates: usize) {
        hold(app, key);
        for _ in 0..updates {
            app.update();
        }
        release(app, key);
    }

    /// Tests R5.8: On a PC, the game can be controlled by keyboard, mouse and gamepad
    #[test]
    fn the_game_can_be_controlled_by_keyboard_mouse_and_gamepad() {
        let x = |app: &mut App| player_body(app).position.x;
        // Keyboard
        let mut app = play(&tests_support::flat_level());
        let start = x(&mut app);
        walk(&mut app, KeyCode::ArrowRight, 20);
        assert!(x(&mut app) > start);
        // Mouse: pressing the image of a control key
        let mut app = play(&tests_support::flat_level());
        let start = x(&mut app);
        let right = app
            .world_mut()
            .query::<(Entity, &ControlKey)>()
            .iter(app.world())
            .find(|(_, key)| key.0 == Action::Right)
            .unwrap()
            .0;
        app.world_mut().entity_mut(right).insert(bevy::ui::Pressed);
        for _ in 0..20 {
            app.update();
        }
        assert!(x(&mut app) > start);
        // Gamepad: the D-pad
        let mut app = play(&tests_support::flat_level());
        let start = x(&mut app);
        let gamepad = app
            .world_mut()
            .spawn(bevy::input::gamepad::Gamepad::default())
            .id();
        let press = |app: &mut App, button, down: bool| {
            let mut entity = app.world_mut().entity_mut(gamepad);
            let mut pad = entity.get_mut::<bevy::input::gamepad::Gamepad>().unwrap();
            if down {
                pad.digital_mut().press(button);
            } else {
                pad.digital_mut().release(button);
            }
        };
        press(
            &mut app,
            bevy::input::gamepad::GamepadButton::DPadRight,
            true,
        );
        for _ in 0..20 {
            app.update();
        }
        assert!(x(&mut app) > start);
        press(
            &mut app,
            bevy::input::gamepad::GamepadButton::DPadRight,
            false,
        );
        app.update();
        let stopped = x(&mut app);
        for _ in 0..5 {
            app.update();
        }
        assert!((x(&mut app) - stopped).abs() < 0.5);
        // Gamepad: the left stick, pushed beyond its dead zone
        app.world_mut()
            .entity_mut(gamepad)
            .get_mut::<bevy::input::gamepad::Gamepad>()
            .unwrap()
            .analog_mut()
            .set(bevy::input::gamepad::GamepadAxis::LeftStickX, 1.0);
        for _ in 0..20 {
            app.update();
        }
        assert!(x(&mut app) > stopped);
        // Gamepad: Start does the same as Escape
        let escape = |app: &App| {
            app.world()
                .resource::<ButtonInput<KeyCode>>()
                .pressed(KeyCode::Escape)
        };
        press(&mut app, bevy::input::gamepad::GamepadButton::Start, true);
        app.update();
        assert!(escape(&app));
        press(&mut app, bevy::input::gamepad::GamepadButton::Start, false);
        app.update();
        assert!(!escape(&app));
    }

    /// Tests R15.15: Progress cannot be saved. Instead, the levels together ensure that the game
    /// can comfortably be completed in a short amount of time, at a reasonable difficulty
    #[test]
    fn progress_cannot_be_saved() {
        // A new game always starts at level 1, also after having played a later level
        let mut app = test_app();
        app.insert_resource(LevelNumber(5));
        go_to(&mut app, AppState::About);
        go_to(&mut app, AppState::Menu);
        app.update();
        assert_eq!(app.world().resource::<LevelNumber>().0, 1);
        // Nothing is stored between runs of the game: no files, no browser storage.
        // Only a level map can be saved, which is for making levels, not for progress
        for entry in std::fs::read_dir("src").unwrap() {
            let path = entry.unwrap().path();
            if path.ends_with("level.rs") {
                continue;
            }
            let code = std::fs::read_to_string(&path).unwrap();
            let code = code.split("#[cfg(test)]").next().unwrap();
            for word in [
                "std::fs::write",
                "File::create",
                "local_storage",
                "localStorage",
            ] {
                assert!(!code.contains(word), "{}: {word}", path.display());
            }
        }
        // There are 9 levels, which can be played through in a short amount of time
        assert_eq!(crate::level::LEVEL_COUNT, 9);
    }

    /// Tests R5.7: There is no key for running, i.e. the player character cannot run
    #[test]
    fn the_player_cannot_run() {
        // The only actions are moving, jumping and the action key
        assert_eq!(
            crate::controls::Action::ALL,
            [
                crate::controls::Action::Left,
                crate::controls::Action::Right,
                crate::controls::Action::Up,
                crate::controls::Action::Down,
                crate::controls::Action::Act,
            ]
        );
        // Holding Shift or Control, the keys for running in other games, does not go faster
        let distance = |run_key: Option<KeyCode>| {
            let mut app = play(&small_level());
            if let Some(key) = run_key {
                hold(&mut app, key);
            }
            let start = player_body(&mut app).position.x;
            walk(&mut app, KeyCode::ArrowRight, 10);
            player_body(&mut app).position.x - start
        };
        let walking = distance(None);
        assert!(walking > 0.0);
        for key in [KeyCode::ShiftLeft, KeyCode::ControlLeft] {
            assert!((distance(Some(key)) - walking).abs() < 0.001, "{key:?}");
        }
    }

    /// Helps to test R9.5: The outline of the player looks like the continuous track of a tank
    #[test]
    fn track_turns_clockwise_when_moving_right() {
        let mut app = play(&small_level());
        walk(&mut app, KeyCode::ArrowRight, 3);
        assert!(track(&mut app).distance > 0.0);
    }

    /// Tests R9.5: The outline of the player looks like the continuous track of a tank, with long
    /// parts of alternating colors
    /// Tests R9.5.1: When the player moves to the right, the track rotates clockwise; to the left,
    /// counter-clockwise, so that the player seems to drive itself
    /// Tests R9.5.2: When the player moves 10 pixels to the right, its outline moves 10 pixels
    /// clockwise
    #[test]
    fn track_moves_as_far_as_the_player() {
        let mut app = play(&small_level());
        let start = player_body(&mut app).position.x;
        walk(&mut app, KeyCode::ArrowRight, 10);
        let moved = player_body(&mut app).position.x - start;
        assert!((track(&mut app).distance - moved).abs() < 0.001);
    }

    /// Helps to test R9.5: The outline of the player looks like the continuous track of a tank
    #[test]
    fn track_turns_counter_clockwise_when_moving_left() {
        let mut app = play(&small_level());
        walk(&mut app, KeyCode::ArrowLeft, 3);
        assert!(track(&mut app).distance < 0.0);
    }

    #[test]
    fn track_animation_shows_the_frame_of_the_distance() {
        let mut app = play(&small_level());
        walk(&mut app, KeyCode::ArrowRight, 3);
        let frame = track_frame(track(&mut app).distance);
        let expected = app.world().resource::<GameAssets>().player_frames[frame].clone();
        let mut query = app.world_mut().query_filtered::<&Sprite, With<Player>>();
        assert_eq!(query.single(app.world()).unwrap().image, expected);
    }

    /// Tests R5.4: In the menu screens and in the game, the control keys are always shown, only as
    /// the images of those keys, so that the game can be played well on a tablet
    /// Tests R5.4.1: At the bottom left, the left and right keys are shown next to each other, with
    /// the Escape key above these, with some empty vertical space
    /// Tests R5.4.2: At the bottom right, the up and down keys are shown next to each other, with
    /// the action key above these, with some empty vertical space
    /// Tests R5.4.3: The left, right, up and down keys are at least twice as big as the other keys
    /// Tests R5.4.4: The keys do not overlap with [the Ardean View](#6-ardean-view)
    #[test]
    fn the_control_keys_are_shown_in_the_bottom_corners() {
        // In the menu screens too
        for state in [AppState::Menu, AppState::About, AppState::Options] {
            let mut app = test_app();
            go_to(&mut app, state);
            app.update();
            assert_eq!(count::<ControlKey>(&mut app), 5, "{state:?}");
            assert_eq!(count::<EscapeKey>(&mut app), 1, "{state:?}");
        }
        let mut app = play(&small_level());
        app.update();
        assert_eq!(count::<ControlKey>(&mut app), 5);
        assert_eq!(count::<EscapeKey>(&mut app), 1);
        let left_corner = app
            .world_mut()
            .query_filtered::<Entity, With<ControlKeys>>()
            .single(app.world())
            .unwrap();
        let right_corner = app
            .world_mut()
            .query_filtered::<Entity, With<JumpKey>>()
            .single(app.world())
            .unwrap();
        let left_node = app.world().get::<Node>(left_corner).unwrap().clone();
        let right_node = app.world().get::<Node>(right_corner).unwrap().clone();
        assert_ne!(left_node.bottom, Val::Auto);
        assert_ne!(left_node.left, Val::Auto);
        assert_ne!(right_node.bottom, Val::Auto);
        assert_ne!(right_node.right, Val::Auto);
        // Each corner is a column: a smaller key on top, some empty space, then two big keys in a row
        let children = |app: &App, entity: Entity| -> Vec<Entity> {
            app.world()
                .get::<Children>(entity)
                .unwrap()
                .iter()
                .collect()
        };
        let action_of =
            |app: &App, entity: Entity| app.world().get::<ControlKey>(entity).map(|key| key.0);
        let height = |app: &App, entity: Entity| {
            let Val::Px(height) = app.world().get::<Node>(entity).unwrap().height else {
                panic!("The height of a key is in pixels");
            };
            height
        };
        for (corner, node, top_is_escape, pair) in [
            (left_corner, &left_node, true, [Action::Left, Action::Right]),
            (right_corner, &right_node, false, [Action::Up, Action::Down]),
        ] {
            assert_eq!(node.flex_direction, FlexDirection::Column);
            let Val::Px(gap) = node.row_gap else {
                panic!("The empty space is in pixels");
            };
            assert!(gap >= 8.0);
            let [top, row] = children(&app, corner)[..] else {
                panic!("A corner has a key on top and a row of keys");
            };
            if top_is_escape {
                assert!(app.world().get::<EscapeKey>(top).is_some());
            } else {
                assert_eq!(action_of(&app, top), Some(Action::Act));
            }
            let keys = children(&app, row);
            let actions: Vec<_> = keys
                .iter()
                .map(|&key| action_of(&app, key).unwrap())
                .collect();
            assert_eq!(actions, pair);
            for &key in &keys {
                assert!(height(&app, key) >= 2.0 * height(&app, top));
            }
        }
    }

    /// Helps to test R5.4: the Escape key is above the left and right keys
    #[test]
    fn pressing_the_symbol_of_escape_presses_escape() {
        let mut app = play(&small_level());
        app.update();
        let escape = app
            .world_mut()
            .query_filtered::<Entity, With<EscapeKey>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(escape).insert(bevy::ui::Pressed);
        app.update();
        assert!(
            app.world()
                .resource::<ButtonInput<KeyCode>>()
                .pressed(KeyCode::Escape)
        );
        assert_eq!(
            app.world().get::<ImageNode>(escape).unwrap().color,
            ACTIVE_KEY_COLOR
        );
        // Escape goes back to the menu, where the Escape key is no longer pressed
        for _ in 0..3 {
            app.update();
        }
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .pressed(KeyCode::Escape)
        );
    }

    /// Tests R5.5: The controls provide for the game being played on either a regular desktop and a tablet:
    /// the symbols of the control keys can be pressed/clicked at all times
    /// and do exactly the same as pressing these keys on a keyboard
    #[test]
    fn pressing_the_symbol_of_a_control_key_presses_that_key() {
        let mut app = play(&small_level());
        app.update();
        let right = app
            .world_mut()
            .query::<(Entity, &ControlKey)>()
            .iter(app.world())
            .find(|(_, key)| key.0 == Action::Right)
            .unwrap()
            .0;
        let start = player_body(&mut app).position.x;
        app.world_mut().entity_mut(right).insert(bevy::ui::Pressed);
        for _ in 0..20 {
            app.update();
        }
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(keys.pressed(KeyCode::ArrowRight));
        assert!(player_body(&mut app).position.x > start + 8.0);
        app.world_mut()
            .entity_mut(right)
            .remove::<bevy::ui::Pressed>();
        app.update();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!keys.pressed(KeyCode::ArrowRight));
    }

    /// Tests R13.14: In Beginner mode, the number of flashbangs of the player is shown in the same
    /// corner as where the lives are shown in the game screen
    /// Tests R13.14.1: The number of flashbangs is shown below the lives, in the same way as the
    /// lives are displayed: their number, an 'x' and a smaller image of a flashbang
    /// Tests R13.14.2: In Expert mode, the number of flashbangs is never shown
    #[test]
    fn the_flashbangs_are_shown_below_the_lives_in_beginner_mode() {
        let mut app = play(&small_level());
        app.update();
        let flashbang_text = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&crate::svg::OutlinedText, With<FlashbangText>>()
                .iter(app.world())
                .map(|text| text.0.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(flashbang_text(&mut app), vec!["3x"]);
        let node = app
            .world_mut()
            .query_filtered::<&Node, With<FlashbangDisplay>>()
            .single(app.world())
            .unwrap()
            .clone();
        let lives = app
            .world_mut()
            .query_filtered::<&Node, With<LivesDisplay>>()
            .single(app.world())
            .unwrap()
            .clone();
        assert_eq!(node.right, lives.right);
        assert_eq!(node.left, Val::Auto);
        let (Val::Px(top), Val::Px(lives_top)) = (node.top, lives.top) else {
            panic!("The tops are in pixels");
        };
        assert!(top >= lives_top + 32.0);
        // It is updated
        press(&mut app, KeyCode::F5);
        app.update();
        assert_eq!(flashbang_text(&mut app), vec!["4x"]);
        // In Expert mode, it is never shown
        let mut app = test_app();
        app.insert_resource(crate::flashbang::GameMode::Expert);
        let path = temp_level_path("expert");
        small_level().save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        assert_eq!(count::<FlashbangDisplay>(&mut app), 0);
    }

    /// Tests R9.12: When a player finishes a level with thick skin, the player starts the next level
    /// with thick skin too
    #[test]
    fn thick_skin_stays_into_the_next_level() {
        let mut app = play(&level_with_finish());
        let player = player_body(&mut app);
        add_cross(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        assert_eq!(count::<ThickSkin>(&mut app), 1);
        app.world_mut().insert_resource(LevelCleared::new());
        for _ in 0..((LEVEL_CLEARED_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        go_to(&mut app, AppState::Playing);
        app.update();
        assert_eq!(count::<ThickSkin>(&mut app), 1);
        // Also when skipping a level, in developer mode
        press(&mut app, KeyCode::F4);
        app.update();
        app.update();
        assert_eq!(count::<ThickSkin>(&mut app), 1);
        // After dying, the player has no thick skin anymore
        let mut players = app.world().resource::<Players>().clone();
        players.die();
        assert!(!players.thick_skin[players.current]);
    }

    /// Tests R9.7: The player can push a walker enemy, by walking against a side of it without
    /// a spike. This way, the player can push a walker enemy into a lower area.
    /// A walker enemy that falls into quicksand sinks into it, and dies when its head is under the quicksand
    #[test]
    fn the_player_can_push_a_walker_into_quicksand() {
        let mut level = tests_support::flat_level();
        // A lower area with quicksand at columns 12 and 13, two blocks deep
        for column in [12, 13] {
            level.set_tile(column, 12, Tile::Empty);
            level.set_tile(column, 13, Tile::Quicksand);
            level.set_tile(column, 14, Tile::Quicksand);
        }
        level.set_tile(11, 12, Tile::PitEdge);
        level.set_tile(14, 12, Tile::PitEdge);
        for column in 0..40 {
            if !(11..=14).contains(&column) {
                level.set_tile(column, 12, Tile::Ground);
            }
        }
        level.set_tile(2, 11, Tile::PlayerStart);
        level.set_tile(2, 12, Tile::Ground);
        level.set_tile(8, 11, Tile::WalkEnemy);
        let mut app = play(&level);
        hold(&mut app, KeyCode::ArrowRight);
        let mut sinking = false;
        let mut pushed_away = false;
        for _ in 0..600 {
            app.update();
            let walkers: Vec<Body> = app
                .world_mut()
                .query_filtered::<&Body, With<WalkEnemy>>()
                .iter(app.world())
                .copied()
                .collect();
            if walkers.is_empty() {
                pushed_away = true;
                break;
            }
            let level = app.world().resource::<CurrentLevel>().0.clone();
            // The walker falls into the lower area: the player stops pushing
            if walkers
                .iter()
                .any(|walker| walker.position.y - walker.size.y / 2.0 < 3.0 * TILE_SIZE - 1.0)
            {
                release(&mut app, KeyCode::ArrowRight);
            }
            sinking |= walkers
                .iter()
                .any(|walker| crate::physics::in_quicksand(&level, walker));
        }
        release(&mut app, KeyCode::ArrowRight);
        assert!(sinking);
        assert!(pushed_away);
        assert!(!died(&app));
        // A walker against a wall cannot be pushed: the player bounces off it
        let mut level = tests_support::flat_level();
        level.set_tile(9, 12, Tile::Ground);
        level.set_tile(8, 12, Tile::WalkEnemy);
        let mut app = play(&level);
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..200 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowRight);
        assert!(!died(&app));
        let walker = *app
            .world_mut()
            .query_filtered::<&Body, With<WalkEnemy>>()
            .single(app.world())
            .unwrap();
        assert!(!player_body(&mut app).overlaps(&walker));
    }

    /// Tests R9.4: At the start of a level there is an invisible wall, so that neither the player
    /// nor enemies can fall off the level at its left side
    #[test]
    fn the_player_cannot_walk_off_the_left_side_of_the_level() {
        let mut app = play(&small_level());
        hold(&mut app, KeyCode::ArrowLeft);
        for _ in 0..120 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowLeft);
        assert!(!died(&app));
        let body = player_body(&mut app);
        assert!(body.position.x - body.size.x / 2.0 >= 0.0);
        // A walker enemy that walks to the left turns around at the invisible wall
        let mut level = tests_support::flat_level();
        level.set_tile(3, 12, Tile::WalkEnemy);
        let mut app = play(&level);
        tests_support::set_player(
            &mut app,
            Vec2::new(12.5 * TILE_SIZE, 2.5 * TILE_SIZE),
            Vec2::ZERO,
        );
        let mut turned = false;
        for _ in 0..200 {
            app.update();
            let (walker, direction) = {
                let mut query = app.world_mut().query::<(&Body, &WalkEnemy)>();
                let (body, walker) = query.single(app.world()).unwrap();
                (*body, walker.direction)
            };
            assert!(walker.position.x - walker.size.x / 2.0 >= 0.0);
            turned |= direction > 0.0;
        }
        assert!(turned);
    }

    /// Tests R9.3: The player is always in the center of the screen, and can move left and right
    #[test]
    fn player_is_always_in_the_center_of_the_screen() {
        let mut app = play(&small_level());
        app.update();
        assert_eq!(camera_position(&mut app), player_body(&mut app).position);
        let mut body = player_body(&mut app);
        body.position = Vec2::new(100.0, 150.0);
        set_player_body(&mut app, body);
        app.update();
        assert_eq!(camera_position(&mut app), player_body(&mut app).position);
    }

    /// A level with a lower area with quicksand of two blocks deep, under an empty block,
    /// at columns 5 to 8, with ground below it
    fn quicksand_level() -> Level {
        let mut level = Level::new(40, 15);
        for column in 0..40 {
            for row in 10..15 {
                level.set_tile(column, row, Tile::Ground);
            }
        }
        for column in 5..9 {
            level.set_tile(column, 10, Tile::Empty);
            level.set_tile(column, 11, Tile::Quicksand);
            level.set_tile(column, 12, Tile::Quicksand);
        }
        level.set_tile(2, 9, Tile::PlayerStart);
        level
    }

    /// Helps to test R10.3: quicksand does not kill the player that touches it: the player sinks
    /// slowly into it and cannot jump out of it. The player dies when its head is under the quicksand
    #[test]
    fn the_player_sinks_into_quicksand_and_dies_when_its_head_is_under_it() {
        let mut app = play(&quicksand_level());
        // The surface of the quicksand: row 11 is 4 blocks from the bottom of the level of 15 blocks
        let surface = 4.0 * TILE_SIZE;
        let mut body = player_body(&mut app);
        body.position = Vec2::new(6.5 * TILE_SIZE, surface + body.size.y / 2.0 + 1.0);
        body.velocity = Vec2::ZERO;
        set_player_body(&mut app, body);
        // Touching it does not kill the player
        app.update();
        app.update();
        assert!(!died(&app));
        // The player sinks slowly, and cannot jump out of it
        let before = player_body(&mut app).position.y;
        hold(&mut app, KeyCode::ArrowUp);
        for _ in 0..10 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowUp);
        let after = player_body(&mut app).position.y;
        assert!(after < before, "{before} {after}");
        assert!(before - after < TILE_SIZE, "{before} {after}");
        assert!(!died(&app));
        // The player dies when its head is under the quicksand
        let mut dead = false;
        for _ in 0..600 {
            app.update();
            if died(&app) {
                dead = true;
                break;
            }
            let head = player_body(&mut app).position.y + player_body(&mut app).size.y / 2.0;
            assert!(head >= surface - 1.0, "{head}");
        }
        assert!(dead);
    }

    /// Helps to test R15.4: Every level ends with a vertical wall of white finish blocks, at the right
    #[test]
    fn touching_the_wall_of_finish_blocks_from_the_side_clears_the_level() {
        let mut level = small_level();
        for row in 0..13 {
            level.set_tile(8, row, Tile::Finish);
        }
        let mut app = play(&level);
        let mut body = player_body(&mut app);
        body.position = Vec2::new(7.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        set_player_body(&mut app, body);
        app.update();
        assert!(app.world().get_resource::<LevelCleared>().is_some());
    }

    /// Helps to test R2.5: There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens)
    #[test]
    fn player_2_is_drawn_as_drabk() {
        let mut app = play(&small_level());
        let mut players = Players::new(2);
        players.next();
        app.world_mut().insert_resource(players);
        app.update();
        let frames = app.world().resource::<GameAssets>().player_2_frames.clone();
        assert_eq!(frames.len(), crate::assets::TRACK_FRAMES);
        assert!(frames.contains(&player_image(&mut app)));
        // Drabk with thick skin
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(player).insert(ThickSkin);
        app.update();
        let frames = app
            .world()
            .resource::<GameAssets>()
            .player_2_thick_frames
            .clone();
        assert!(frames.contains(&player_image(&mut app)));
    }

    #[test]
    fn holding_shift_does_not_move_the_player_faster() {
        let walked = {
            let mut app = play(&small_level());
            let start = player_body(&mut app).position.x;
            walk(&mut app, KeyCode::ArrowRight, 30);
            player_body(&mut app).position.x - start
        };
        let with_shift = {
            let mut app = play(&small_level());
            let start = player_body(&mut app).position.x;
            hold(&mut app, KeyCode::ShiftLeft);
            walk(&mut app, KeyCode::ArrowRight, 30);
            player_body(&mut app).position.x - start
        };
        assert!((with_shift - walked).abs() < 0.001, "{with_shift} {walked}");
    }

    /// Tests R20.4: F2 zooms in and F3 zooms out
    #[test]
    fn f2_zooms_in_and_f3_zooms_out() {
        let mut app = play(&small_level());
        let start = main_camera_zoom(&mut app);
        press(&mut app, KeyCode::F2);
        assert!(main_camera_zoom(&mut app) < start);
        press(&mut app, KeyCode::F3);
        press(&mut app, KeyCode::F3);
        assert!(main_camera_zoom(&mut app) > start);
    }

    /// Tests R9.2: The game is zoomed in so that the player fills half of the screen's height
    #[test]
    fn player_fills_half_of_the_screen_height() {
        let mut app = play(&small_level());
        let visible_height = VIEW_HEIGHT * main_camera_zoom(&mut app);
        assert!((player_body(&mut app).size.y / visible_height - 0.5).abs() < 0.001);
    }

    /// Tests R9.1: A player is an nsana: 1 block wide and 2 blocks high, with 2 legs and 4 arms,
    /// 2 arms at each side
    #[test]
    fn a_player_is_one_block_wide_and_two_blocks_high() {
        let mut app = play(&small_level());
        assert_eq!(
            player_body(&mut app).size,
            Vec2::new(TILE_SIZE, 2.0 * TILE_SIZE)
        );
        for path in ["assets/sprites/player_1.svg", "assets/sprites/player_2.svg"] {
            let svg = std::fs::read_to_string(path).unwrap();
            assert!(svg.contains("width=\"16\" height=\"32\""), "{path}");
        }
        let outlines = std::fs::read_to_string("scripts/enemy_outlines.py").unwrap();
        assert!(outlines.contains("An nsana: 2 legs and 4 arms"));
    }

    /// Helps to test R20.4: F2 zooms in and F3 zooms out
    #[test]
    fn zoom_has_limits() {
        assert_eq!(zoomed(1.0, true), 1.0 / ZOOM_STEP);
        assert_eq!(zoomed(1.0, false), ZOOM_STEP);
        assert_eq!(zoomed(MIN_ZOOM, true), MIN_ZOOM);
        assert_eq!(zoomed(MAX_ZOOM, false), MAX_ZOOM);
    }

    /// Tests R12.2: A sound effect is played when the player jumps on an enemy
    #[test]
    fn stomping_a_walk_enemy_removes_it() {
        let mut app = play(&small_level());
        let walk_enemy = *app
            .world_mut()
            .query_filtered::<&Body, With<WalkEnemy>>()
            .single(app.world())
            .unwrap();
        let mut body = player_body(&mut app);
        body.position =
            walk_enemy.position + Vec2::new(0.0, f32::midpoint(walk_enemy.size.y, PLAYER_SIZE.y));
        body.velocity = Vec2::new(0.0, -100.0);
        set_player_body(&mut app, body);
        app.update();
        app.update();
        assert_eq!(count::<WalkEnemy>(&mut app), 0);
        assert_eq!(count::<StompSound>(&mut app), 1);
    }

    /// Wait until the level restarted after the player died,
    /// after the 'Start level' screen
    fn wait_for_restart(app: &mut App) {
        for _ in 0..((DEATH_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(app), AppState::LevelStart);
        for _ in 0..((crate::level_start::LEVEL_START_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(app), AppState::Playing);
    }

    /// Helps to test R13.19: When a player without lives left dies, a 'Game Over' screen is shown
    #[test]
    fn dying_costs_a_life_and_without_lives_left_the_game_is_over() {
        let mut app = play(&small_level());
        app.world_mut().insert_resource(Death::new());
        wait_for_restart(&mut app);
        assert_eq!(app.world().resource::<Players>().lives(), 2);
        app.world_mut().resource_mut::<Players>().lives[0] = 0;
        app.world_mut().insert_resource(Death::new());
        for _ in 0..((DEATH_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::GameOver);
    }

    #[test]
    fn with_two_players_the_other_player_plays_after_a_death() {
        let mut app = play(&small_level());
        let mut players = Players::new(2);
        players.levels[1] = 7;
        app.world_mut().insert_resource(players);
        app.world_mut().insert_resource(Death::new());
        for _ in 0..((DEATH_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        assert_eq!(app.world().resource::<Players>().number(), 2);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(7));
    }

    fn died(app: &App) -> bool {
        app.world().get_resource::<Death>().is_some()
    }

    #[test]
    fn walking_into_a_walk_enemy_kills_the_player() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position.x = 20.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..5 {
            app.update();
        }
        assert!(died(&app));
        wait_for_restart(&mut app);
        assert!(!died(&app));
        assert!(player_body(&mut app).position.x < 10.0 * TILE_SIZE);
    }

    /// Tests R13.18: When the player dies, [the 2D view](#7-the-2d-view) is shown for 5 seconds,
    /// with the text 'You died', and a 5 second song that fits the situation
    /// Tests R13.18.2: When the player dies, the player loses a life
    /// Tests R13.18.3: After the player has died, [the 'Start level' screen](#start-level-screen)
    /// is shown
    /// Tests R13.18.4: With two players, after a player has died, the other player plays: if player
    /// 1 just died, player 2 plays next
    #[test]
    fn dying_shows_the_regular_view_and_you_died_and_plays_the_death_song() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position = Vec2::new(30.5 * TILE_SIZE, DEATH_HEIGHT - 1.0);
        set_player_body(&mut app, body);
        app.update();
        app.update();
        assert!(died(&app));
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
        let mut query = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<DeathText>>();
        assert_eq!(
            query.single(app.world()).unwrap().0,
            death_text(crate::locale::Language::English)
        );
        assert_eq!(count::<DeathMusic>(&mut app), 1);
    }

    /// Tests R13.18.1: when the player dies, the game zooms out to the zoom of the 2D view,
    /// so that the player can see what happened to the character
    #[test]
    fn dying_zooms_out() {
        let mut app = play(&small_level());
        app.update();
        assert!((main_camera_zoom(&mut app) - DEFAULT_ZOOM).abs() < 0.0001);
        app.world_mut().insert_resource(Death::new());
        app.update();
        assert!((main_camera_zoom(&mut app) - REGULAR_ZOOM).abs() < 0.0001);
    }

    #[test]
    fn player_cannot_move_while_dead() {
        let mut app = play(&small_level());
        app.world_mut().insert_resource(Death::new());
        app.update();
        let start = player_body(&mut app).position;
        walk(&mut app, KeyCode::ArrowRight, 10);
        assert_eq!(player_body(&mut app).position, start);
    }

    #[test]
    fn level_restarts_5_seconds_after_dying() {
        let mut app = play(&small_level());
        app.world_mut().insert_resource(Death::new());
        for _ in 0..((DEATH_SECONDS / 0.02) as usize - 10) {
            app.update();
        }
        assert!(died(&app));
        for _ in 0..15 {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        for _ in 0..((crate::level_start::LEVEL_START_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert!(!died(&app));
        assert_eq!(count::<DeathText>(&mut app), 0);
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
    }

    /// Helps to test R5.2: Escape goes back to the main menu
    #[test]
    fn escape_while_dead_goes_back_to_the_menu() {
        let mut app = play(&small_level());
        app.world_mut().insert_resource(Death::new());
        app.update();
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
        assert!(!died(&app));
    }

    /// Give the player thick skin, then let it walk into a walker enemy
    fn hit_big_player() -> App {
        let mut app = play(&small_level());
        let player = player_body(&mut app);
        add_cross(&mut app, player.position + Vec2::new(4.0, 0.0));
        app.update();
        let mut body = player_body(&mut app);
        body.position.x = 20.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    /// The image of the player
    fn player_image(app: &mut App) -> Handle<Image> {
        app.world_mut()
            .query_filtered::<&Sprite, With<Player>>()
            .single(app.world())
            .unwrap()
            .image
            .clone()
    }

    fn invincible(app: &mut App) -> bool {
        app.world_mut()
            .query_filtered::<(), (With<Player>, With<Invincible>)>()
            .iter(app.world())
            .count()
            == 1
    }

    fn player_visibility(app: &mut App) -> Visibility {
        *app.world_mut()
            .query_filtered::<&Visibility, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    /// Tests R9.11: When a player with thick skin is hit, the player loses its thick skin
    #[test]
    fn hit_player_with_thick_skin_loses_it_and_is_invincible() {
        let mut app = hit_big_player();
        assert!(!died(&app));
        assert_eq!(count::<ThickSkin>(&mut app), 0);
        assert_eq!(player_body(&mut app).size, PLAYER_SIZE);
        assert!(invincible(&mut app));
        assert_eq!(count::<HitSound>(&mut app), 1);
        // Touching the enemy again while invincible does nothing
        for _ in 0..10 {
            app.update();
        }
        assert!(!died(&app));
    }

    #[test]
    fn invincible_player_flickers_for_5_seconds() {
        let mut app = hit_big_player();
        let mut visibilities = std::collections::HashSet::new();
        for _ in 0..20 {
            app.update();
            visibilities.insert(format!("{:?}", player_visibility(&mut app)));
        }
        assert_eq!(visibilities.len(), 2);
        // Move away from the enemy, then wait until the invincibility is over
        let mut body = player_body(&mut app);
        body.position.x = 5.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..((INVINCIBLE_SECONDS / 0.02) as usize) {
            app.update();
        }
        assert!(!invincible(&mut app));
        assert_eq!(player_visibility(&mut app), Visibility::Inherited);
    }

    /// A small level that ends with finish blocks
    fn level_with_finish() -> Level {
        let mut level = small_level();
        level.set_tile(5, 13, Tile::Finish);
        level
    }

    fn cleared(app: &App) -> bool {
        app.world().get_resource::<LevelCleared>().is_some()
    }

    fn run_time(app: &App) -> crate::run_time::RunTime {
        *app.world().resource::<crate::run_time::RunTime>()
    }

    /// Tests R4.3: The game tracks how much time is spent in a run. Only time in the levels is counted,
    /// i.e. from the moment a first key is pressed to the moment the last key is pressed to touch
    /// the finish line
    #[test]
    fn the_time_in_a_run_is_tracked() {
        let mut app = play(&level_with_finish());
        // No key pressed yet: the time does not count
        for _ in 0..10 {
            app.update();
        }
        assert!(run_time(&app).level.abs() < f32::EPSILON);
        // From the first key on, it counts, until the finish line is touched
        walk(&mut app, KeyCode::ArrowRight, 30);
        assert!(cleared(&app));
        let time = run_time(&app);
        assert!(time.last_level > 0.0);
        assert!((time.total - time.last_level).abs() < 0.001);
        // While the happy song plays, no time is counted
        for _ in 0..10 {
            app.update();
        }
        assert!((run_time(&app).total - time.total).abs() < 0.001);
        // A new run starts at the main menu
        go_to(&mut app, AppState::Menu);
        assert!(run_time(&app).total.abs() < f32::EPSILON);
    }

    /// Tests R13.21.4: The times shown when the level is cleared are readable:
    /// these are shown at the size of their font, and are not stretched
    #[test]
    fn the_times_are_shown_at_the_size_of_their_font() {
        let mut app = play(&level_with_finish());
        walk(&mut app, KeyCode::ArrowRight, 30);
        app.update();
        let (image, node) = app
            .world_mut()
            .query_filtered::<(&ImageNode, &Node), With<crate::run_time::RunTimeText>>()
            .single(app.world())
            .map(|(image, node)| (image.image.clone(), node.clone()))
            .unwrap();
        let size = app
            .world()
            .resource::<Assets<Image>>()
            .get(&image)
            .unwrap()
            .size_f32();
        assert_eq!(node.width, px(size.x));
        assert_eq!(node.height, px(size.y));
    }

    /// Tests R13.21.3: When the level is cleared, both the time spent in the level is shown,
    /// as well as the total time in the run
    #[test]
    fn clearing_a_level_shows_the_times() {
        let mut app = play(&level_with_finish());
        assert_eq!(count::<crate::run_time::RunTimeText>(&mut app), 0);
        walk(&mut app, KeyCode::ArrowRight, 30);
        app.update();
        let text = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<crate::run_time::RunTimeText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        let time = run_time(&app);
        assert!(
            text.contains(&crate::run_time::format_time(time.last_level)),
            "{text}"
        );
        assert!(
            text.contains(&crate::run_time::format_time(time.total)),
            "{text}"
        );
        assert!(text.contains("Level") && text.contains("Total"), "{text}");
    }

    /// Tests R13.21: When the player touches a finish block, the level is cleared
    #[test]
    fn standing_on_a_finish_block_clears_the_level() {
        let mut app = play(&level_with_finish());
        assert!(!cleared(&app));
        walk(&mut app, KeyCode::ArrowRight, 30);
        assert!(cleared(&app));
        assert_eq!(count::<LevelClearedMusic>(&mut app), 1);
        // The player cannot move while the happy song plays
        let start = player_body(&mut app).position;
        walk(&mut app, KeyCode::ArrowRight, 10);
        assert_eq!(player_body(&mut app).position, start);
    }

    /// Tests R20.6: F5 gives the player an extra life, an extra flashbang and an extra key
    #[test]
    fn f5_gives_an_extra_life() {
        let mut app = play(&small_level());
        app.update();
        let lives = |app: &App| app.world().resource::<Players>().lives();
        assert_eq!(lives(&app), 3);
        let flashbangs = app.world().resource::<Players>().flashbangs[0];
        assert!(app.world().resource::<Players>().keys[0].is_empty());
        press(&mut app, KeyCode::F5);
        assert_eq!(lives(&app), 4);
        assert_eq!(
            app.world().resource::<Players>().flashbangs[0],
            flashbangs + 1
        );
        assert_eq!(app.world().resource::<Players>().keys[0].len(), 1);
        press(&mut app, KeyCode::F5);
        assert_eq!(app.world().resource::<Players>().keys[0].len(), 2);
        app.world_mut().resource_mut::<Players>().lives[0] -= 1;
        // The lives shown are updated too
        app.update();
        let shown = app
            .world_mut()
            .query_filtered::<&crate::svg::OutlinedText, With<LivesText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(shown, "4x");
    }

    /// Tests R20.5: F4 skips to the next level directly, without delay: without the 'Start level' screen
    #[test]
    fn pressing_f4_skips_to_the_next_level_directly() {
        let mut app = play(&small_level());
        app.update();
        press(&mut app, KeyCode::F4);
        app.update();
        app.update();
        assert!(!cleared(&app));
        assert_eq!(count::<LevelClearedMusic>(&mut app), 0);
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(2));
        // Level 2 is played: it is wider than the small level
        assert!(app.world().resource::<CurrentLevel>().0.width() > small_level().width());
        assert_eq!(count::<Player>(&mut app), 1);
    }

    /// Tests R13.21.1: To indicate that the level is cleared, a 5 second happy song is played,
    /// as well as the 2D view is shown for these 5 seconds
    #[test]
    fn clearing_a_level_plays_a_happy_song_and_shows_the_2d_view() {
        let mut app = play(&level_with_finish());
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
        walk(&mut app, KeyCode::ArrowRight, 30);
        assert!(cleared(&app));
        assert_eq!(count::<LevelClearedMusic>(&mut app), 1);
        assert!((LEVEL_CLEARED_SECONDS - 5.0).abs() < f32::EPSILON);
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
    }

    /// Tests R13.21.2: After the song, the 'Start level' screen is shown for the next level.
    /// With two players, it is shown for the other player, if that player has lives left
    #[test]
    fn clearing_a_level_starts_the_next_level() {
        let mut app = play(&level_with_finish());
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(1));
        app.world_mut().insert_resource(LevelCleared::new());
        for _ in 0..((LEVEL_CLEARED_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        assert!(!cleared(&app));
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(2));
        assert_eq!(
            app.world().resource::<LevelPath>().0,
            PathBuf::from(level_path(2))
        );
    }

    #[test]
    fn with_two_players_the_other_player_plays_after_clearing_a_level() {
        let mut app = play(&level_with_finish());
        app.world_mut().insert_resource(Players::new(2));
        app.world_mut().insert_resource(LevelCleared::new());
        for _ in 0..((LEVEL_CLEARED_SECONDS / 0.02) as usize + 5) {
            app.update();
        }
        assert_eq!(state(&app), AppState::LevelStart);
        let players = app.world().resource::<Players>();
        assert_eq!(players.number(), 2);
        assert_eq!(players.levels, [2, 1]);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(1));
    }

    #[test]
    fn going_to_the_menu_starts_again_at_level_1() {
        let mut app = play(&level_with_finish());
        app.world_mut().insert_resource(LevelNumber(5));
        go_to(&mut app, AppState::Menu);
        assert_eq!(*app.world().resource::<LevelNumber>(), LevelNumber(1));
        assert_eq!(
            app.world().resource::<LevelPath>().0,
            LevelPath::default().0
        );
    }

    /// Tests R13.22: Clearing the last level shows the 'Game Won' screen: it shows that the player
    #[test]
    fn clearing_the_last_level_wins_the_game() {
        let mut app = play(&level_with_finish());
        app.world_mut().insert_resource(LevelNumber(LEVEL_COUNT));
        app.world_mut().insert_resource(LevelCleared::new());
        for _ in 0..((LEVEL_CLEARED_SECONDS / 0.02) as usize - 10) {
            app.update();
        }
        assert_eq!(state(&app), AppState::Playing);
        for _ in 0..15 {
            app.update();
        }
        assert_eq!(state(&app), AppState::GameWon);
        assert!(!cleared(&app));
    }

    #[test]
    fn level_cleared_has_a_default() {
        assert_eq!(
            LevelCleared::default().0.duration().as_secs_f32(),
            LEVEL_CLEARED_SECONDS
        );
    }

    #[test]
    fn death_has_a_default() {
        assert_eq!(Death::default().0.duration().as_secs_f32(), DEATH_SECONDS);
    }

    #[test]
    fn falling_into_a_pit_kills_the_player() {
        let mut app = play(&small_level());
        let mut body = player_body(&mut app);
        body.position = Vec2::new(30.5 * TILE_SIZE, DEATH_HEIGHT - 1.0);
        set_player_body(&mut app, body);
        app.update();
        app.update();
        assert!(died(&app));
        wait_for_restart(&mut app);
        assert!(player_body(&mut app).position.x < 10.0 * TILE_SIZE);
    }

    #[test]
    fn walk_enemies_fall_into_pits() {
        let mut level = small_level();
        level.set_tile(20, 12, Tile::Empty);
        level.set_tile(33, 12, Tile::WalkEnemy);
        let mut app = play(&level);
        let mut body = player_body(&mut app);
        body.position.x = 25.0 * TILE_SIZE;
        set_player_body(&mut app, body);
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(count::<WalkEnemy>(&mut app), 0);
    }

    #[test]
    fn walk_enemies_far_away_do_not_move() {
        let mut level = small_level();
        level.set_tile(20, 12, Tile::Empty);
        level.set_tile(39, 12, Tile::WalkEnemy);
        let mut app = play(&level);
        app.update();
        let walk_enemy = *app
            .world_mut()
            .query_filtered::<&Body, With<WalkEnemy>>()
            .single(app.world())
            .unwrap();
        assert_eq!(walk_enemy.position.x, 39.5 * TILE_SIZE);
    }

    /// Tests R5.2: Escape goes back to the main menu
    /// Helps to test R5.2: Escape goes back to the main menu
    #[test]
    fn escape_goes_back_to_the_menu() {
        let mut app = play(&small_level());
        press(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), AppState::Menu);
        app.update();
        // The level of the game is gone: the menu shows its own level
        let players = app
            .world_mut()
            .query_filtered::<(), (With<Player>, Without<Flying>)>()
            .iter(app.world())
            .count();
        assert_eq!(players, 0);
        assert_eq!(app.world().resource::<CurrentLevel>().0.height(), 20);
    }

    #[test]
    fn controls_follow_the_keys() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::ArrowRight);
        keys.press(KeyCode::ArrowUp);
        keys.press(KeyCode::ShiftLeft);
        let bindings = KeyBindings::default();
        assert_eq!(
            read_controls(&keys, &bindings),
            Controls {
                left: false,
                right: true,
                jump: true,
                down: false
            }
        );
        // The keys can be changed
        let mut bindings = KeyBindings::default();
        bindings.set(Action::Left, KeyCode::KeyJ);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyJ);
        assert!(read_controls(&keys, &bindings).left);
    }

    /// Tests R5.1.1: Holding the action key for three seconds triggers a flashbang
    #[test]
    fn holding_the_action_key_triggers_a_flashbang() {
        let mut app = play(&small_level());
        app.update();
        app.world_mut()
            .resource_mut::<KeyBindings>()
            .set(Action::Act, KeyCode::KeyX);
        let before = app.world().resource::<Players>().flashbangs[0];
        hold(&mut app, KeyCode::KeyX);
        for _ in 0..((3.0 / 0.02) as usize + 5) {
            app.update();
        }
        release(&mut app, KeyCode::KeyX);
        assert_eq!(app.world().resource::<Players>().flashbangs[0], before - 1);
    }

    /// The up key makes the player jump; the action key does not
    /// Helps to test R5.1: By default, the arrow keys move, the up key (the up arrow) makes the player jump
    #[test]
    fn the_up_key_jumps_and_the_action_key_does_not() {
        let mut app = play(&small_level());
        for _ in 0..30 {
            app.update();
        }
        let ground = player_body(&mut app).position.y;
        hold(&mut app, KeyCode::Space);
        for _ in 0..10 {
            app.update();
        }
        release(&mut app, KeyCode::Space);
        assert!((player_body(&mut app).position.y - ground).abs() < 1.0);
        hold(&mut app, KeyCode::ArrowUp);
        for _ in 0..10 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowUp);
        assert!(player_body(&mut app).position.y > ground + 8.0);
    }

    /// Tests R5.6: Whenever a key is active (e.g. the action key is pressed or clicked),
    /// this is made visible by highlighting that key
    #[test]
    fn an_active_key_is_highlighted() {
        let mut app = play(&small_level());
        app.update();
        let color_of = |app: &mut App, action: Action| {
            app.world_mut()
                .query::<(&ControlKey, &ImageNode)>()
                .iter(app.world())
                .find(|(key, _)| key.0 == action)
                .unwrap()
                .1
                .color
        };
        assert_eq!(color_of(&mut app, Action::Act), Color::WHITE);
        hold(&mut app, KeyCode::Space);
        app.update();
        assert_eq!(color_of(&mut app, Action::Act), ACTIVE_KEY_COLOR);
        assert_eq!(color_of(&mut app, Action::Left), Color::WHITE);
        release(&mut app, KeyCode::Space);
        app.update();
        assert_eq!(color_of(&mut app, Action::Act), Color::WHITE);
    }

    /// Tests R7.1: The 2D view shows the level as a regular 2D platform game would: its blocks, the
    /// players, the enemies and the items as their sprites
    /// Tests R7.1.1: The 2D view is shown in [developer mode](#20-developer-mode) (with F1), after
    /// triggering a flashbang, after dying, and while a level is cleared
    /// Tests R7.1.2: When the 2D view is not shown, only [the Ardean View](#6-ardean-view) is shown
    #[test]
    fn the_2d_view_is_shown_only_at_some_moments() {
        let mut app = play(&small_level());
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
        assert!(count::<TileCell>(&mut app) > 0);
        assert_eq!(count::<Player>(&mut app), 1);
        app.world_mut().insert_resource(TwoDView(true));
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
        app.world_mut().insert_resource(TwoDView(false));
        app.world_mut()
            .insert_resource(crate::flashbang::FlashbangTime(5.0));
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
        app.world_mut()
            .insert_resource(crate::flashbang::FlashbangTime(0.0));
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Hidden);
        app.world_mut().insert_resource(Death::new());
        app.update();
        assert_eq!(regular_view_visibility(&mut app), Visibility::Inherited);
    }
}
