//! The spikes of enemies: whenever a compartment with a spike is touched by the player,
//! for 200 ms, a spike is drawn that extrudes from that compartment.
//! It unfolds as in issue #1: the red shell of the compartment opens,
//! purple muscles push out the folded, zigzag spike until it is straight, then it folds back.
//! This is one of the few exceptions where sprites may overlap:
//! when the player and a spike overlap, it is clear that the player is hurt.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/spike_up.svg" alt="spike_up" width="48">

use crate::app_state::AppState;
use crate::physics::Body;
use bevy::prelude::*;

/// How long a spike is drawn, in seconds
pub const SPIKE_SECONDS: f32 = 0.2;

/// Where a spike points to
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpikeDirection {
    Up,
    Down,
    Left,
    Right,
}

impl SpikeDirection {
    /// The direction from an enemy to the player that touches it: the side of the enemy
    /// that the player touches
    #[must_use]
    pub fn towards(enemy: &Body, player: &Body) -> SpikeDirection {
        let offset = (player.position - enemy.position) / (enemy.size + player.size);
        if offset.x.abs() > offset.y.abs() {
            if offset.x > 0.0 {
                SpikeDirection::Right
            } else {
                SpikeDirection::Left
            }
        } else if offset.y > 0.0 {
            SpikeDirection::Up
        } else {
            SpikeDirection::Down
        }
    }

    /// The name of the image of a spike that points this way
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            SpikeDirection::Up => "spike_up",
            SpikeDirection::Down => "spike_down",
            SpikeDirection::Left => "spike_left",
            SpikeDirection::Right => "spike_right",
        }
    }

    /// One block in this direction
    #[must_use]
    pub fn unit(self) -> Vec2 {
        match self {
            SpikeDirection::Up => Vec2::Y,
            SpikeDirection::Down => -Vec2::Y,
            SpikeDirection::Left => -Vec2::X,
            SpikeDirection::Right => Vec2::X,
        }
    }
}

/// The color of the muscles that push out a spike
pub const PURPLE: &str = "#d020e0";

/// The color of the shell and the spike
const RED: &str = "#f14242";

/// The number of frames in which the shell opens, before the spike is pushed out
pub const SPIKE_SHELL_FRAMES: usize = 3;

/// The number of frames in which the spike is pushed out, until it is straight
const SPIKE_PUSH_FRAMES: usize = 4;

/// The number of frames of the animation of a spike
pub const SPIKE_FRAMES: usize = SPIKE_SHELL_FRAMES + SPIKE_PUSH_FRAMES;

/// The part of the animation in which the shell opens
const SHELL_OPENS: f32 = 0.25;

/// The part of the animation after which the spike is straight
const SPIKE_STRAIGHT: f32 = 0.6;

/// The part of the animation after which the spike folds back
const SPIKE_FOLDS_BACK: f32 = 0.85;

/// The frame of the animation of a spike, from 0.0 (just touched) to 1.0 (gone):
/// the shell opens, the spike is pushed out until it is straight, then folds back
#[must_use]
pub fn spike_frame(progress: f32) -> usize {
    let part = |from: f32, to: f32, frames: usize| -> usize {
        let fraction = ((progress - from) / (to - from)).clamp(0.0, 1.0);
        ((fraction * frames as f32) as usize).min(frames - 1)
    };
    if progress < SHELL_OPENS {
        part(0.0, SHELL_OPENS, SPIKE_SHELL_FRAMES)
    } else if progress < SPIKE_STRAIGHT {
        SPIKE_SHELL_FRAMES + part(SHELL_OPENS, SPIKE_STRAIGHT, SPIKE_PUSH_FRAMES - 1)
    } else if progress < SPIKE_FOLDS_BACK {
        SPIKE_FRAMES - 1
    } else {
        SPIKE_FRAMES - 2 - part(SPIKE_FOLDS_BACK, 1.0, SPIKE_PUSH_FRAMES - 1)
    }
}

/// The SVG document of a frame of the animation of a spike that points to the right,
/// in a block of 16 by 16 pixels, of which the left side touches the compartment.
/// The two halves of the red shell swing open, then the purple muscles push out
/// the folded, zigzag red spike, until it is straight
#[must_use]
pub fn spike_frame_svg(frame: usize) -> String {
    use std::fmt::Write;
    let open = (frame as f32 / (SPIKE_SHELL_FRAMES - 1) as f32).min(1.0);
    let pushed = frame.saturating_sub(SPIKE_SHELL_FRAMES) as f32 / (SPIKE_PUSH_FRAMES - 1) as f32;
    let angle = open * std::f32::consts::FRAC_PI_2;
    let (sin, cos) = angle.sin_cos();
    let mut paths = format!(
        r#"<path stroke="{RED}" d="M1 3 L{x:.2} {top:.2} M1 13 L{x:.2} {bottom:.2}"/>"#,
        x = 1.0 + 5.0 * sin,
        top = 3.0 + 5.0 * cos,
        bottom = 13.0 - 5.0 * cos,
    );
    if frame >= SPIKE_SHELL_FRAMES {
        // The purple muscles: a zigzag that pushes the spike out
        let base = 1.0 + 3.0 * pushed;
        let _ = write!(
            paths,
            r#"<path stroke="{PURPLE}" d="M1 6 L{a:.2} 10 L{b:.2} 6 L{base:.2} 10"/>"#,
            a = 1.0 + (base - 1.0) / 3.0,
            b = 1.0 + 2.0 * (base - 1.0) / 3.0,
        );
        // The red spike: folded as a zigzag, that becomes straight
        let tip = base + 4.0 + (14.0 - base - 4.0) * pushed;
        let fold = 3.0 * (1.0 - pushed);
        let points: Vec<String> = (0..=4)
            .map(|index| {
                let x = base + (tip - base) * index as f32 / 4.0;
                let y = if index == 0 || index == 4 {
                    8.0
                } else if index % 2 == 1 {
                    8.0 - fold
                } else {
                    8.0 + fold
                };
                format!("{x:.2} {y:.2}")
            })
            .collect();
        let width = 5.0 * pushed;
        let _ = write!(
            paths,
            r#"<path stroke="{RED}" d="M{points}"/><path stroke="{RED}" d="M{base:.2} {top:.2} L{tip:.2} 8 L{base:.2} {bottom:.2}"/>"#,
            points = points.join(" L"),
            top = 8.0 - width,
            bottom = 8.0 + width,
        );
    }
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><g fill="none" stroke-width="0.75" stroke-linejoin="round" stroke-linecap="round">{paths}</g></svg>"#
    )
}

/// The angle of a spike, as the frames of its animation point to the right
fn angle(direction: SpikeDirection) -> f32 {
    match direction {
        SpikeDirection::Right => 0.0,
        SpikeDirection::Up => std::f32::consts::FRAC_PI_2,
        SpikeDirection::Left => std::f32::consts::PI,
        SpikeDirection::Down => -std::f32::consts::FRAC_PI_2,
    }
}

/// The images of the frames of the animation of a spike, made when first needed
#[derive(Resource, Default)]
struct SpikeFrameImages(Vec<Handle<Image>>);

/// Show the frame of the animation of each spike, pointing in its direction
fn animate_spikes(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut frames: Local<SpikeFrameImages>,
    mut spikes: Query<(Entity, &Spike, &mut Transform, Option<&mut Sprite>)>,
) {
    if frames.0.is_empty() {
        frames.0 = (0..SPIKE_FRAMES)
            .map(|frame| {
                images.add(
                    crate::svg::svg_to_image(
                        spike_frame_svg(frame).as_bytes(),
                        crate::svg::SVG_SCALE,
                    )
                    .expect("A frame of a spike is a valid SVG document"),
                )
            })
            .collect();
    }
    for (entity, spike, mut transform, sprite) in &mut spikes {
        transform.rotation = Quat::from_rotation_z(angle(spike.direction));
        let image = frames.0[spike_frame(1.0 - spike.seconds / SPIKE_SECONDS)].clone();
        if let Some(mut sprite) = sprite {
            sprite.image = image;
        } else {
            let size = Vec2::splat(crate::level::TILE_SIZE / 2.0);
            commands.entity(entity).insert(Sprite {
                image,
                custom_size: Some(size),
                ..default()
            });
        }
    }
}

/// A spike that extrudes from an enemy, and how long it is still drawn, in seconds
#[derive(Component, Debug)]
pub struct Spike {
    pub enemy: Entity,
    pub direction: SpikeDirection,
    pub seconds: f32,
}

pub struct SpikesPlugin;

impl Plugin for SpikesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (retract_spikes, animate_spikes).chain());
    }
}

/// Draw a spike that extrudes from an enemy, at the side that the player touches.
/// A spike that is already drawn there is drawn for another 200 ms
pub fn spawn_spike(
    commands: &mut Commands,
    spikes: &mut Query<&mut Spike>,
    enemy_entity: Entity,
    enemy: &Body,
    player: &Body,
) {
    let direction = SpikeDirection::towards(enemy, player);
    if let Some(mut spike) = spikes
        .iter_mut()
        .find(|spike| spike.enemy == enemy_entity && spike.direction == direction)
    {
        spike.seconds = SPIKE_SECONDS;
        return;
    }
    let size = Vec2::splat(crate::level::TILE_SIZE / 2.0);
    let position =
        enemy.position + direction.unit() * (enemy.size.dot(direction.unit().abs()) + size.x) / 2.0;
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Spike {
            enemy: enemy_entity,
            direction,
            seconds: SPIKE_SECONDS,
        },
        Body::new(position, size),
        Transform::from_translation(position.extend(2.5)),
    ));
}

/// After 200 ms, a spike is gone
fn retract_spikes(
    mut commands: Commands,
    time: Res<Time>,
    mut spikes: Query<(Entity, &mut Spike)>,
) {
    for (entity, mut spike) in &mut spikes {
        spike.seconds -= time.delta_secs();
        if spike.seconds <= 0.0 {
            commands.entity(entity).try_despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LevelPath;
    use crate::game::tests_support::{flat_level, set_player};
    use crate::level::{TILE_SIZE, Tile};
    use crate::svg::svg_to_image;
    use crate::test_utils::*;

    fn spikes(app: &mut App) -> Vec<(SpikeDirection, Body)> {
        app.world_mut()
            .query::<(&Spike, &Body)>()
            .iter(app.world())
            .map(|(spike, body)| (spike.direction, *body))
            .collect()
    }

    /// Tests R12.5.4: whenever a compartment with a spike is touched by the player, for 200 ms, a
    /// spike is drawn that extrudes from that compartment
    /// Tests R12.5.4.1: This is one of the few exceptions where sprites may overlap: when the
    /// player and a spike overlap, it is clear that the player is hurt
    #[test]
    fn touching_a_spike_draws_it_for_200_ms() {
        // A forward walker, walking to the left, at the left of which is the player
        let mut level = flat_level();
        level.set_tile(6, 12, Tile::ForwardWalker);
        let mut app = test_app();
        let path = temp_level_path("spike");
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        assert_eq!(spikes(&mut app).len(), 0);
        let walker = *app
            .world_mut()
            .query_filtered::<&Body, With<crate::game::WalkEnemy>>()
            .single(app.world())
            .unwrap();
        set_player(
            &mut app,
            walker.position
                + Vec2::new(
                    -(TILE_SIZE - 2.0),
                    (crate::game::PLAYER_SIZE.y - walker.size.y) / 2.0,
                ),
            Vec2::ZERO,
        );
        app.update();
        app.update();
        let shown = spikes(&mut app);
        assert_eq!(shown.len(), 1);
        // It extrudes from the front of the walker, towards the player
        assert_eq!(shown[0].0, SpikeDirection::Left);
        assert!(shown[0].1.position.x < walker.position.x - walker.size.x / 2.0);
        // After 200 ms, it is gone
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(spikes(&mut app).len(), 0);
        // A spike of a floating enemy too, and in every direction
        let enemy = Body::new(Vec2::ZERO, Vec2::splat(TILE_SIZE));
        let at = |x: f32, y: f32| Body::new(Vec2::new(x, y), Vec2::splat(TILE_SIZE));
        assert_eq!(
            SpikeDirection::towards(&enemy, &at(0.0, 14.0)),
            SpikeDirection::Up
        );
        assert_eq!(
            SpikeDirection::towards(&enemy, &at(0.0, -14.0)),
            SpikeDirection::Down
        );
        assert_eq!(
            SpikeDirection::towards(&enemy, &at(14.0, 0.0)),
            SpikeDirection::Right
        );
        for direction in [
            SpikeDirection::Up,
            SpikeDirection::Down,
            SpikeDirection::Left,
            SpikeDirection::Right,
        ] {
            assert!(
                std::path::Path::new(&format!("assets/sprites/{}.svg", direction.name())).exists()
            );
            assert!((direction.unit().length() - 1.0).abs() < f32::EPSILON);
        }
    }

    /// Tests R12.5.5: a spike unfolds as in the physiology of issue #1:
    /// first muscles pull the red shell of the compartment open,
    /// then purple muscles push out the folded, zigzag spike until it is straight,
    /// after which the spike folds back again
    #[test]
    fn a_spike_unfolds_and_folds_back() {
        // First the shell opens, without a spike
        assert_eq!(spike_frame(0.0), 0);
        assert!(!spike_frame_svg(0).contains(PURPLE));
        assert!(spike_frame(0.2) < SPIKE_SHELL_FRAMES);
        // Then the spike unfolds, pushed out by the purple muscles, until it is straight
        assert!(spike_frame_svg(SPIKE_SHELL_FRAMES).contains(PURPLE));
        assert_eq!(spike_frame(0.7), SPIKE_FRAMES - 1);
        let frames: Vec<String> = (0..SPIKE_FRAMES).map(spike_frame_svg).collect();
        for (index, frame) in frames.iter().enumerate() {
            assert!(svg_to_image(frame.as_bytes(), 1.0).is_ok());
            assert!(!frames[..index].contains(frame), "frame {index}");
        }
        // Then it folds back
        assert!(spike_frame(0.95) < spike_frame(0.7));
        assert!(spike_frame(0.95) >= SPIKE_SHELL_FRAMES);
        // The frames are shown in the game, pointing in the direction of the spike
        let mut app = test_app();
        let enemy = app.world_mut().spawn_empty().id();
        app.world_mut().spawn((
            Spike {
                enemy,
                direction: SpikeDirection::Up,
                seconds: SPIKE_SECONDS,
            },
            Transform::default(),
        ));
        app.update();
        let (sprite, transform) = app
            .world_mut()
            .query_filtered::<(&Sprite, &Transform), With<Spike>>()
            .single(app.world())
            .unwrap();
        assert!(sprite.custom_size.is_some());
        assert!(transform.rotation.to_euler(EulerRot::XYZ).2 > 1.0);
        // Each direction has its own angle
        let angles = [
            SpikeDirection::Up,
            SpikeDirection::Down,
            SpikeDirection::Left,
            SpikeDirection::Right,
        ]
        .map(angle);
        for (index, a) in angles.iter().enumerate() {
            assert!(angles[..index].iter().all(|b| (a - b).abs() > 1.0));
        }
    }
}
