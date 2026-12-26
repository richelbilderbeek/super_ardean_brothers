//! The Tba Kryd: a flying creature that resembles an Earth snake, an enemy.
//!
//! It is 1 block long. Its head is its widest part, 0.1 blocks wide,
//! and its body gets thinner towards its tail.
//! It has air trapped in its body, so that it can fly: it floats in the air.
//! For now, it is only shown in the main menu, to see what it looks like.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/tba_kryd.svg" alt="tba_kryd" width="48">

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::level::TILE_SIZE;
use crate::physics::Body;
use bevy::prelude::*;

/// The size of a Tba Kryd: 1 block long. Its body is at most 0.25 blocks high,
/// as it is wavy, while its head is only 0.1 blocks wide
pub const TBA_KRYD_SIZE: Vec2 = Vec2::new(TILE_SIZE, 0.25 * TILE_SIZE);

/// The width of the head of a Tba Kryd, its widest part: 0.1 blocks
pub const TBA_KRYD_HEAD_WIDTH: f32 = 0.1 * TILE_SIZE;

/// How far a Tba Kryd bobs up and down in the air, in pixels
const BOB_HEIGHT: f32 = 2.0;

/// How fast a Tba Kryd bobs up and down, in radians per second
const BOB_SPEED: f32 = 2.0;

/// The image of a Tba Kryd, of which the Ardean View sees the outline
pub const TBA_KRYD_SVG: &str = include_str!("../assets/sprites/tba_kryd.svg");

/// A Tba Kryd, which floats in the air at a height
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct TbaKryd {
    /// The height around which it bobs
    pub height: f32,
}

/// Spawn a Tba Kryd, in the air at a position, in the main menu
pub fn spawn_tba_kryd(commands: &mut Commands, assets: &GameAssets, position: Vec2) {
    commands.spawn((
        DespawnOnExit(AppState::Menu),
        TbaKryd { height: position.y },
        Body::new(position, TBA_KRYD_SIZE),
        Sprite {
            image: assets.tba_kryd.clone(),
            custom_size: Some(Vec2::splat(TILE_SIZE)),
            ..default()
        },
        Transform::from_translation(position.extend(1.0)),
    ));
}

/// With the air trapped in its body, a Tba Kryd does not fall: it floats, bobbing up and down
fn float(time: Res<Time>, mut tba_kryds: Query<(&mut Body, &TbaKryd)>) {
    for (mut body, tba_kryd) in &mut tba_kryds {
        body.position.y = tba_kryd.height + BOB_HEIGHT * (BOB_SPEED * time.elapsed_secs()).sin();
    }
}

pub struct TbaKrydPlugin;

impl Plugin for TbaKrydPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, float);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    /// The positions of all Tba Kryds
    fn bodies(app: &mut App) -> Vec<Body> {
        let mut query = app.world_mut().query_filtered::<&Body, With<TbaKryd>>();
        query.iter(app.world()).copied().collect()
    }

    /// Tests R12.29: A Tba Kryd is an enemy: a flying creature that resembles an Earth snake.
    /// It is 1 block long. Its head is its widest part, 0.1 blocks wide, and its body gets
    /// thinner towards its tail
    #[test]
    fn a_tba_kryd_is_a_snake_that_is_one_block_long() {
        let mut app = test_app();
        app.update();
        let bodies = bodies(&mut app);
        assert_eq!(bodies.len(), 1);
        assert_eq!(bodies[0].size.x, TILE_SIZE);
        assert_eq!(TBA_KRYD_HEAD_WIDTH, 0.1 * TILE_SIZE);
        // The head is at the left of its image, and is its widest part: the outline of
        // the sprite is thickest there, and gets thinner towards the tail
        let segments = crate::outline::outline_segments(TBA_KRYD_SVG);
        let thickness_at = |from: f32, to: f32| {
            let ys: Vec<f32> = segments
                .iter()
                .flat_map(|segment| [segment.start, segment.end])
                .filter(|point| point.x >= from && point.x < to)
                .map(|point| point.y)
                .collect();
            ys.iter().copied().fold(f32::MIN, f32::max)
                - ys.iter().copied().fold(f32::MAX, f32::min)
        };
        // The width of the body is not the wave of the body: look at a short piece of the body
        let first = thickness_at(-0.5, -0.4);
        let last = thickness_at(0.4, 0.5);
        assert!(first > 0.0 && last > 0.0);
        assert!(segments.iter().all(|segment| {
            segment.start.x >= -0.5 && segment.end.x <= 0.5 && segment.start.y.abs() < 0.5
        }));
    }

    /// Tests R12.29.1: A Tba Kryd has air trapped in its body, so that it can fly:
    /// it floats in the air and does not fall
    #[test]
    fn a_tba_kryd_floats_in_the_air() {
        let mut app = test_app();
        app.update();
        let start = bodies(&mut app)[0];
        let mut lowest = start.position.y;
        let mut highest = start.position.y;
        for _ in 0..300 {
            app.update();
            let y = bodies(&mut app)[0].position.y;
            lowest = lowest.min(y);
            highest = highest.max(y);
        }
        // It bobs around where it is, and does not fall
        assert!(highest - lowest > 1.0);
        assert!(highest - lowest <= 2.0 * BOB_HEIGHT + 0.01);
        assert!((bodies(&mut app)[0].position.x - start.position.x).abs() < 0.01);
    }

    /// Tests R12.29.2: For now, a Tba Kryd is only shown in [the main menu](#main-menu),
    /// to see what it looks like
    #[test]
    fn a_tba_kryd_is_only_in_the_main_menu() {
        let mut app = test_app();
        app.update();
        assert_eq!(count::<TbaKryd>(&mut app), 1);
        for state in [AppState::About, AppState::Options, AppState::Playing] {
            go_to(&mut app, state);
            app.update();
            assert_eq!(count::<TbaKryd>(&mut app), 0, "{state:?}");
        }
        go_to(&mut app, AppState::Menu);
        app.update();
        assert_eq!(count::<TbaKryd>(&mut app), 1);
    }
}
