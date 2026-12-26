//! Take a screenshot of a screen of the game, for the website.
//!
//! Usage, from the root of the repository:
//!
//! ```bash
//! cargo run --example screenshot -- menu docs/screenshots/menu.png
//! ```
//!
//! The screen is one of `menu`, `menu_2_players`, `about`, `playing`, `walking`,
//! `dying`, `items`, `menu_enter`, `level_2`, `level_start`, `options`,
//! `level:<number>:<column>`, `ardean:<number>:<column>`, `flashbang:<number>:<column>`
//! `tutorial` or `game_over`,
//! where `menu_2_players` is the menu after pressing the right arrow,
//! `walking` is playing after walking to the right for a while,
//! `dying` is what is shown just after the player died,
//! `items` is a player with thick skin, next to a cross and an extra life, in the 2D view,
//! `menu_enter` is the first menu after pressing F1,
//! `level_2` is level 2 near a `plant_enemy`, with its plant out, in the 2D view,
//! `level_start` is the 'Start level' screen after starting a game,
//! `options` is the 'Options' screen,
//! `ardean:<number>:<column>` is that place in a level in the Ardean View only,
//! `flashbang:<number>:<column>` is that place while a flashbang is active,
//! `tutorial` is the start of the tutorial level,
//! `cleared:<number>:<column>` is a player that clears the level by touching the finish blocks there,
//! and `game_over` is the 'Game Over' screen.
//! With `SCREENSHOT_LANGUAGE=sv`, the screenshot is in Swedish.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use punl::app_state::AppState;
use punl::assets::GameAssets;
use punl::game::{Invincible, LevelNumber, LevelPath, Player, spawn_cross, spawn_extra_life};
use punl::level::level_path;
use punl::physics::Body;
use punl::players::Players;

/// The player cannot be hurt, so that a screenshot shows the level with its enemies
#[derive(Resource)]
struct PlayerInvincible;

/// Keep the player invincible
/// For `ardean_view`, only the Ardean View is shown: the player is hidden
fn hide_player(target: Res<Target>, mut players: Query<&mut Visibility, With<Player>>) {
    if target.name == "ardean_view" {
        for mut visibility in &mut players {
            *visibility = Visibility::Hidden;
        }
    }
}

/// An invincible player flickers: in a screenshot, it is always shown,
/// so that it is clear where its shadow comes from
fn show_invincible_player(
    target: Res<Target>,
    invincible: Option<Res<PlayerInvincible>>,
    mut players: Query<&mut Visibility, (With<Player>, Without<punl::game::Flying>)>,
) {
    if invincible.is_some() && target.name != "ardean_view" {
        for mut visibility in &mut players {
            *visibility = Visibility::Inherited;
        }
    }
}

fn keep_invincible(
    mut commands: Commands,
    invincible: Option<Res<PlayerInvincible>>,
    players: Query<Entity, With<Player>>,
) {
    if invincible.is_some() {
        for player in &players {
            commands
                .entity(player)
                .insert(Invincible(Timer::from_seconds(1000.0, TimerMode::Once)));
        }
    }
}

#[derive(Resource)]
struct Target {
    state: AppState,
    path: String,
    name: String,
}

/// The place of a screen of a level, such as 'level:4:180': its level number and column
fn place_of(name: &str) -> Option<(usize, f32)> {
    let place = ["level:", "ardean:", "flashbang:", "cleared:", "houses:"]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))?;
    let (number, column) = place.split_once(':').expect("Use 'level:number:column'");
    Some((number.parse().unwrap(), column.parse().unwrap()))
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    assert_eq!(arguments.len(), 3, "Usage: screenshot [screen] [file.png]");
    let state = match arguments[1].as_str() {
        "menu" | "menu_2_players" | "menu_enter" | "level_start" => AppState::Menu,
        "game_over" => AppState::GameOver,
        "game_won" => AppState::GameWon,
        "options" => AppState::Options,
        // 'level:4:180' is level 4, around column 180, in the 2D view, with an invincible player
        other if place_of(other).is_some() => AppState::Playing,
        "about" => AppState::About,
        // The opening sequence, in the Ardean View, or with the 2D view too
        "opening" | "opening_2d" => AppState::Opening,
        "playing" | "ardean_view" | "walking" | "dying" | "items" | "level_2"
        | "flashbang_fading" | "tutorial" => AppState::Playing,
        other => panic!("Unknown screen '{other}'"),
    };
    // In developer mode only when the F keys are needed, to show the 2D view
    let developer_mode = matches!(arguments[1].as_str(), "menu_enter" | "items" | "level_2")
        || arguments[1].starts_with("level:")
        || arguments[1].starts_with("houses:");
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(ImagePlugin::default_nearest())
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Punl: a 2D Journey".to_string(),
                    resolution: (768, 720).into(),
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins(punl::GamePlugin)
    .insert_resource(punl::developer::DeveloperMode(developer_mode))
    .insert_resource(Target {
        state,
        path: arguments[2].clone(),
        name: arguments[1].clone(),
    })
    .add_systems(PreUpdate, take_screenshot.after(bevy::input::InputSystems))
    .add_systems(Update, (keep_invincible, hide_player))
    .add_systems(PostUpdate, show_invincible_player);
    // The language, such as `SCREENSHOT_LANGUAGE=sv` for Swedish
    if std::env::var("SCREENSHOT_LANGUAGE").as_deref() == Ok("sv") {
        app.insert_resource(punl::locale::Language::Swedish);
    }
    if arguments[1] == "opening_2d" {
        app.insert_resource(punl::developer::TwoDView(true));
    }
    if arguments[1] == "tutorial" {
        app.insert_resource(punl::level_start::TutorialPlaying)
            .insert_resource(punl::game::LevelPath(punl::level::TUTORIAL_PATH.into()));
    }
    // With PUNL_COLOUR_BLIND=1, the screenshot uses the colour-blind colours
    if std::env::var("PUNL_COLOUR_BLIND").is_ok_and(|value| value == "1") {
        app.insert_resource(punl::colour_blind::ColourBlind(true));
    }
    app.run();
}

/// Press the keys of a screen: F1 for the 2D view, Enter to start a game
fn press_keys(name: &str, frame: u32, keys: &mut ButtonInput<KeyCode>) {
    if name == "menu_enter" || name == "level_2" {
        if frame == 30 && name == "menu_enter" || frame == 60 && name != "menu_enter" {
            keys.press(KeyCode::F1);
        } else {
            keys.release(KeyCode::F1);
        }
    }
    if name == "level_start" && frame == 30 {
        keys.press(KeyCode::Enter);
    }
}

fn take_screenshot(
    mut commands: Commands,
    mut frame: Local<u32>,
    target: Res<Target>,
    mut next_state: ResMut<NextState<AppState>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
    assets: Option<Res<GameAssets>>,
    mut players: Query<&mut Body, With<Player>>,
) {
    *frame += 1;
    let name = target.name.as_str();
    press_keys(name, *frame, &mut keys);
    if name == "game_over" && *frame == 5 {
        let mut players = Players::new(1);
        players.game_over[0] = true;
        commands.insert_resource(players);
    }
    if let Some((number, column)) = place_of(name) {
        if *frame == 5 {
            commands.insert_resource(LevelNumber(number));
            commands.insert_resource(LevelPath(level_path(number).into()));
        }
        if *frame == 15
            && let Ok(mut player) = players.single_mut()
        {
            // High in the air, so that it falls on the ground, also in the higher levels
            player.position = Vec2::new(column * 16.0, 14.0 * 16.0);
            player.velocity = Vec2::ZERO;
        }
        if *frame == 16 {
            commands.insert_resource(PlayerInvincible);
        }
        // With a key, the 2D view shows the houses below the closed doors
        if name.starts_with("houses:") && *frame == 20 {
            let mut players = Players::new(1);
            players.keys[0].insert(0);
            commands.insert_resource(players);
        }
        // The 2D view, in developer mode
        if (name.starts_with("level:") || name.starts_with("houses:")) && *frame == 60 {
            keys.press(KeyCode::F1);
        } else if *frame == 61 {
            keys.release(KeyCode::F1);
        }
        // A flashbang, fully shown
        if name.starts_with("flashbang:") && *frame == 240 {
            commands.insert_resource(punl::flashbang::FlashbangTime(
                punl::flashbang::FLASHBANG_SECONDS - 1.0,
            ));
        }
    }
    if name == "level_2" && *frame == 5 {
        commands.insert_resource(LevelNumber(2));
        commands.insert_resource(LevelPath(level_path(2).into()));
    }
    // In level 2, start just left of the first pipe with an enemy
    if name == "level_2"
        && *frame == 15
        && let Ok(mut player) = players.single_mut()
    {
        player.position.x = 92.0 * 16.0;
    }
    if name == "menu_2_players" && *frame == 30 {
        keys.press(KeyCode::ArrowRight);
    }
    if name == "items"
        && let (Some(assets), Ok(player)) = (assets, players.single())
    {
        let position = player.position;
        match *frame {
            30 => spawn_cross(&mut commands, &assets, position),
            50 => {
                spawn_cross(&mut commands, &assets, position + Vec2::new(-22.0, 0.0));
            }
            95 => spawn_extra_life(&mut commands, &assets, position + Vec2::new(22.0, 0.0)),
            60 => keys.press(KeyCode::F1),
            _ => keys.release(KeyCode::F1),
        }
    }
    if name == "walking" && (20..90).contains(&*frame) {
        keys.press(KeyCode::ArrowRight);
    } else {
        keys.release(KeyCode::ArrowRight);
    }
    if *frame == 10 && target.state != AppState::Menu {
        next_state.set(target.state);
    }
    // A flashbang whose 2D view is halfway fading out
    if name == "flashbang_fading" && *frame == 90 {
        commands.insert_resource(punl::flashbang::FlashbangTime(
            punl::flashbang::FLASHBANG_FADE_SECONDS / 2.0,
        ));
    }
    if name == "dying" && *frame == 60 {
        commands.insert_resource(punl::game::Death::new());
    }
    // In level 2, wait until the plant has come out of its pipe
    let screenshot_frame = if name.starts_with("cleared:") {
        // Soon after clearing the level, while the 2D view is shown
        60
    } else if name == "level_2" || place_of(name).is_some() {
        250
    } else if name == "level_start" {
        // Soon after starting the game, while the 'Start level' screen is shown
        40
    } else {
        100
    };
    if *frame == screenshot_frame {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(target.path.clone()));
    }
    if *frame == screenshot_frame + 60 {
        exit.write(AppExit::Success);
    }
}
