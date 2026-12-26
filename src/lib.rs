//! Punl: a 2D Journey is a true 2D platformer,
//! that shows the 1D world how a 2D character would see it.
//!
//! See [the website of the game](https://richelbilderbeek.github.io/punl/).

// Tests compare values that the game sets exactly
#![cfg_attr(test, allow(clippy::float_cmp))]

pub mod about;
pub mod app_state;
pub mod ardean_view;
pub mod assets;
pub mod balat_srar;
pub mod bounce;
pub mod bouncing;
pub mod colour_blind;
pub mod controls;
pub mod developer;
pub mod enemies;
pub mod enemy_sounds;
pub mod flashbang;
pub mod floating;
pub mod game;
pub mod game_over;
pub mod game_won;
pub mod houses;
pub mod journey;
pub mod key_text;
pub mod level;
pub mod level_start;
pub mod light;
pub mod locale;
pub mod menu;
pub mod menu_view;
pub mod mobs;
pub mod music;
pub mod nsana;
pub mod opening;
pub mod outline;
pub mod physics;
pub mod plant_enemy;
pub mod players;
pub mod ra_nifid;
pub mod rain;
pub mod requirements;
pub mod run_time;
pub mod spikes;
pub mod svg;
pub mod tahti_neml;
pub mod tba_kryd;
#[cfg(test)]
pub mod test_utils;
pub mod tutorial;
pub mod walkers;
pub mod wind;
pub mod zar_hyet;

use bevy::camera::ScalingMode;
use bevy::prelude::*;

/// Marks the camera
#[derive(Component)]
pub struct MainCamera;

/// The whole game, without the default Bevy plugins
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<app_state::AppState>()
            .insert_resource(ClearColor(Color::BLACK))
            .add_plugins(rain::RainPlugin)
            .add_plugins(wind::WindPlugin)
            .add_plugins(opening::OpeningPlugin)
            .add_plugins(zar_hyet::ZarHyetPlugin)
            .add_plugins(ra_nifid::RaNifidPlugin)
            .add_plugins(game::GamepadAnd2dViewPlugin)
            .add_plugins(houses::HousesPlugin)
            .add_plugins(nsana::NsanaPlugin)
            .add_plugins(tutorial::TutorialPlugin)
            .add_plugins(journey::JourneyPlugin)
            .add_plugins(mobs::MobsPlugin)
            .add_plugins(run_time::RunTimePlugin)
            .add_plugins(locale::LocalePlugin)
            .add_plugins(tahti_neml::TahtiNemlPlugin)
            .add_plugins(tba_kryd::TbaKrydPlugin)
            .add_plugins(balat_srar::BalatSrarPlugin)
            .add_plugins(light::LightPlugin)
            .add_plugins(colour_blind::ColourBlindPlugin)
            .add_plugins((
                menu::MenuPlugin,
                about::AboutPlugin,
                game::GamePlayPlugin,
                game_won::GameWonPlugin,
                level_start::LevelStartPlugin,
                game_over::GameOverPlugin,
                controls::ControlsPlugin,
                enemies::EnemiesPlugin,
                developer::DeveloperPlugin,
                music::MusicPlugin,
                ardean_view::ArdeanViewPlugin,
                bounce::BouncePlugin,
                enemy_sounds::EnemySoundsPlugin,
                flashbang::FlashbangPlugin,
                spikes::SpikesPlugin,
            ))
            .init_asset_loader::<svg::SvgLoader>()
            .add_systems(Startup, (spawn_camera, assets::load_assets));
    }
}

/// Spawn a camera that shows the height of a famous platform game
fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        MainCamera,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: game::VIEW_HEIGHT,
            },
            scale: game::DEFAULT_ZOOM,
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(game::VIEW_WIDTH / 2.0, game::VIEW_HEIGHT / 2.0, 0.0),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    #[test]
    fn there_is_one_camera() {
        let mut app = test_app();
        assert_eq!(count::<MainCamera>(&mut app), 1);
    }

    #[test]
    fn background_is_black() {
        let app = test_app();
        assert_eq!(app.world().resource::<ClearColor>().0, Color::BLACK);
    }
}
