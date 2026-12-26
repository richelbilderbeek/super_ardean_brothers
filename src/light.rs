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

/// The size of a square of the light and the shadows in the 2D view: half a block
pub const SHADOW_CELL: f32 = TILE_SIZE / 2.0;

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

/// Is a point in a caster, on its side away from the sun?
#[must_use]
pub fn is_on_the_side_away_from_the_sun(
    point: Vec2,
    center: Vec2,
    half_size: Vec2,
    sun: Vec2,
) -> bool {
    // A sprite stands upright: its side away from the sun is the side away from where the sun
    // shines from, the east or the west
    let offset = point - center;
    offset.abs().cmplt(half_size).all() && offset.x * sun.x < 0.0
}

/// Is a point in a tile in shadow? The surface of a tile is lit as a whole:
/// a point in a tile is in the light or in shadow as the point just above the tile.
/// A tile below another tile is in shadow, and so is a tile below something standing on it
#[must_use]
pub fn is_tile_in_shadow(level: &Level, casters: &[Caster], point: Vec2, sun_angle: f32) -> bool {
    let column = (point.x / TILE_SIZE).floor() as i32;
    let world_row = (point.y / TILE_SIZE).floor() as i32;
    let above = level.tile(column, level.height() as i32 - 2 - world_row);
    if above != Tile::Empty {
        return true;
    }
    let on_top = Vec2::new(point.x, (world_row + 1) as f32 * TILE_SIZE + 0.25);
    // Something standing on the tile covers it
    let covered = casters
        .iter()
        .any(|&(center, half_size)| (on_top - center).abs().cmplt(half_size).all());
    covered || is_in_shadow(level, casters, on_top, sun_angle)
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

/// The squares of the 2D view around a center:
/// the ones in the sky in the light of the sun, and the ones in shadow
#[must_use]
pub fn light_and_shadow_cells(
    level: &Level,
    casters: &[Caster],
    center: Vec2,
    sun_angle: f32,
) -> (Vec<Vec2>, Vec<Vec2>) {
    let reach = SHADOW_REACH * TILE_SIZE;
    let first = ((center - reach) / SHADOW_CELL).floor();
    let last = ((center + reach) / SHADOW_CELL).ceil();
    let mut light = Vec::new();
    let mut shadow = Vec::new();
    for row in first.y as i32..last.y as i32 {
        for column in first.x as i32..last.x as i32 {
            let cell = Vec2::new(column as f32 + 0.5, row as f32 + 0.5) * SHADOW_CELL;
            let tile_column = (cell.x / TILE_SIZE).floor() as i32;
            let world_row = (cell.y / TILE_SIZE).floor() as i32;
            let row = level.height() as i32 - 1 - world_row;
            let tile = level.tile(tile_column, row);
            // Below the level is ground
            if row >= level.height() as i32 {
                continue;
            }
            // Sprites can be in a tile, such as a plant enemy in its hole, so shadows are
            // also in tiles. The sunlight is only in the sky
            if tile == Tile::Empty {
                if is_in_shadow(level, casters, cell, sun_angle) {
                    shadow.push(cell);
                } else {
                    light.push(cell);
                }
            } else if is_tile_in_shadow(level, casters, cell, sun_angle) {
                shadow.push(cell);
            }
        }
    }
    (light, shadow)
}

/// The squares of the 2D view, around a center, that are in shadow
#[must_use]
pub fn shadow_cells(level: &Level, casters: &[Caster], center: Vec2, sun_angle: f32) -> Vec<Vec2> {
    light_and_shadow_cells(level, casters, center, sun_angle).1
}

/// A mesh of squares, one at each center
#[must_use]
pub fn squares_mesh(centers: &[Vec2], size: f32) -> Mesh {
    let half = size / 2.0;
    let mut positions = Vec::with_capacity(centers.len() * 4);
    let mut indices = Vec::with_capacity(centers.len() * 6);
    for (index, center) in centers.iter().enumerate() {
        let first = (index * 4) as u32;
        for (x, y) in [(-half, -half), (half, -half), (half, half), (-half, half)] {
            positions.push([center.x + x, center.y + y, 0.0]);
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

/// The sunlight in the 2D view: the squares in the light of the sun.
/// Where there is no sunlight, there is a shadow
#[derive(Component)]
pub struct Sunlight;

/// The shadow in the 2D view: the squares in shadow, drawn over the sprites,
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

/// The sunlight in the 2D view, which is only shown with the 2D view
fn spawn_sunlight(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Sunlight,
        Visibility::Hidden,
        Mesh2d(meshes.add(squares_mesh(&[], SHADOW_CELL))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(sunlight_color()))),
        Transform::from_xyz(0.0, 0.0, SUNLIGHT_Z),
    ));
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        ShadowOverlay,
        Visibility::Hidden,
        Mesh2d(meshes.add(squares_mesh(&[], SHADOW_CELL))),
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
    mut sunlights: Query<(&Mesh2d, &mut Visibility), With<Sunlight>>,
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
    for (_, mut visibility) in sunlights.iter_mut().chain(overlays.iter_mut()) {
        *visibility = visible;
    }
    if !shown {
        return;
    }
    let (light, shadow) = light_and_shadow_cells(&level.0, &casters, main.position, sun);
    for (mesh, _) in &sunlights {
        meshes
            .insert(&mesh.0, squares_mesh(&light, SHADOW_CELL))
            .unwrap();
    }
    for (mesh, _) in &overlays {
        meshes
            .insert(&mesh.0, squares_mesh(&shadow, SHADOW_CELL))
            .unwrap();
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
        let cells = shadow_cells(
            &level,
            &[],
            Vec2::new(20.5, 5.0) * TILE_SIZE,
            sun_angle(5, false),
        );
        let unique: std::collections::HashSet<_> = cells
            .iter()
            .map(|cell| (cell.x as i32, cell.y as i32))
            .collect();
        assert_eq!(unique.len(), cells.len());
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
        // The sunlight is where there is no shadow: the shadows are seen where it is missing
        let mut level = Level::new(40, 40);
        for column in 0..40 {
            level.set_tile(column, 39, Tile::Ground);
        }
        level.set_tile(20, 30, Tile::Ground);
        let center = Vec2::new(20.5, 5.0) * TILE_SIZE;
        let (light, shadow) = light_and_shadow_cells(&level, &[], center, sun_angle(5, false));
        assert_ne!(shadow.len(), 0);
        assert!(light.len() > shadow.len());
        assert!(shadow.iter().all(|cell| !light.contains(cell)));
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
            .query_filtered::<(&Mesh2d, &Visibility), With<Sunlight>>();
        let (mesh, visibility) = sunlights.single(app.world()).unwrap();
        assert_ne!(*visibility, Visibility::Hidden);
        let mesh = mesh.0.clone();
        let vertices = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&mesh)
            .unwrap()
            .count_vertices();
        assert!(vertices > 0);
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
        let without = shadow_cells(&level, &[], center, noon);
        let with = shadow_cells(&level, &[creature], center, noon);
        assert!(with.len() > without.len());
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
        let shadow = shadow_cells(&level, &[], center, crate::ardean_view::sun_angle(5, false));
        assert!(
            shadow.iter().any(|cell| cell.distance(in_the_floor) < 1.0),
            "{shadow:?}"
        );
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

    /// The squares in the top half block of a floor at the bottom of a level, that are in shadow,
    /// as the numbers of their columns of squares
    fn shaded_floor(casters: &[Caster], sun: f32) -> Vec<i32> {
        let level = level_with_a_floor();
        let center = Vec2::new(20.0, 3.0) * TILE_SIZE;
        let shadow = shadow_cells(&level, casters, center, sun);
        let mut columns: Vec<i32> = shadow
            .iter()
            .filter(|cell| (cell.y - (TILE_SIZE - SHADOW_CELL / 2.0)).abs() < 0.01)
            .map(|cell| (cell.x / SHADOW_CELL).floor() as i32)
            .collect();
        columns.sort_unstable();
        columns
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

    /// Tests R27.12: A sprite is lit on its side toward the sun, and is in its own shadow on its
    /// side away from the sun, in the Ardean View and in the 2D view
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
        let shadow = shadow_cells(&level, &[plant], plant.0, morning);
        assert!(shadow.iter().any(|cell| cell.distance(left) < SHADOW_CELL));
        assert!(
            !shadow
                .iter()
                .any(|cell| cell.distance(right) < SHADOW_CELL / 2.0)
        );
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
        let start = std::time::Instant::now();
        let runs = 5;
        for _ in 0..runs {
            let _ = view_colors_in_light(&level, &[], &casters, center, SIGHT_DISTANCE, sun);
            let _ = shadow_cells(&level, &casters, center, sun);
        }
        let milliseconds = start.elapsed().as_secs_f32() * 1000.0 / runs as f32;
        // Measured without optimizations, the game itself is faster
        assert!(milliseconds < 16.7, "{milliseconds} ms");
    }

    /// Tests R10.22: In the 2D view, the sun does not shine below the level, where a deep
    /// house can be
    #[test]
    fn the_sun_does_not_shine_below_the_level() {
        let level = Level::new(10, 15);
        let (light, shadow) =
            light_and_shadow_cells(&level, &[], Vec2::new(5.0 * TILE_SIZE, 0.0), 1.0);
        assert!(light.iter().any(|cell| cell.y > 0.0));
        assert!(light.iter().chain(&shadow).all(|cell| cell.y > 0.0));
    }
}
