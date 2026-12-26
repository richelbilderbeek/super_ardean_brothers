//! The light of the sun, that shines on the 2D world of the game: things cast shadows.
//!
//! A point is in shadow when the line from it towards the sun hits a block,
//! or something with a body: a player, an enemy, a mob or an item.
//! What is in shadow is less bright, but never darker than a minimum brightness,
//! as if light is scattered by the sky.
//! The Ardean View shows what is in shadow less bright.
//! The 2D view shows the sunlight as a faint light in the sky, so that the shadows,
//! where there is no sunlight, are seen.
//!
//! A player casts a shadow on the ground, away from the sun:
//!
//! ![A player casts a shadow on the ground](https://richelbilderbeek.github.io/punl/images/lighting/shadow_on_the_ground.svg)
//!
//! A block casts a shadow on part of a sprite, and a sprite is in its own shadow
//! on its side away from the sun:
//!
//! ![A block casts a shadow on part of a sprite](https://richelbilderbeek.github.io/punl/images/lighting/sprite_in_shadow.svg)

use crate::app_state::AppState;
use crate::ardean_view::{SIGHT_DISTANCE, SUN_COLOR, box_hit, tile_hit};
use crate::game::{CurrentLevel, LevelNumber, Player, ShowsInsides};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::Body;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// The brightness of what is in shadow, compared to what is in the light of the sun.
/// This is the minimum brightness: light scattered by the sky keeps what is in shadow visible
pub const SHADOW_BRIGHTNESS: f32 = 0.45;

/// How far a shadow can reach: the line towards the sun is followed this far
pub const SHADOW_DISTANCE: f32 = SIGHT_DISTANCE;

/// The sunlight in the 2D view is drawn behind everything
pub const SUNLIGHT_Z: f32 = -1.0;

/// The shadow in the 2D view is drawn in front of the sprites, behind the Ardean View,
/// so that the sprites in shadow are less bright too
pub const SHADOW_Z: f32 = 5.0;

/// How strong the sunlight in the 2D view is, mixed in linear light: a faint light,
/// as the sky of the 2D view is black
pub const SUNLIGHT_ALPHA: f32 = 0.03;

/// How far the light and shadows in the 2D view are drawn around the player, in blocks:
/// a bit more than half the width and half the height of what is shown
pub const SHADOW_REACH: Vec2 = Vec2::new(11.0, 10.0);

/// Something that casts a shadow: the center and half the size of its box
pub type Caster = (Vec2, Vec2);

/// The direction of the sun, from an angle counter-clockwise from the east
#[must_use]
pub fn sun_direction(sun_angle: f32) -> Vec2 {
    Vec2::from_angle(sun_angle)
}

/// Is a point in the shadow of a block or of a caster?
/// A caster is in its own shadow on its side away from the sun
#[must_use]
pub fn is_in_shadow(level: &Level, casters: &[Caster], point: Vec2, sun_angle: f32) -> bool {
    let direction = sun_direction(sun_angle);
    tile_hit(level, point, direction, SHADOW_DISTANCE).is_some()
        || casters.iter().any(|&(center, half_size)| {
            is_on_the_side_away_from_the_sun(point, center, half_size, direction)
                || box_hit(point, direction, center, half_size)
                    .is_some_and(|(distance, _)| distance <= SHADOW_DISTANCE)
        })
}

/// Is a point in a caster, on its side away from the sun? The sides of a sprite toward the sun
/// are lit, such as its roof when the sun is high. Deeper inside, away from the sun,
/// the sprite is in its own shadow: where the sunlight would have to go through more of the
/// sprite than half its smallest size
#[must_use]
pub fn is_on_the_side_away_from_the_sun(
    point: Vec2,
    center: Vec2,
    half_size: Vec2,
    sun: Vec2,
) -> bool {
    let offset = point - center;
    offset.abs().cmplt(half_size).all()
        && through_sprite(offset, half_size, sun) > half_size.min_element()
}

/// How far the sunlight goes through a sprite to reach a point in it,
/// given as where it is from the center of the sprite
fn through_sprite(offset: Vec2, half_size: Vec2, sun: Vec2) -> f32 {
    let through = |position: f32, half: f32, speed: f32| {
        // Without speed, the sunlight never leaves through that side: infinitely far
        if speed >= 0.0 {
            (half - position) / speed
        } else {
            (-half - position) / speed
        }
    };
    through(offset.x, half_size.x, sun.x).min(through(offset.y, half_size.y, sun.y))
}

/// A color, as it is in shadow: less bright, at the minimum brightness
#[must_use]
pub fn in_shadow(color: Color) -> Color {
    let color = color.to_srgba();
    Color::srgba(
        color.red * SHADOW_BRIGHTNESS,
        color.green * SHADOW_BRIGHTNESS,
        color.blue * SHADOW_BRIGHTNESS,
        color.alpha,
    )
}

/// The color of the shadow in the 2D view, drawn over the sprites: black, as opaque as
/// needed to leave what is in shadow at the minimum brightness, as seen on the screen.
/// The colors are mixed in linear light, so the brightness on the screen is converted to that
#[must_use]
pub fn shadow_color() -> Color {
    let linear_brightness = Color::srgb(SHADOW_BRIGHTNESS, 0.0, 0.0).to_linear().red;
    Color::srgba(0.0, 0.0, 0.0, 1.0 - linear_brightness)
}

/// The color of the sunlight in the 2D view: a faint light, of the color of the sun
#[must_use]
pub fn sunlight_color() -> Color {
    SUN_COLOR.with_alpha(SUNLIGHT_ALPHA)
}

/// The height of a row of the shadows in the 2D view: so thin that the edges of the shadows
/// look like straight lines
pub const SHADOW_ROW: f32 = 0.5;

/// A part of a row of the 2D view that is in shadow: the height of the middle of the row,
/// and where the shadow starts and ends
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowRow {
    pub y: f32,
    pub from: f32,
    pub to: f32,
}

/// Something that casts a shadow in the 2D view: a block or a sprite
#[derive(Debug, Clone, PartialEq)]
struct ShadowCaster {
    center: Vec2,
    half_size: Vec2,
    /// A sprite is in its own shadow on its side away from the sun, a block is not
    is_sprite: bool,
    /// What the shadow does not fall on, as the lowest and highest corners of boxes:
    /// for a sprite, itself and the sprites it overlaps, such as an item it holds;
    /// for a block, its top, so that the surface of the ground is lit as a whole
    not_on: Vec<(Vec2, Vec2)>,
}

/// The height of the top of a block that its own shadow does not fall on:
/// enough for the line on top of it
const BLOCK_TOP: f32 = 2.0;

/// Parts of a row, with a part cut out of them
fn cut(parts: Vec<(f32, f32)>, from: f32, to: f32) -> Vec<(f32, f32)> {
    parts
        .into_iter()
        .flat_map(|(start, end)| [(start, end.min(from)), (start.max(to), end)])
        .filter(|(start, end)| end > start)
        .collect()
}

/// Where, at a height, the shadow that a box casts away from the sun is:
/// the box moved away from the sun, at most `SHADOW_DISTANCE` far.
/// Only for a caster above the row, and not too far above it
fn swept_shadow(caster: &ShadowCaster, direction: Vec2, y: f32) -> Vec<(f32, f32)> {
    let low = caster.center - caster.half_size;
    let high = caster.center + caster.half_size;
    // A point of the box moved a distance away from the sun is at this height,
    // so the distance is between these
    // The caster is above the row, and not too far above it, see `shadow_rows`
    let nearest = ((low.y - y) / direction.y).max(0.0);
    let furthest = ((high.y - y) / direction.y).min(SHADOW_DISTANCE);
    let shifts = [direction.x * nearest, direction.x * furthest];
    let mut parts = vec![(
        low.x - shifts[0].max(shifts[1]),
        high.x - shifts[0].min(shifts[1]),
    )];
    for &(not_low, not_high) in &caster.not_on {
        if y > not_low.y && y < not_high.y {
            parts = cut(parts, not_low.x, not_high.x);
        }
    }
    // A sprite is in its own shadow, deeper inside, away from the sun
    if caster.is_sprite && y > low.y && y < high.y {
        parts.extend(own_shadow(caster, direction, y));
    }
    parts
}

/// Where, at a height, a sprite is in its own shadow: where the sunlight would have to go
/// through more of the sprite than half its smallest size, see `is_on_the_side_away_from_the_sun`
fn own_shadow(caster: &ShadowCaster, direction: Vec2, y: f32) -> Option<(f32, f32)> {
    let depth = caster.half_size.min_element();
    let low = caster.center - caster.half_size;
    let high = caster.center + caster.half_size;
    // Through the top: the sunlight comes from above
    if (high.y - y) / direction.y <= depth {
        return None;
    }
    let (from, to) = if direction.x >= 0.0 {
        (low.x, high.x - depth * direction.x)
    } else {
        (low.x - depth * direction.x, high.x)
    };
    (to > from).then_some((from, to))
}

/// Parts of a row, joined where they overlap, so that nothing is in shadow twice
fn joined(mut parts: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    parts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut result: Vec<(f32, f32)> = Vec::new();
    for (from, to) in parts {
        match result.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => result.push((from, to)),
        }
    }
    result
}

/// The blocks around a center that cast a shadow: the blocks at the surface,
/// which have an empty tile above or next to them. The blocks below these are in their shadow.
/// Blocks further away, toward the sun, can cast a shadow into what is shown too
fn surface_blocks(
    level: &Level,
    center: Vec2,
    reach: Vec2,
    toward_the_sun: Vec2,
) -> Vec<ShadowCaster> {
    let first = ((center - reach + toward_the_sun.min(Vec2::ZERO)) / TILE_SIZE).floor();
    let last = ((center + reach + toward_the_sun.max(Vec2::ZERO)) / TILE_SIZE).ceil();
    let mut blocks = Vec::new();
    for world_row in first.y as i32..last.y as i32 {
        for column in first.x as i32..last.x as i32 {
            let tile_at = |column: i32, world_row: i32| {
                level.tile(column, level.height() as i32 - 1 - world_row)
            };
            if tile_at(column, world_row) == Tile::Empty {
                continue;
            }
            let at_the_surface = [(0, 1), (-1, 0), (1, 0)]
                .iter()
                .any(|&(dx, dy)| tile_at(column + dx, world_row + dy) == Tile::Empty);
            if at_the_surface {
                let low = Vec2::new(column as f32, world_row as f32) * TILE_SIZE;
                let high = low + TILE_SIZE;
                blocks.push(ShadowCaster {
                    center: (low + high) / 2.0,
                    half_size: Vec2::splat(TILE_SIZE / 2.0),
                    is_sprite: false,
                    not_on: vec![(Vec2::new(low.x, high.y - BLOCK_TOP), high)],
                });
            }
        }
    }
    blocks
}

/// The shadows of the 2D view around a center, as parts of thin rows, so that the edges of
/// the shadows are straight lines. The blocks at the surface and the casters cast shadows
/// away from the sun, and a caster is in its own shadow on its side away from the sun
#[must_use]
pub fn shadow_rows(
    level: &Level,
    casters: &[Caster],
    center: Vec2,
    sun_angle: f32,
) -> Vec<ShadowRow> {
    let direction = sun_direction(sun_angle);
    let reach = SHADOW_REACH * TILE_SIZE;
    // Blocks further away, toward the sun, can cast a shadow into what is shown too
    let toward_the_sun = direction * SHADOW_DISTANCE;
    let boxes: Vec<(Vec2, Vec2)> = casters
        .iter()
        .map(|&(center, half_size)| (center - half_size, center + half_size))
        .collect();
    let overlaps = |a: (Vec2, Vec2), b: (Vec2, Vec2)| a.0.cmplt(b.1).all() && b.0.cmplt(a.1).all();
    let shadow_casters: Vec<ShadowCaster> = surface_blocks(level, center, reach, toward_the_sun)
        .into_iter()
        .chain(
            casters
                .iter()
                .zip(&boxes)
                .map(|(&(center, half_size), &own)| ShadowCaster {
                    center,
                    half_size,
                    is_sprite: true,
                    not_on: boxes
                        .iter()
                        .copied()
                        .filter(|&other| overlaps(own, other))
                        .collect(),
                }),
        )
        .collect();
    let bottom = ((center.y - reach.y) / SHADOW_ROW).floor() as i32;
    let top = ((center.y + reach.y) / SHADOW_ROW).ceil() as i32;
    let mut rows = Vec::new();
    for row in bottom..top {
        let y = (row as f32 + 0.5) * SHADOW_ROW;
        let parts = shadow_casters
            .iter()
            .filter(|caster| {
                y < caster.center.y + caster.half_size.y
                    && y > caster.center.y - caster.half_size.y - SHADOW_DISTANCE * direction.y
            })
            .flat_map(|caster| swept_shadow(caster, direction, y))
            .map(|(from, to)| (from.max(center.x - reach.x), to.min(center.x + reach.x)))
            .filter(|(from, to)| to > from)
            .collect();
        rows.extend(
            joined(parts)
                .into_iter()
                .map(|(from, to)| ShadowRow { y, from, to }),
        );
    }
    rows
}

/// Is a point in one of the shadows of the 2D view?
#[must_use]
pub fn is_in_2d_shadow(rows: &[ShadowRow], point: Vec2) -> bool {
    rows.iter().any(|row| {
        (point.y - row.y).abs() <= SHADOW_ROW / 2.0 && point.x >= row.from && point.x <= row.to
    })
}

/// A mesh of the parts of rows that are in shadow
#[must_use]
pub fn rows_mesh(rows: &[ShadowRow]) -> Mesh {
    let half = SHADOW_ROW / 2.0;
    let mut positions = Vec::with_capacity(rows.len() * 4);
    let mut indices = Vec::with_capacity(rows.len() * 6);
    for (index, row) in rows.iter().enumerate() {
        let first = (index * 4) as u32;
        for (x, y) in [
            (row.from, row.y - half),
            (row.to, row.y - half),
            (row.to, row.y + half),
            (row.from, row.y + half),
        ] {
            positions.push([x, y, 0.0]);
        }
        indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}

/// The sunlight in the 2D view: a faint light behind everything, of the color of the sun.
/// Where there is a shadow, it is darker
#[derive(Component)]
pub struct Sunlight;

/// The shadows in the 2D view, drawn over the sprites,
/// so that all sprites are less bright where they are in shadow
#[derive(Component)]
pub struct ShadowOverlay;

/// Shows the light and the shadows in the 2D view
pub struct LightPlugin;

impl Plugin for LightPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_sunlight)
            .add_systems(Update, update_sunlight.run_if(in_state(AppState::Playing)));
    }
}

/// The sunlight and the shadows in the 2D view, which are only shown with the 2D view
fn spawn_sunlight(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let size = 2.0 * SHADOW_REACH * TILE_SIZE;
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Sunlight,
        Visibility::Hidden,
        Mesh2d(meshes.add(Rectangle::new(size.x, size.y))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(sunlight_color()))),
        Transform::from_xyz(0.0, 0.0, SUNLIGHT_Z),
    ));
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        ShadowOverlay,
        Visibility::Hidden,
        Mesh2d(meshes.add(rows_mesh(&[]))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(shadow_color()))),
        Transform::from_xyz(0.0, 0.0, SHADOW_Z),
    ));
}

/// The sunlight around the main character, with the shadows cast by the blocks and by all
/// that has a body: the moving creatures, and the items
fn update_sunlight(
    level: Option<Res<CurrentLevel>>,
    level_number: Option<Res<LevelNumber>>,
    players: Query<&Body, With<Player>>,
    creatures: Query<&Body, Without<Player>>,
    shows_insides: Option<Res<ShowsInsides>>,
    mut sunlights: Query<(&mut Transform, &mut Visibility), With<Sunlight>>,
    mut overlays: Query<(&Mesh2d, &mut Visibility), (With<ShadowOverlay>, Without<Sunlight>)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (Some(level), Some(main)) = (level, players.iter().next()) else {
        return;
    };
    // Only drawn when the 2D view is shown
    let shown = shows_insides.is_some_and(|shows| shows.0);
    let sun = crate::ardean_view::sun_angle(level_number.map_or(1, |number| number.0), false);
    let casters: Vec<Caster> = players
        .iter()
        .chain(creatures.iter())
        .map(|body| (body.position, body.size / 2.0))
        .collect();
    let visible = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for (mut transform, mut visibility) in &mut sunlights {
        *visibility = visible;
        transform.translation.x = main.position.x;
        // Below the level is ground, where the sun does not shine
        transform.translation.y = main.position.y.max(SHADOW_REACH.y * TILE_SIZE);
    }
    for (_, mut visibility) in &mut overlays {
        *visibility = visible;
    }
    if !shown {
        return;
    }
    let rows = shadow_rows(&level.0, &casters, main.position, sun);
    for (mesh, _) in &overlays {
        meshes.insert(&mesh.0, rows_mesh(&rows)).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ardean_view::{NOTHING_COLOR, sun_angle, view_colors, view_colors_in_light};

    /// A level of 40x40 empty tiles, with a floor at its bottom row
    fn level_with_a_floor() -> Level {
        let mut level = Level::new(40, 40);
        for column in 0..40 {
            level.set_tile(column, 39, Tile::Ground);
        }
        level
    }

    /// The top of the floor, at a column
    fn on_the_floor(column: f32) -> Vec2 {
        Vec2::new(column * TILE_SIZE, TILE_SIZE + 0.25)
    }

    /// Tests R27.1: The sun shines on the 2D world of the game, and things cast shadows
    #[test]
    fn the_sun_shines_and_things_cast_shadows() {
        let mut level = level_with_a_floor();
        // With the sun high above, the floor is in the light
        let noon = sun_angle(5, false);
        assert!(!is_in_shadow(&level, &[], on_the_floor(20.5), noon));
        // A block above the floor casts a shadow on it
        level.set_tile(20, 30, Tile::Ground);
        assert!(is_in_shadow(&level, &[], on_the_floor(20.5), noon));
        assert!(!is_in_shadow(&level, &[], on_the_floor(25.5), noon));
        // In the morning, the sun is in the east: the shadow is at the west of the block
        let morning = sun_angle(1, false);
        let shadow: Vec<usize> = (0..40)
            .filter(|&column| is_in_shadow(&level, &[], on_the_floor(column as f32 + 0.5), morning))
            .collect();
        assert_ne!(shadow.len(), 0);
        assert!(shadow.iter().all(|&column| column < 20), "{shadow:?}");
    }

    /// Tests R27.4: There is a minimum brightness, as if light is scattered by the sky, so that
    /// what is in shadow stays visible
    #[test]
    fn what_is_in_shadow_stays_visible() {
        let white = in_shadow(Color::WHITE).to_srgba();
        assert!((white.red - SHADOW_BRIGHTNESS).abs() < 0.001);
        assert!(white.red >= 0.4);
        assert!(sunlight_color().alpha() > 0.0);
        // Being in shadow twice does not make it darker: a point is in shadow or not
        let mut level = level_with_a_floor();
        level.set_tile(20, 30, Tile::Ground);
        level.set_tile(20, 25, Tile::Ground);
        let rows = shadow_rows(
            &level,
            &[],
            Vec2::new(20.5, 5.0) * TILE_SIZE,
            sun_angle(5, false),
        );
        assert_ne!(rows.len(), 0);
        for (a, b) in rows.iter().zip(rows.iter().skip(1)) {
            if (a.y - b.y).abs() < 0.001 {
                assert!(a.to < b.from, "{a:?} {b:?}");
            }
        }
    }

    /// Tests R27.5: In the Ardean View, what is in shadow is shown less bright
    #[test]
    fn the_ardean_view_shows_what_is_in_shadow_less_bright() {
        let mut level = level_with_a_floor();
        let origin = Vec2::new(20.5 * TILE_SIZE, 3.5 * TILE_SIZE);
        let noon = sun_angle(5, false);
        let lit = view_colors_in_light(&level, &[], &[], origin, SIGHT_DISTANCE, noon);
        // The floor, right below, is in the light
        let below = 270;
        assert_eq!(
            lit[below],
            view_colors(&level, &[], origin, SIGHT_DISTANCE)[below]
        );
        // A block above casts a shadow on the floor below
        level.set_tile(20, 30, Tile::Ground);
        let shaded = view_colors_in_light(&level, &[], &[], origin, SIGHT_DISTANCE, noon);
        assert_eq!(shaded[below], in_shadow(lit[below]));
        assert_ne!(shaded[below], NOTHING_COLOR);
    }

    /// Tests R27.6: In the 2D view, the shadows are shown
    #[test]
    fn the_2d_view_shows_the_shadows() {
        use crate::test_utils::*;
        // The shadows are seen in the faint sunlight of the sky: the shadow of a block, and
        // the sky next to it
        let mut level = level_with_a_floor();
        level.set_tile(20, 30, Tile::Ground);
        let center = Vec2::new(20.5, 5.0) * TILE_SIZE;
        let rows = shadow_rows(&level, &[], center, sun_angle(5, false));
        assert!(is_in_2d_shadow(&rows, Vec2::new(20.5, 5.0) * TILE_SIZE));
        assert!(!is_in_2d_shadow(&rows, Vec2::new(25.5, 5.0) * TILE_SIZE));
        assert!(sunlight_color().alpha() > 0.0);
        // In the game, the sunlight is only shown with the 2D view
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        app.insert_resource(crate::developer::TwoDView(false));
        app.update();
        app.update();
        let mut shown = app
            .world_mut()
            .query_filtered::<&Visibility, With<Sunlight>>();
        assert_eq!(*shown.single(app.world()).unwrap(), Visibility::Hidden);
        app.insert_resource(crate::developer::TwoDView(true));
        app.update();
        app.update();
        let mut sunlights = app
            .world_mut()
            .query_filtered::<&Visibility, With<Sunlight>>();
        assert_ne!(*sunlights.single(app.world()).unwrap(), Visibility::Hidden);
    }

    /// Tests R27.7: Both the blocks and the moving creatures (the players, the enemies and the
    /// mobs) cast shadows, in the Ardean View and in the 2D view
    #[test]
    fn blocks_and_creatures_cast_shadows() {
        let level = level_with_a_floor();
        let noon = sun_angle(5, false);
        let creature: Caster = (
            Vec2::new(20.5, 5.0) * TILE_SIZE,
            Vec2::splat(TILE_SIZE / 2.0),
        );
        // In the 2D view
        assert!(is_in_shadow(&level, &[creature], on_the_floor(20.5), noon));
        let center = Vec2::new(20.5, 5.0) * TILE_SIZE;
        let below = Vec2::new(20.5, 3.0) * TILE_SIZE;
        assert!(!is_in_2d_shadow(
            &shadow_rows(&level, &[], center, noon),
            below
        ));
        assert!(is_in_2d_shadow(
            &shadow_rows(&level, &[creature], center, noon),
            below
        ));
        // In the Ardean View
        let origin = Vec2::new(20.5 * TILE_SIZE, 2.5 * TILE_SIZE);
        let lit = view_colors_in_light(&level, &[], &[], origin, SIGHT_DISTANCE, noon);
        let shaded = view_colors_in_light(&level, &[], &[creature], origin, SIGHT_DISTANCE, noon);
        assert_eq!(shaded[270], in_shadow(lit[270]));
    }

    /// Tests R27.9: In the 2D view, what is in shadow darkens all sprites, as the shadow is
    /// drawn over them
    #[test]
    fn the_2d_view_shows_sprites_in_shadow_less_bright() {
        use crate::test_utils::*;
        // The shadow is in front of the sprites, and leaves the minimum brightness
        // The players are drawn at a depth of 2
        let player_depth = 2.0;
        assert!(SHADOW_Z.total_cmp(&player_depth).is_gt());
        assert!(
            SHADOW_Z
                .total_cmp(&crate::ardean_view::ARDEAN_VIEW_Z)
                .is_lt()
        );
        // What is left of white, shown on the screen, is the minimum brightness
        let left = Color::linear_rgb(1.0 - shadow_color().alpha(), 0.0, 0.0);
        assert!((left.to_srgba().red - SHADOW_BRIGHTNESS).abs() < 0.001);
        // A sprite in a tile, such as a plant enemy in its hole, can be in shadow too
        let mut level = Level::new(40, 40);
        for column in 0..40 {
            level.set_tile(column, 39, Tile::Ground);
        }
        level.set_tile(20, 30, Tile::Ground);
        let in_the_floor = Vec2::new(20.25, 0.75) * TILE_SIZE;
        let center = Vec2::new(20.5, 5.0) * TILE_SIZE;
        let rows = shadow_rows(&level, &[], center, crate::ardean_view::sun_angle(5, false));
        assert!(is_in_2d_shadow(&rows, in_the_floor));
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        app.insert_resource(crate::developer::TwoDView(true));
        app.update();
        app.update();
        let mut overlays = app
            .world_mut()
            .query_filtered::<(&Mesh2d, &Visibility), With<ShadowOverlay>>();
        let (mesh, visibility) = overlays.single(app.world()).unwrap();
        assert_ne!(*visibility, Visibility::Hidden);
        let vertices = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&mesh.0)
            .unwrap()
            .count_vertices();
        assert!(vertices > 0);
    }

    /// Which of the points on top of a floor at the bottom of a level, one per pixel, are in
    /// shadow in the 2D view, as their numbers
    fn shaded_floor(casters: &[Caster], sun: f32) -> Vec<i32> {
        let level = level_with_a_floor();
        let center = Vec2::new(20.0, 3.0) * TILE_SIZE;
        let rows = shadow_rows(&level, casters, center, sun);
        (0..40 * TILE_SIZE as i32)
            .filter(|&x| is_in_2d_shadow(&rows, Vec2::new(x as f32 + 0.5, TILE_SIZE - 0.1)))
            .collect()
    }

    /// Tests R27.10: Something is in the light of the sun when nothing is between it and the sun,
    /// else it is in shadow. The surface of the ground is lit as a whole: what is on top of a
    /// block is in the light or in shadow as the point just above it
    /// Tests R27.11: The ground is bright in the light and dark in the shadow, never dashed: on
    /// flat ground, a shadow is one dark part, and the ground at both sides of it is bright
    #[test]
    fn the_ground_is_lit_as_a_whole() {
        for sun in [
            sun_angle(1, false),
            sun_angle(5, false),
            sun_angle(9, false),
        ] {
            // Nothing casts a shadow: the whole surface of the ground is in the light
            assert_eq!(shaded_floor(&[], sun), Vec::<i32>::new(), "{sun}");
            // A player casts one shadow, with bright ground at both sides
            let player: Caster = (Vec2::new(20.5, 2.0) * TILE_SIZE, Vec2::new(8.0, 16.0));
            let shadow = shaded_floor(&[player], sun);
            assert_ne!(shadow.len(), 0);
            let first = shadow[0];
            let expected: Vec<i32> = (first..first + shadow.len() as i32).collect();
            assert_eq!(shadow, expected, "{sun}");
        }
    }

    /// Tests R27.12: A sprite is lit on its sides toward the sun, such as its roof when the sun is
    /// high, and is in its own shadow deeper inside, away from the sun, in the Ardean View and in
    /// the 2D view
    #[test]
    fn a_sprite_is_in_its_own_shadow_away_from_the_sun() {
        let level = Level::new(40, 40);
        let plant: Caster = (Vec2::new(20.5, 20.0) * TILE_SIZE, Vec2::new(8.0, 16.0));
        let left = plant.0 + Vec2::new(-4.0, 0.0);
        let right = plant.0 + Vec2::new(4.0, 0.0);
        // In the morning, the sun is in the east: the left side is in shadow
        let morning = sun_angle(1, false);
        assert!(is_in_shadow(&level, &[plant], left, morning));
        assert!(!is_in_shadow(&level, &[plant], right, morning));
        // In the evening, the sun is in the west: the right side is in shadow
        let evening = sun_angle(9, false);
        assert!(!is_in_shadow(&level, &[plant], left, evening));
        assert!(is_in_shadow(&level, &[plant], right, evening));
        // In the 2D view
        let rows = shadow_rows(&level, &[plant], plant.0, morning);
        assert!(is_in_2d_shadow(&rows, left));
        assert!(!is_in_2d_shadow(&rows, right));
        // With the sun high above, the roof of a temple is lit as a whole,
        // and deeper inside, it is in its own shadow
        let temple: Caster = (Vec2::new(20.5, 20.0) * TILE_SIZE, Vec2::splat(24.0));
        let noon = sun_angle(5, false);
        let rows = shadow_rows(&level, &[temple], temple.0, noon);
        for x in [-20.0, -10.0, 0.0, 10.0, 20.0] {
            let roof = temple.0 + Vec2::new(x, 20.0);
            assert!(!is_in_shadow(&level, &[temple], roof, noon));
            assert!(!is_in_2d_shadow(&rows, roof));
            let bottom = temple.0 + Vec2::new(x, -20.0);
            assert!(is_in_shadow(&level, &[temple], bottom, noon));
            assert!(is_in_2d_shadow(&rows, bottom));
        }
    }

    /// Tests R27.13: In the 2D view, the edges of the shadows are straight lines, not blocky
    #[test]
    fn the_edges_of_the_shadows_are_straight_lines() {
        // One block high in the sky, in the morning: its shadow goes down to the west
        let mut level = Level::new(40, 40);
        level.set_tile(20, 10, Tile::Ground);
        let block = Vec2::new(20.5, 29.5) * TILE_SIZE;
        let center = block - Vec2::new(4.0, 4.0) * TILE_SIZE;
        let sun = sun_angle(1, false);
        let rows = shadow_rows(&level, &[], center, sun);
        // Below the block, the shadow of each row starts further to the west,
        // along a straight line with the slope of the rays of the sun
        let below: Vec<&ShadowRow> = rows
            .iter()
            .filter(|row| row.y < block.y - TILE_SIZE && row.y > block.y - 4.0 * TILE_SIZE)
            .collect();
        assert!(below.len() > 50);
        let slope = sun_direction(sun).x / sun_direction(sun).y;
        for (a, b) in below.iter().zip(below.iter().skip(1)) {
            let expected = (b.y - a.y) * slope;
            assert!(((b.from - a.from) - expected).abs() < 0.01, "{a:?} {b:?}");
        }
    }

    /// Tests R27.8: With the light effects, a frame still takes less than the maximum time of a
    /// frame, 16.7 milliseconds (see R23.6.4)
    #[test]
    fn the_light_effects_are_fast_enough() {
        let level = crate::level::Level::load(crate::level::level_path(9)).unwrap();
        let center = Vec2::new(100.0, 5.0) * TILE_SIZE;
        let casters: Vec<Caster> = (0..20)
            .map(|index| {
                (
                    Vec2::new(90.0 + index as f32, 5.0) * TILE_SIZE,
                    Vec2::splat(8.0),
                )
            })
            .collect();
        let sun = sun_angle(9, false);
        // The fastest of a few runs, so that other tests that run at the same time,
        // on the same computer, do not make it seem slower
        let milliseconds = (0..10)
            .map(|_| {
                let start = std::time::Instant::now();
                let _ = view_colors_in_light(&level, &[], &casters, center, SIGHT_DISTANCE, sun);
                let _ = shadow_rows(&level, &casters, center, sun);
                start.elapsed().as_secs_f32() * 1000.0
            })
            .fold(f32::INFINITY, f32::min);
        // Measured without optimizations, the game itself is faster
        assert!(milliseconds < 16.7, "{milliseconds} ms");
    }

    /// Tests R10.22: In the 2D view, the sun does not shine below the level, where a deep
    /// house can be
    #[test]
    fn the_sun_does_not_shine_below_the_level() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.insert_resource(CurrentLevel(Level::new(10, 15)));
        world.insert_resource(Assets::<Mesh>::default());
        world.spawn((
            Player { on_ground: true },
            Body::new(Vec2::new(80.0, 16.0), Vec2::new(16.0, 32.0)),
        ));
        let sunlight = world
            .spawn((Sunlight, Transform::default(), Visibility::Hidden))
            .id();
        world.run_system_once(update_sunlight).unwrap();
        let center = world.get::<Transform>(sunlight).unwrap().translation.y;
        assert!(center - SHADOW_REACH.y * TILE_SIZE >= 0.0);
    }
}
