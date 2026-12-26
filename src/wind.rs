//! The wind on Arde. The weather is very regular: the mornings are calm, in the afternoon a wind
//! blows from the west, the evenings are calm again, and before dawn a wind blows from the east.
//! The journey takes one day, so only level 4, reached in the afternoon, has wind:
//! it pushes the player and the enemies eastwards

use bevy::prelude::*;

/// The level that is reached in the afternoon, in which a wind blows from the west
pub const WIND_LEVEL: usize = 4;

/// How much faster walking eastwards goes in the wind, and how much slower walking westwards,
/// in pixels per second
pub const WIND_SPEED: f32 = 0.3 * crate::physics::WALK_SPEED;

/// The number of wind streaks on the screen, in a level with wind
pub const WIND_STREAK_COUNT: usize = 12;

/// How fast a wind streak flies over the screen, in percent of its width per second
pub const WIND_STREAK_SPEED: f32 = 45.0;

/// A wind streak: a short line, slanting as the raindrops do, that flies over the screen toward
/// the east,
/// at a place on the screen, in percent of its width and height
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct WindStreak {
    pub x: f32,
    pub y: f32,
}

/// Shows the wind: wind streaks that fly over the screen toward the east.
/// The raindrops slant in the wind too, see `crate::rain`
pub struct WindPlugin;

impl Plugin for WindPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(crate::app_state::AppState::Playing),
            start_wind_streaks,
        )
        .add_systems(
            OnEnter(crate::app_state::AppState::Opening),
            start_opening_wind_streaks,
        )
        .add_systems(Update, fly_wind_streaks.run_if(shows_wind));
    }
}

/// Is a screen shown in which the wind can blow: the game, or the opening sequence?
fn shows_wind(state: Option<Res<State<crate::app_state::AppState>>>) -> bool {
    state.is_some_and(|state| {
        matches!(
            state.get(),
            crate::app_state::AppState::Playing | crate::app_state::AppState::Opening
        )
    })
}

/// The node of a wind streak: a short, thin, faint white standing line,
/// which leans as the raindrops do, see `wind_streak_rotation`
fn wind_streak_node(streak: WindStreak) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(streak.x),
        top: percent(streak.y),
        width: px(1),
        height: px(28),
        ..default()
    }
}

/// A wind streak leans as the raindrops do in the wind, so that it is never horizontal
#[must_use]
pub fn wind_streak_rotation() -> UiTransform {
    UiTransform::from_rotation(Rot2::radians(-rain_slant(WIND_SPEED).atan()))
}

/// In a level with wind, spread the wind streaks over the screen
fn start_wind_streaks(
    mut commands: Commands,
    level: Res<crate::game::LevelNumber>,
    tutorial: Option<Res<crate::level_start::TutorialPlaying>>,
) {
    if wind_of(level.0, tutorial.is_some()) <= 0.0 {
        return;
    }
    spawn_wind_streaks(&mut commands, crate::app_state::AppState::Playing);
}

/// Spread the wind streaks over the screen of a state
fn spawn_wind_streaks(commands: &mut Commands, state: crate::app_state::AppState) {
    for index in 0..WIND_STREAK_COUNT {
        // Spread evenly, yet not in a grid nor in lines: the R2 sequence
        let streak = WindStreak {
            x: (index as f32 * 0.754_877_7).fract() * 100.0,
            y: (index as f32 * 0.569_840_3).fract() * 100.0,
        };
        commands.spawn((
            DespawnOnExit(state),
            streak,
            wind_streak_node(streak),
            wind_streak_rotation(),
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.35)),
        ));
    }
}

/// The opening sequence takes place in the afternoon, when a wind blows from the west
fn start_opening_wind_streaks(mut commands: Commands) {
    spawn_wind_streaks(&mut commands, crate::app_state::AppState::Opening);
}

/// Wind streaks fly toward the east, and start again at the west
fn fly_wind_streaks(time: Res<Time>, mut streaks: Query<(&mut WindStreak, &mut Node)>) {
    for (mut streak, mut node) in &mut streaks {
        streak.x = (streak.x + WIND_STREAK_SPEED * time.delta_secs()) % 100.0;
        *node = wind_streak_node(*streak);
    }
}

/// How far a raindrop moves to the east as it falls a distance down, in a wind.
/// Rain always falls down: in the strongest wind, it slants at most
/// `crate::rain::MAXIMUM_RAIN_ANGLE` degrees, so it never goes horizontally
#[must_use]
pub fn rain_slant(wind: f32) -> f32 {
    let most = crate::rain::MAXIMUM_RAIN_ANGLE.to_radians().tan();
    (wind / WIND_SPEED * 0.4).clamp(-most, most)
}

/// The wind in a level, in pixels per second: positive when it blows eastwards,
/// that is from the west. The tutorial level has no wind
#[must_use]
pub fn wind_of(level: usize, tutorial: bool) -> f32 {
    if level == WIND_LEVEL && !tutorial {
        WIND_SPEED
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::LevelPath;
    use crate::game::tests_support::{flat_level, player_body, set_player};
    use crate::level::{LEVEL_COUNT, TILE_SIZE};
    use crate::test_utils::*;

    /// Tests R17.7: The journey takes one day: the player starts early in the morning, in level 1,
    /// and reaches the other side of the continent in the evening, in level 9
    /// Tests R17.7.4: As on [the Arde page](arde.md), the weather is very regular: the mornings are
    /// calm, in the afternoon a wind blows from the west, the evenings are calm again, and before
    /// dawn a wind blows from the east
    #[test]
    fn the_journey_takes_one_day_with_wind_in_the_afternoon() {
        let page = std::fs::read_to_string("docs/arde.md").unwrap();
        assert!(page.contains("in the afternoon a wind blows from the west"));
        assert_eq!(LEVEL_COUNT, 9);
        // Only the level in the afternoon has wind: from the west, so blowing eastwards
        for level in 1..=LEVEL_COUNT {
            let wind = wind_of(level, false);
            if level == WIND_LEVEL {
                assert!(wind > 0.0, "level {level}");
            } else {
                assert!(wind.abs() < f32::EPSILON, "level {level}");
            }
        }
        assert!(wind_of(WIND_LEVEL, true).abs() < f32::EPSILON);
    }

    /// How far the player walks in a level, in pixels, from the middle of a flat level
    fn walked(level: usize, key: KeyCode) -> f32 {
        let mut app = test_app();
        let path = temp_level_path(&format!("wind_{level}_{key:?}"));
        flat_level().save(&path).unwrap();
        app.insert_resource(LevelPath(path))
            .insert_resource(crate::game::LevelNumber(level));
        go_to(&mut app, AppState::Playing);
        app.update();
        let y = player_body(&mut app).position.y;
        set_player(&mut app, Vec2::new(20.0 * TILE_SIZE, y), Vec2::ZERO);
        app.update();
        let start = player_body(&mut app).position.x;
        hold(&mut app, key);
        for _ in 0..20 {
            app.update();
        }
        (player_body(&mut app).position.x - start).abs()
    }

    /// Tests R17.7.1: Level 4 is reached in the afternoon: in level 4, a wind blows from the west
    #[test]
    fn in_level_4_a_wind_blows_from_the_west() {
        // The player walks faster eastwards, and slower westwards
        assert!(walked(4, KeyCode::ArrowRight) > walked(3, KeyCode::ArrowRight) + 1.0);
        assert!(walked(4, KeyCode::ArrowLeft) + 1.0 < walked(3, KeyCode::ArrowLeft));
        // So do the walking enemies
        let mut level = crate::level::Level::new(40, 5);
        for column in 0..40 {
            level.set_tile(column, 4, crate::level::Tile::Ground);
        }
        let walk = |direction: f32, wind: f32| {
            let mut body = crate::physics::Body::new(
                Vec2::new(20.0 * TILE_SIZE, TILE_SIZE * 1.5),
                Vec2::splat(TILE_SIZE),
            );
            let mut moving = direction;
            let start = body.position.x;
            for _ in 0..20 {
                crate::physics::walk_step(&mut body, &mut moving, &level, 1.0 / 60.0, wind);
            }
            (body.position.x - start).abs()
        };
        let wind = wind_of(WIND_LEVEL, false);
        assert!(walk(1.0, wind) > walk(1.0, 0.0) + 1.0);
        assert!(walk(-1.0, wind) + 1.0 < walk(-1.0, 0.0));
    }

    /// Tests R17.7.2: Level 8 is reached in the evening, which is calm: in level 8, there is no wind
    #[test]
    fn in_level_8_there_is_no_wind() {
        assert!(wind_of(8, false).abs() < f32::EPSILON);
        assert!((walked(8, KeyCode::ArrowRight) - walked(3, KeyCode::ArrowRight)).abs() < 0.01);
    }

    /// The raindrops and the wind streaks on the screen, a while after starting a level
    fn shown(level: usize) -> (Vec<crate::rain::Raindrop>, Vec<WindStreak>) {
        let mut app = test_app();
        app.insert_resource(crate::game::LevelNumber(level));
        go_to(&mut app, AppState::Playing);
        app.update();
        let mut query = app.world_mut().query::<&crate::rain::Raindrop>();
        let drops = query.iter(app.world()).copied().collect();
        let mut query = app.world_mut().query::<&WindStreak>();
        let streaks = query.iter(app.world()).copied().collect();
        (drops, streaks)
    }

    /// Tests R17.7.3: The wind is shown in two ways: the raindrops fall slanting toward the east,
    /// and wind streaks, short lines that slant as the raindrops do, fly over the screen toward
    /// the east
    #[test]
    fn the_wind_is_shown_by_slanting_rain_and_wind_streaks() {
        // Without wind, raindrops fall straight down, and there are no wind streaks
        let (drops, streaks) = shown(3);
        assert!(drops.iter().all(|drop| drop.slant.abs() < f32::EPSILON));
        assert_eq!(streaks.len(), 0);
        // In the wind, raindrops slant toward the east, and wind streaks fly toward the east
        let mut app = test_app();
        app.insert_resource(crate::game::LevelNumber(WIND_LEVEL));
        go_to(&mut app, AppState::Playing);
        app.update();
        let drops = |app: &mut App| -> Vec<crate::rain::Raindrop> {
            let mut query = app.world_mut().query::<&crate::rain::Raindrop>();
            query.iter(app.world()).copied().collect()
        };
        let streaks = |app: &mut App| -> Vec<WindStreak> {
            let mut query = app.world_mut().query::<&WindStreak>();
            query.iter(app.world()).copied().collect()
        };
        let drops_before = drops(&mut app);
        let streaks_before = streaks(&mut app);
        assert!(drops_before.iter().all(|drop| drop.slant > 0.0));
        assert_eq!(streaks_before.len(), WIND_STREAK_COUNT);
        app.update();
        app.update();
        // Moving east: further to the right, or wrapped around to the left of the screen
        let moved_east = |before: f32, after: f32| after > before || after < before - 50.0;
        for (before, after) in drops_before.iter().zip(drops(&mut app)) {
            assert!(moved_east(before.x, after.x), "{} {}", before.x, after.x);
        }
        for (before, after) in streaks_before.iter().zip(streaks(&mut app)) {
            assert!(moved_east(before.x, after.x), "{} {}", before.x, after.x);
            assert!((0.0..100.0).contains(&after.x));
        }
    }

    /// Tests R17.7.5: Wind streaks are never horizontal, also not in the 'Opening sequence': they
    /// slant as the raindrops do
    #[test]
    fn wind_streaks_slant_as_the_raindrops_do() {
        let mut app = test_app();
        go_to(&mut app, AppState::Opening);
        app.update();
        let rain_rotation = -rain_slant(WIND_SPEED).atan();
        let mut query = app
            .world_mut()
            .query_filtered::<(&Node, &UiTransform), With<WindStreak>>();
        let streaks: Vec<(Node, UiTransform)> = query
            .iter(app.world())
            .map(|(node, transform)| (node.clone(), *transform))
            .collect();
        assert_eq!(streaks.len(), WIND_STREAK_COUNT);
        for (node, transform) in streaks {
            // A standing line, that leans as a raindrop does
            assert!(
                matches!((node.width, node.height), (Val::Px(width), Val::Px(height)) if height > width)
            );
            assert!((transform.rotation.as_radians() - rain_rotation).abs() < 0.001);
        }
    }
}
