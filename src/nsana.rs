//! The nsana: the people of Arde, as neutral mobs.
//!
//! Besides the players, there are other nsana in the game, that have the same outline as the player,
//! as the player is an nsana too, but in blues.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/nsana.svg" alt="nsana" width="24">
//!
//! An nsana walks to the west.
//! When the player meets an nsana, they pass each other following the rules of nsana culture,
//! as in Punizla in the book: the one traveling east walks over the one traveling west, who lies down.

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::game::{CurrentLevel, MAX_DELTA_SECONDS, PLAYER_SIZE, Player};
use crate::level::TILE_SIZE;
use crate::physics::{Body, walk_step_at};
use bevy::prelude::*;

/// The walking speed of an nsana, in pixels per second
pub const NSANA_SPEED: f32 = 20.0;
/// How long an nsana keeps lying down after the player has passed, in seconds
pub const NSANA_STAND_UP_SECONDS: f32 = 0.5;
/// The size of an nsana that lies down: two blocks wide and one block high
pub const LYING_SIZE: Vec2 = Vec2::new(2.0 * TILE_SIZE, TILE_SIZE);

/// The main character ducks, for an nsana to walk over it. It only waits, or uses a flashbang
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Ducking {
    /// How long the nsana has passed it, in seconds
    pub seconds: f32,
}

/// An nsana: a neutral mob, that walks to the west
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Nsana {
    /// Is it lying down, for the player to walk over it?
    pub lying: bool,
    /// Is it walking to the east? At the start, it walks to the west
    pub east: bool,
    /// How long the player has passed it, while it lies down, in seconds
    pub seconds: f32,
    /// Is it walking over the main character, which ducks?
    pub over_player: bool,
}

pub struct NsanaPlugin;

impl Plugin for NsanaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (walk_west, walk_over_walkers, pass_each_other)
                .chain()
                .after(crate::game::move_player)
                // In every screen that shows a level, also the menu screens
                .run_if(resource_exists::<CurrentLevel>)
                .run_if(not(resource_exists::<crate::houses::InHouse>))
                .run_if(not(resource_exists::<crate::game::Death>)),
        );
    }
}

/// An nsana, standing on the ground at a position: the center of the tile where it starts
pub fn spawn_nsana(commands: &mut Commands, assets: &GameAssets, tile_center: Vec2) -> Entity {
    let position = tile_center + Vec2::new(0.0, (PLAYER_SIZE.y - TILE_SIZE) / 2.0);
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Nsana::default(),
            Body::new(position, PLAYER_SIZE),
            Sprite {
                image: assets.nsana.clone(),
                custom_size: Some(PLAYER_SIZE),
                ..default()
            },
            Transform::from_translation(position.extend(1.0)),
        ))
        .id()
}

/// An nsana walks forward, at the start to the west,
/// until it reaches an obstacle or the edge of a pit, after which it turns around
fn walk_west(
    time: Res<Time>,
    level: Res<CurrentLevel>,
    mut nsana: Query<(&mut Body, &mut Nsana), Without<Player>>,
) {
    let seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (mut body, mut nsana) in &mut nsana {
        if nsana.lying {
            continue;
        }
        let before = *body;
        let forward = if nsana.east { 1.0 } else { -1.0 };
        let mut direction = forward;
        walk_step_at(&mut body, &mut direction, NSANA_SPEED, &level.0, seconds);
        // In front of its feet, there must be ground to walk on
        let front = crate::physics::tile_below(
            &level.0,
            body.position.x + forward * body.size.x / 2.0,
            body.position.y - body.size.y / 2.0,
        );
        let left = body.size.x / 2.0;
        // Walking over the main character, or stepping down from it, it does not turn around
        let under = crate::physics::tile_below(
            &level.0,
            body.position.x,
            body.position.y - body.size.y / 2.0,
        );
        if nsana.over_player || !under.is_solid() {
            continue;
        }
        if direction * forward < 0.0 || !front.is_solid() || body.position.x < left {
            body.position.x = before.position.x.max(left);
            body.velocity.x = 0.0;
            nsana.east = !nsana.east;
        }
    }
}

/// As sprites never overlap, an nsana that meets a walker enemy walks over it.
/// Past the walker, it steps down on the other side
fn walk_over_walkers(
    walkers: Query<&Body, (With<crate::game::WalkEnemy>, Without<Nsana>)>,
    mut nsana: Query<&mut Body, (With<Nsana>, Without<Player>)>,
) {
    for mut body in &mut nsana {
        for walker in &walkers {
            if body.overlaps(walker) {
                let top = walker.position.y + walker.size.y / 2.0;
                body.position.y = top + body.size.y / 2.0 + 0.01;
                body.velocity.y = body.velocity.y.max(0.0);
            }
        }
    }
}

/// The player and an nsana pass each other, following the rules of nsana culture:
/// the one traveling east walks over the one traveling west, who lies down
fn pass_each_other(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(Entity, &mut Body, &mut Transform, Option<&mut Ducking>), With<Player>>,
    mut nsana: Query<(&mut Body, &mut Nsana, &mut Transform), Without<Player>>,
) {
    let seconds = time.delta_secs().min(MAX_DELTA_SECONDS);
    for (entity, mut player, mut player_transform, ducking) in &mut players {
        for (mut body, mut nsana, mut transform) in &mut nsana {
            if let Some(mut ducking) = ducking {
                walk_over_the_player(
                    &mut commands,
                    entity,
                    &mut player,
                    &mut player_transform,
                    &mut ducking,
                    &mut body,
                    &mut nsana,
                    seconds,
                );
                break;
            }
            let bottom = body.position.y - body.size.y / 2.0;
            if !nsana.lying {
                let mut reach = *player;
                reach.position.x += 1.0;
                let east_into_it = player.velocity.x > 0.0 && player.position.x < body.position.x;
                let mut west_reach = *player;
                west_reach.position.x -= 1.0;
                let west_into_it = player.velocity.x < 0.0 && player.position.x > body.position.x;
                if east_into_it && reach.overlaps(&body) {
                    // It lies down, for the player to walk over it
                    nsana.lying = true;
                    nsana.seconds = 0.0;
                    body.size = LYING_SIZE;
                    body.position.y = bottom + LYING_SIZE.y / 2.0;
                    transform.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
                } else if west_into_it && west_reach.overlaps(&body) {
                    // The main character ducks, for the nsana to walk east over it
                    let player_bottom = player.position.y - player.size.y / 2.0;
                    player.size = LYING_SIZE;
                    player.position.y = player_bottom + LYING_SIZE.y / 2.0;
                    player.position.x = player
                        .position
                        .x
                        .max(body.position.x + f32::midpoint(body.size.x, LYING_SIZE.x) + 0.01);
                    player.velocity = Vec2::ZERO;
                    player_transform.rotation = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2);
                    commands.entity(entity).try_insert(Ducking::default());
                    nsana.east = true;
                    break;
                } else {
                    // Else, the player cannot walk through it
                    crate::physics::bounce_off(&mut player, &body);
                    continue;
                }
            }
            if player.overlaps(&body) {
                // The player walks over it
                player.position.y = body.position.y + f32::midpoint(body.size.y, player.size.y);
                player.velocity.y = player.velocity.y.max(0.0);
                nsana.seconds = 0.0;
            } else if (player.position.x - body.position.x).abs()
                > f32::midpoint(body.size.x, player.size.x)
            {
                // When the player has passed, it stands up again
                nsana.seconds += seconds;
                if nsana.seconds >= NSANA_STAND_UP_SECONDS {
                    nsana.lying = false;
                    body.size = PLAYER_SIZE;
                    body.position.y = bottom + PLAYER_SIZE.y / 2.0;
                    transform.rotation = Quat::IDENTITY;
                }
            }
        }
    }
}

/// An nsana walks east over the main character, which ducks.
/// When the nsana has passed, the main character stands up again
#[allow(clippy::too_many_arguments)]
fn walk_over_the_player(
    commands: &mut Commands,
    entity: Entity,
    player: &mut Body,
    player_transform: &mut Transform,
    ducking: &mut Ducking,
    body: &mut Body,
    nsana: &mut Nsana,
    seconds: f32,
) {
    player.velocity.x = 0.0;
    let reach = f32::midpoint(body.size.x, player.size.x);
    let distance = body.position.x - player.position.x;
    nsana.over_player = distance.abs() < reach;
    if nsana.over_player {
        // On top of the main character
        body.position.y = player.position.y + f32::midpoint(player.size.y, body.size.y);
        body.velocity.y = 0.0;
    }
    if distance >= reach {
        // When the nsana has passed, the main character stands up again
        ducking.seconds += seconds;
        if ducking.seconds >= NSANA_STAND_UP_SECONDS {
            let bottom = player.position.y - player.size.y / 2.0;
            player.size = PLAYER_SIZE;
            player.position.y = bottom + PLAYER_SIZE.y / 2.0;
            player_transform.rotation = Quat::IDENTITY;
            commands.entity(entity).try_remove::<Ducking>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::game::{LevelPath, PLAYER_SIZE, Player, tests_support::*};
    use crate::level::{TILE_SIZE, Tile};
    use crate::physics::Body;
    use crate::test_utils::*;

    /// A flat level, with the player at column 2 and an nsana at column 10
    fn play_with_an_nsana() -> App {
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::Nsana);
        let mut app = test_app();
        let path = temp_level_path("nsana");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app
    }

    fn nsana(app: &mut App) -> (Nsana, Body) {
        let (nsana, body) = app
            .world_mut()
            .query::<(&Nsana, &Body)>()
            .single(app.world())
            .unwrap();
        (*nsana, *body)
    }

    fn player(app: &mut App) -> Body {
        *app.world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    /// The player, on the ground, at a column, walking with a speed
    fn walk(app: &mut App, column: f32, speed: f32) {
        set_player(
            app,
            Vec2::new(column * TILE_SIZE, 2.0 * TILE_SIZE + PLAYER_SIZE.y / 2.0),
            Vec2::new(speed, 0.0),
        );
    }

    /// Tests R12.18.5: As sprites never overlap (R8.5), an nsana that meets a walker enemy walks
    /// over it, and steps down on the other side
    #[test]
    fn an_nsana_walks_over_a_walker() {
        // A flat level, with an nsana walking west to a harmless walker walking east
        let mut level = flat_level();
        level.set_tile(14, 12, Tile::Nsana);
        level.set_tile(8, 12, Tile::WalkEnemy);
        let mut app = test_app();
        let path = temp_level_path("nsana_walker");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let walker = |app: &mut App| {
            *app.world_mut()
                .query_filtered::<&Body, With<crate::game::WalkEnemy>>()
                .single(app.world())
                .unwrap()
        };
        let (_, start) = nsana(&mut app);
        let mut was_on_top = false;
        for _ in 0..300 {
            // The player far to the east, so that it does not meet the nsana
            walk(&mut app, 40.0, 0.0);
            app.update();
            let (_, body) = nsana(&mut app);
            let other = walker(&mut app);
            // Their sprites never overlap
            assert!(!body.overlaps(&other), "{body:?} {other:?}");
            let on_top = body.position.y > start.position.y + 1.0;
            was_on_top |= on_top;
            // Once passed, the nsana is back on the ground, at the other side of the walker
            if was_on_top && !on_top && (body.position.x - other.position.x).abs() > TILE_SIZE {
                return;
            }
        }
        panic!("The nsana did not walk over the walker");
    }

    /// Tests R12.18.2: nsana walk forward until they reach an obstacle or the edge of a pit,
    /// after which they turn around
    #[test]
    fn an_nsana_turns_around_at_an_obstacle_or_the_edge_of_a_pit() {
        let mut app = play_with_an_nsana();
        let (_, start) = nsana(&mut app);
        assert_eq!(start.size, PLAYER_SIZE);
        // The player far to the east, so that they do not meet
        walk(&mut app, 30.0, 0.0);
        for _ in 0..10 {
            app.update();
        }
        assert!(nsana(&mut app).1.position.x < start.position.x);
        // At the invisible wall at the left of the level, it turns around, and walks east
        let mut leftmost = f32::INFINITY;
        for _ in 0..1000 {
            walk(&mut app, 30.0, 0.0);
            app.update();
            leftmost = leftmost.min(nsana(&mut app).1.position.x);
        }
        let (_, end) = nsana(&mut app);
        assert!((leftmost - end.size.x / 2.0).abs() < 2.0, "{leftmost}");
        assert!(end.position.x > leftmost + TILE_SIZE);
        assert!(!died(&app));
        // At the edge of a pit, it turns around too
        let mut level = flat_level();
        level.set_tile(10, 12, Tile::Nsana);
        for row in 13..level.height() {
            level.set_tile(6, row, Tile::Empty);
        }
        let mut app = test_app();
        let path = temp_level_path("nsana_and_pit");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        let mut leftmost = f32::INFINITY;
        for _ in 0..1000 {
            walk(&mut app, 30.0, 0.0);
            app.update();
            leftmost = leftmost.min(nsana(&mut app).1.position.x);
        }
        assert!(leftmost > 7.0 * TILE_SIZE - 1.0, "{leftmost}");
        assert!(nsana(&mut app).1.position.x > leftmost + TILE_SIZE);
    }

    /// Tests R12.18.1: When the player meets an nsana, they pass each other following the rules of
    /// nsana culture, as in Punizla in the book: the one traveling east walks over the one
    /// traveling west, who lies down
    /// Tests R12.18.1.1: When the player walks east into an nsana, the nsana lies down, two blocks
    /// wide and one block high, and the player walks over it
    /// Tests R12.18.1.2: When the player has passed, the nsana that lay down stands up again
    /// Tests R12.18.1.3: When the player walks west into an nsana, the player ducks, see R9.13
    #[test]
    fn the_player_traveling_east_walks_over_an_nsana_that_lies_down() {
        let mut app = play_with_an_nsana();
        let (_, start) = nsana(&mut app);
        // The player walks east into it
        walk(&mut app, start.position.x / TILE_SIZE - 1.5, 0.0);
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..10 {
            app.update();
        }
        let (lying, body) = nsana(&mut app);
        assert!(lying.lying);
        assert_eq!(body.size, Vec2::new(2.0 * TILE_SIZE, TILE_SIZE));
        // The player walks over it, never overlapping it
        for _ in 0..60 {
            app.update();
            assert!(!player(&mut app).overlaps(&nsana(&mut app).1));
        }
        assert!(player(&mut app).position.x > nsana(&mut app).1.position.x + TILE_SIZE);
        release(&mut app, KeyCode::ArrowRight);
        // When the player has passed, it stands up again
        for _ in 0..60 {
            app.update();
        }
        let (standing, body) = nsana(&mut app);
        assert!(!standing.lying);
        assert_eq!(body.size, PLAYER_SIZE);
        assert!(!died(&app));
        // The player walking west into it: the nsana does not lie down
        let mut app = play_with_an_nsana();
        let (_, start) = nsana(&mut app);
        walk(&mut app, start.position.x / TILE_SIZE + 1.5, 0.0);
        hold(&mut app, KeyCode::ArrowLeft);
        for _ in 0..20 {
            app.update();
            assert!(!nsana(&mut app).0.lying);
            assert!(!player(&mut app).overlaps(&nsana(&mut app).1));
        }
        release(&mut app, KeyCode::ArrowLeft);
        assert!(!died(&app));
    }

    /// Tests R9.13: Like all nsana, the main character too ducks for other characters to pass: when
    /// the player walks west into an nsana, the player lies down, two blocks wide and one block
    /// high, and the nsana walks east over it
    /// Tests R9.13.1: When the main character ducks, all it can do is wait or use a flashbang
    /// Tests R9.13.2: When the nsana has passed, the main character stands up again
    #[test]
    fn the_player_traveling_west_ducks_for_an_nsana_to_pass() {
        let mut app = play_with_an_nsana();
        let (_, start) = nsana(&mut app);
        walk(&mut app, start.position.x / TILE_SIZE + 1.5, 0.0);
        hold(&mut app, KeyCode::ArrowLeft);
        for _ in 0..10 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowLeft);
        let ducking = |app: &mut App| {
            app.world_mut()
                .query_filtered::<(), (With<Player>, With<Ducking>)>()
                .iter(app.world())
                .count()
                == 1
        };
        assert!(ducking(&mut app));
        assert_eq!(player(&mut app).size, LYING_SIZE);
        let ducked_at = player(&mut app).position;
        // While ducking, the player cannot walk nor jump
        hold(&mut app, KeyCode::ArrowLeft);
        hold(&mut app, KeyCode::ArrowUp);
        for _ in 0..10 {
            app.update();
            assert!((player(&mut app).position.x - ducked_at.x).abs() < 0.5);
            assert!(player(&mut app).position.y <= ducked_at.y + 0.5);
        }
        release(&mut app, KeyCode::ArrowLeft);
        release(&mut app, KeyCode::ArrowUp);
        // The nsana walks east over the player, never overlapping it
        let mut over = false;
        let mut passed = false;
        for _ in 0..400 {
            app.update();
            let (_, body) = nsana(&mut app);
            assert!(!player(&mut app).overlaps(&body));
            over |= (body.position.x - player(&mut app).position.x).abs() < TILE_SIZE
                && body.position.y > player(&mut app).position.y;
            passed |= over && body.position.x > ducked_at.x + 2.0 * TILE_SIZE;
        }
        assert!(over);
        assert!(passed);
        // After it has passed, the player stands up again
        assert!(!ducking(&mut app));
        assert_eq!(player(&mut app).size, PLAYER_SIZE);
        assert!(!died(&app));
    }
}
