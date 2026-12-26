//! The Ardean View: how the character perceives the world.
//! It is inspired by the book 'The Planiverse' by A. K. Dewdney,
//! in which two-dimensional beings see their world in one dimension.
//!
//! The Ardean View is a circle around the character, as big as fits on the screen.
//! At each angle, the circle shows the color of the outline of the first block
//! that the character sees in that direction. The character cannot look behind anything.
//!
//! Screenshots:
//!
//! <img src="https://richelbilderbeek.github.io/punl/screenshots/2026-12-21_screens/ardean_view.png" alt="The Ardean View" width="384">

use crate::MainCamera;
use crate::app_state::AppState;
use crate::game::{Cross, CurrentLevel, ExtraLife, Player, VIEW_HEIGHT, WalkEnemy};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::Body;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// The number of segments of the circle: one per degree
pub const SEGMENTS: usize = 360;
/// The thickness of the circle, in pixels on the screen
pub const THICKNESS_PIXELS: f32 = 20.0;
/// The height of the window, in pixels, as set in `main.rs`
pub const WINDOW_HEIGHT_PIXELS: f32 = 720.0;
/// The color of a segment in a direction in which the character sees nothing
pub const NOTHING_COLOR: Color = Color::srgb(0.15, 0.15, 0.15);
/// How far the character can see, in pixels, whatever the zoom: 13 blocks
pub const SIGHT_DISTANCE: f32 = 13.0 * TILE_SIZE;
/// How far the player can see is called 1 Ardean Distance, or 1 AD for short, in pixels
pub const ARDEAN_DISTANCE: f32 = SIGHT_DISTANCE;
/// The Ardean View is drawn over everything else
pub const ARDEAN_VIEW_Z: f32 = 10.0;

/// The tileset, from which the colors of the tiles are read
const TILESET_SVG: &str = include_str!("../assets/levels/tileset.svg");

/// The side of a tile that is seen: its horizontal or its vertical outline
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Horizontal,
    Vertical,
}

/// Something the Ardean View sees, besides tiles
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thing {
    /// A walker enemy, and whether it faces to the right
    Walker(crate::walkers::WalkerKind, bool),
    Cross,
    ExtraLife,
    PlantEnemy,
    Enemy(crate::enemies::EnemyKind),
    /// An nsana: a neutral mob, that looks like the player
    Nsana,
    /// A Tba Kryd: a flying snake
    TbaKryd,
    /// A stationary neutral mob: a Bar Prala or a Jirri Basla
    Mob(crate::mobs::MobKind),
}

/// The longest side of a thing: its outline is that big in the Ardean View,
/// as it is in the 2D view. Most things are one block, a Mil Dwili is three blocks high
#[must_use]
pub fn thing_size(thing: Thing) -> f32 {
    let size = match thing {
        Thing::Enemy(kind) => kind.size(),
        Thing::Mob(kind) => kind.size(),
        Thing::Nsana => crate::game::PLAYER_SIZE,
        _ => Vec2::splat(TILE_SIZE),
    };
    size.max_element()
}

/// The image of an enemy or item, of which the Ardean View sees the outline, if it is one
fn outline_svg(thing: Thing) -> Option<&'static str> {
    match thing {
        Thing::PlantEnemy => None,
        _ => Some(thing_svg(thing)),
    }
}

/// The outlines of the enemies, read from their images only once
static OUTLINES: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<usize, &'static [crate::outline::Segment]>>,
> = std::sync::LazyLock::new(Default::default);

/// The lines of the outline of an enemy, as the Ardean View sees these.
/// Plants are seen as boxes instead
///
/// # Panics
///
/// When another thread panicked while reading the outlines
pub fn thing_outline(thing: Thing) -> Option<&'static [crate::outline::Segment]> {
    let svg = outline_svg(thing)?;
    let mut outlines = OUTLINES.lock().unwrap();
    Some(
        *outlines
            .entry(svg.as_ptr() as usize)
            .or_insert_with(|| Box::leak(crate::outline::outline_segments(svg).into_boxed_slice())),
    )
}

/// The color of the outline of a side of a thing, as in its image.
/// For an enemy, its flattest line is its horizontal side, its steepest line its vertical side
#[must_use]
pub fn thing_color(thing: Thing, side: Side) -> Option<Color> {
    // Plants are seen as boxes, but are drawn as outlines too
    let segments = crate::outline::outline_segments(thing_svg(thing));
    let steepness = |segment: &&crate::outline::Segment| segment.steepness();
    let segment = match side {
        Side::Horizontal => segments
            .iter()
            .min_by(|a, b| steepness(a).total_cmp(&steepness(b))),
        Side::Vertical => segments
            .iter()
            .max_by(|a, b| steepness(a).total_cmp(&steepness(b))),
    };
    segment.map(|segment| segment.color)
}

/// The image of a thing
fn thing_svg(thing: Thing) -> &'static str {
    match thing {
        Thing::Walker(kind, _) | Thing::Enemy(crate::enemies::EnemyKind::Walker(kind)) => {
            walker_svg(kind)
        }
        Thing::Cross => CROSS_SVG,
        Thing::ExtraLife => EXTRA_LIFE_SVG,
        Thing::PlantEnemy => PLANT_ENEMY_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::Floater(kind)) => floater_svg(kind),
        Thing::Enemy(crate::enemies::EnemyKind::Bouncer(kind)) => bouncer_svg(kind),
        Thing::Enemy(crate::enemies::EnemyKind::BalatSrar) => BALAT_SRAR_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::BesSallur) => BES_SALLUR_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::MilDwili) => MIL_DWILI_SVG,
        Thing::Enemy(crate::enemies::EnemyKind::TahtiNeml) => TAHTI_NEML_SVG,
        Thing::Nsana => NSANA_SVG,
        Thing::TbaKryd => crate::tba_kryd::TBA_KRYD_SVG,
        Thing::Mob(kind) => kind.svg(),
    }
}

/// Marks the Ardean View
#[derive(Component)]
pub struct ArdeanView;

pub struct ArdeanViewPlugin;

impl Plugin for ArdeanViewPlugin {
    fn build(&self, app: &mut App) {
        for state in crate::game::SCENES {
            app.add_systems(OnEnter(state), spawn_ardean_view(state));
        }
        app.add_systems(
            PostUpdate,
            update_ardean_view
                .run_if(crate::game::in_a_scene)
                .run_if(resource_exists::<CurrentLevel>),
        );
    }
}

/// The image of a walker enemy, from which its colors are read
fn walker_svg(kind: crate::walkers::WalkerKind) -> &'static str {
    crate::enemies::MovingSprite::walker(kind).svg()
}

/// The cross item, from which the color of Crosses is read
const CROSS_SVG: &str = include_str!("../assets/sprites/cross.svg");

/// The floating enemies, from which their colors are read
fn floater_svg(kind: crate::floating::FloaterKind) -> &'static str {
    match kind {
        crate::floating::FloaterKind::Harmless => {
            include_str!("../assets/sprites/harmless_floater.svg")
        }
        crate::floating::FloaterKind::Forward => {
            include_str!("../assets/sprites/forward_floater.svg")
        }
        crate::floating::FloaterKind::Downward => {
            include_str!("../assets/sprites/downward_floater.svg")
        }
        crate::floating::FloaterKind::Upwards => {
            include_str!("../assets/sprites/upwards_floater.svg")
        }
        crate::floating::FloaterKind::Aggressive => {
            include_str!("../assets/sprites/aggressive_floater.svg")
        }
    }
}

/// The bouncing enemies, from which their colors are read
fn bouncer_svg(kind: crate::bouncing::BouncerKind) -> &'static str {
    match kind {
        crate::bouncing::BouncerKind::Harmless => {
            include_str!("../assets/sprites/harmless_bouncer.svg")
        }
        crate::bouncing::BouncerKind::Forward => {
            include_str!("../assets/sprites/forward_bouncer.svg")
        }
        crate::bouncing::BouncerKind::Downward => {
            include_str!("../assets/sprites/downward_bouncer.svg")
        }
        crate::bouncing::BouncerKind::Upwards => {
            include_str!("../assets/sprites/upwards_bouncer.svg")
        }
        crate::bouncing::BouncerKind::Aggressive => {
            include_str!("../assets/sprites/aggressive_bouncer.svg")
        }
    }
}

/// The `balat_srar`, from which its colors are read
const BALAT_SRAR_SVG: &str = include_str!("../assets/sprites/balat_srar.svg");
/// The Mil Dwili, from which its colors are read
const MIL_DWILI_SVG: &str = include_str!("../assets/sprites/mil_dwili.svg");
/// The Tahti Neml, from which its colors are read
const TAHTI_NEML_SVG: &str = include_str!("../assets/sprites/tahti_neml.svg");
/// The nsana, a neutral mob, from which its colors are read
const NSANA_SVG: &str = include_str!("../assets/sprites/nsana.svg");
/// The `bes_sallur`, from which the colors of bes sallurs are read
const BES_SALLUR_SVG: &str = include_str!("../assets/sprites/bes_sallur.svg");

/// The `plant_enemy`, from which the colors of plants are read
const PLANT_ENEMY_SVG: &str = include_str!("../assets/sprites/plant_enemy.svg");

/// The extra life item, from which the colors of extra lives are read
const EXTRA_LIFE_SVG: &str = include_str!("../assets/sprites/extra_life.svg");

/// The color of a side of an outline, from the SVG group that draws it.
/// The vertical outline has the color of the group, the horizontal outline its own color.
/// A group without a horizontal outline has the same color on all sides
fn outline_color(group: &str, side: Side) -> Option<Color> {
    let horizontal = group.split(r#"class="horizontal" stroke=""#).nth(1);
    let source = if side == Side::Horizontal {
        horizontal.unwrap_or(group)
    } else {
        group
    };
    let hex = source
        .split("stroke=\"")
        .nth(usize::from(source == group))?
        .split('"')
        .next()?;
    Srgba::hex(hex).ok().map(Color::from)
}

/// The color of the outline of a side of a tile, as in the tileset
#[must_use]
pub fn tile_color(tile: Tile, side: Side) -> Option<Color> {
    // A pit_edge block looks the same as a regular ground block
    let tile = if tile == Tile::PitEdge {
        Tile::Ground
    } else {
        tile
    };
    let index = tile.atlas_index()?;
    let group = TILESET_SVG
        .split("<g ")
        .nth(index + 1)?
        .split("</g>")
        .next()?;
    outline_color(group, side)
}

/// The first tile that is not empty, seen from an origin in a direction,
/// within a distance. All positions are in world coordinates.
/// This walks from tile to tile along the line of sight,
/// so nothing behind the first tile can be seen
#[must_use]
pub fn first_tile_seen(
    level: &Level,
    origin: Vec2,
    direction: Vec2,
    max_distance: f32,
) -> Option<(Tile, Side)> {
    tile_hit(level, origin, direction, max_distance).map(|(tile, side, _)| (tile, side))
}

/// The first tile that is not empty, seen from an origin in a direction,
/// with the side seen and the distance to it
#[must_use]
pub fn tile_hit(
    level: &Level,
    origin: Vec2,
    direction: Vec2,
    max_distance: f32,
) -> Option<(Tile, Side, f32)> {
    let direction = direction.normalize();
    let mut column = (origin.x / TILE_SIZE).floor() as i32;
    let mut world_row = (origin.y / TILE_SIZE).floor() as i32;
    let step_column = if direction.x > 0.0 { 1 } else { -1 };
    let step_row = if direction.y > 0.0 { 1 } else { -1 };
    // The distances along the line of sight to the next tile border, and between tile borders
    let next_border = |position: f32, cell: i32, step: i32, speed: f32| {
        let border = (cell + i32::from(step > 0)) as f32 * TILE_SIZE;
        if speed == 0.0 {
            f32::INFINITY
        } else {
            (border - position) / speed
        }
    };
    let mut distance_x = next_border(origin.x, column, step_column, direction.x);
    let mut distance_y = next_border(origin.y, world_row, step_row, direction.y);
    let delta_x = if direction.x == 0.0 {
        f32::INFINITY
    } else {
        TILE_SIZE / direction.x.abs()
    };
    let delta_y = if direction.y == 0.0 {
        f32::INFINITY
    } else {
        TILE_SIZE / direction.y.abs()
    };
    loop {
        let distance = distance_x.min(distance_y);
        if distance > max_distance {
            return None;
        }
        // Crossing a vertical tile border means seeing a vertical outline
        let side = if distance_x < distance_y {
            column += step_column;
            distance_x += delta_x;
            Side::Vertical
        } else {
            world_row += step_row;
            distance_y += delta_y;
            Side::Horizontal
        };
        // Outside of the level there is nothing: looking further away from it sees nothing
        let leaving = (world_row < 0 && step_row < 0)
            || (world_row >= level.height() as i32 && step_row > 0)
            || (column < 0 && step_column < 0)
            || (column >= level.width() as i32 && step_column > 0);
        if leaving {
            return None;
        }
        let tile = level.tile(column, level.height() as i32 - 1 - world_row);
        if tile != Tile::Empty {
            return Some((tile, side, distance));
        }
    }
}

/// Where a line of sight enters a box, and which side of the box it sees.
/// Nothing is seen when looking away from the box, or from inside it
#[must_use]
pub fn box_hit(
    origin: Vec2,
    direction: Vec2,
    center: Vec2,
    half_size: Vec2,
) -> Option<(f32, Side)> {
    let inverse = direction.normalize().recip();
    let first = (center - half_size - origin) * inverse;
    let second = (center + half_size - origin) * inverse;
    let near = first.min(second);
    let far = first.max(second);
    let enter = near.x.max(near.y);
    let exit = far.x.min(far.y);
    if enter > exit || enter < 0.0 {
        return None;
    }
    let side = if near.x > near.y {
        Side::Vertical
    } else {
        Side::Horizontal
    };
    Some((enter, side))
}

/// The color of the first thing seen: a tile, an enemy or an item.
/// The things are given by their centers, and are the size of a tile
#[must_use]
pub fn color_seen(
    level: &Level,
    things: &[(Vec2, Thing)],
    origin: Vec2,
    direction: Vec2,
    max_distance: f32,
) -> Option<Color> {
    first_seen(level, things, origin, direction, max_distance).and_then(|(_, color)| color)
}

/// The distance to the first thing seen, a tile, an enemy or an item, and its color
#[must_use]
pub fn first_seen(
    level: &Level,
    things: &[(Vec2, Thing)],
    origin: Vec2,
    direction: Vec2,
    max_distance: f32,
) -> Option<(f32, Option<Color>)> {
    let tile = tile_hit(level, origin, direction, max_distance)
        .map(|(tile, side, distance)| (distance, tile_color(tile, side)));
    let thing = things
        .iter()
        .filter_map(|&(center, thing)| match thing_outline(thing) {
            Some(segments) => {
                // A walker that faces to the right is its image, mirrored
                let (origin, direction) = if matches!(thing, Thing::Walker(_, true)) {
                    (
                        Vec2::new(2.0 * center.x - origin.x, origin.y),
                        Vec2::new(-direction.x, direction.y),
                    )
                } else {
                    (origin, direction)
                };
                crate::outline::outline_hit(segments, origin, direction, center, thing_size(thing))
                    .map(|(distance, color)| (distance, Some(color)))
            }
            None => box_hit(origin, direction, center, Vec2::splat(TILE_SIZE / 2.0))
                .map(|(distance, side)| (distance, thing_color(thing, side))),
        })
        .filter(|&(distance, _)| distance <= max_distance)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    [tile, thing]
        .into_iter()
        .flatten()
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// The colors of the segments of the Ardean View, counter-clockwise, starting at the right
#[must_use]
pub fn view_colors(
    level: &Level,
    things: &[(Vec2, Thing)],
    origin: Vec2,
    max_distance: f32,
) -> Vec<Color> {
    (0..SEGMENTS)
        .map(|segment| {
            let angle = (segment as f32 + 0.5) / SEGMENTS as f32 * std::f32::consts::TAU;
            let direction = Vec2::from_angle(angle);
            color_seen(level, things, origin, direction, max_distance).unwrap_or(NOTHING_COLOR)
        })
        .collect()
}

/// The colors of the segments of the Ardean View, counter-clockwise, starting at the right,
/// in the light of the sun: what is in shadow is less bright.
/// The casters are what casts a shadow, apart from the blocks
#[must_use]
pub fn view_colors_in_light(
    level: &Level,
    things: &[(Vec2, Thing)],
    casters: &[crate::light::Caster],
    origin: Vec2,
    max_distance: f32,
    sun_angle: f32,
) -> Vec<Color> {
    view_colors_with(
        level,
        things,
        casters,
        origin,
        max_distance,
        sun_angle,
        false,
    )
}

/// The colors of the segments of the Ardean View, as `view_colors_in_light`,
/// with the colour-blind colours or the regular ones
#[must_use]
pub fn view_colors_with(
    level: &Level,
    things: &[(Vec2, Thing)],
    casters: &[crate::light::Caster],
    origin: Vec2,
    max_distance: f32,
    sun_angle: f32,
    colour_blind: bool,
) -> Vec<Color> {
    (0..SEGMENTS)
        .map(|segment| {
            let angle = (segment as f32 + 0.5) / SEGMENTS as f32 * std::f32::consts::TAU;
            let direction = Vec2::from_angle(angle);
            match first_seen(level, things, origin, direction, max_distance) {
                Some((distance, Some(color))) => {
                    let color = if colour_blind {
                        crate::colour_blind::colour_blind(color)
                    } else {
                        color
                    };
                    // Just in front of what is seen, so that the line to the sun starts outside it
                    let point = origin + direction * (distance - 0.25);
                    if crate::light::is_in_shadow(level, casters, point, sun_angle) {
                        crate::light::in_shadow(color)
                    } else {
                        color
                    }
                }
                _ => NOTHING_COLOR,
            }
        })
        .collect()
}

/// The color of the sun, as the Ardean View sees it
pub const SUN_COLOR: Color = Color::srgb(1.0, 0.94, 0.6);

/// How many segments of the Ardean View the sun covers
pub const SUN_SEGMENTS: usize = 5;

/// The angle of the sun, counter-clockwise from the east, in radians.
/// The journey takes one day: low in the east in the morning, in level 1, high above Dahl Radam,
/// in level 5, and low in the west in the evening, in level 9. The sun is always a bit higher
/// than the slopes of the levels. The 'Opening sequence' is in the afternoon
#[must_use]
pub fn sun_angle(level_number: usize, opening: bool) -> f32 {
    let degrees = if opening {
        135.0
    } else {
        let level = level_number.clamp(1, crate::level::LEVEL_COUNT) as f32;
        // Never lower than this, so that the sun is higher than the slopes of the levels
        let lowest = 42.0;
        lowest + (level - 1.0) * (180.0 - 2.0 * lowest) / (crate::level::LEVEL_COUNT as f32 - 1.0)
    };
    f32::to_radians(degrees)
}

/// The sun is seen in the segments of the Ardean View in its direction that see nothing else
pub fn add_the_sun(colors: &mut [Color], angle: f32) {
    let count = colors.len();
    let center = (angle / std::f32::consts::TAU * count as f32).floor() as isize;
    let half = (SUN_SEGMENTS / 2) as isize;
    for offset in -half..=half {
        let segment = (center + offset).rem_euclid(count as isize) as usize;
        if colors[segment] == NOTHING_COLOR {
            colors[segment] = SUN_COLOR;
        }
    }
}

/// The inner and outer radius of the Ardean View, in world units, at a camera zoom.
/// The circle is as big as fits on the screen, and is 10 pixels thick
#[must_use]
pub fn view_radii(zoom: f32) -> (f32, f32) {
    let visible_height = VIEW_HEIGHT * zoom;
    let thickness = THICKNESS_PIXELS * visible_height / WINDOW_HEIGHT_PIXELS;
    let outer = visible_height / 2.0;
    (outer - thickness, outer)
}

/// The inner and outer radius of the Ardean View of a player, with thick skin if `big`:
/// the view of a player with thick skin is twice as thick, so one can see it has thick skin
#[must_use]
pub fn view_radii_of(zoom: f32, big: bool) -> (f32, f32) {
    let (inner, outer) = view_radii(zoom);
    if big {
        (outer - 2.0 * (outer - inner), outer)
    } else {
        (inner, outer)
    }
}

/// A ring of colored segments, centered at the origin
#[must_use]
pub fn ring_mesh(colors: &[Color], inner_radius: f32, outer_radius: f32) -> Mesh {
    let mut positions = Vec::new();
    let mut vertex_colors = Vec::new();
    let mut indices = Vec::new();
    for (segment, color) in colors.iter().enumerate() {
        let start = segment as f32 / colors.len() as f32 * std::f32::consts::TAU;
        let end = (segment + 1) as f32 / colors.len() as f32 * std::f32::consts::TAU;
        let first = positions.len() as u32;
        for (angle, radius) in [
            (start, inner_radius),
            (start, outer_radius),
            (end, outer_radius),
            (end, inner_radius),
        ] {
            let point = Vec2::from_angle(angle) * radius;
            positions.push([point.x, point.y, 0.0]);
            vertex_colors.push(color.to_linear().to_f32_array());
        }
        indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vertex_colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// The Ardean View of a screen that shows a level
fn spawn_ardean_view(
    state: AppState,
) -> impl FnMut(Commands, ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>) {
    move |mut commands, mut meshes, mut materials| {
        commands.spawn((
            DespawnOnExit(state),
            ArdeanView,
            Mesh2d(meshes.add(ring_mesh(&[], 0.0, 0.0))),
            MeshMaterial2d(materials.add(ColorMaterial::default())),
            Transform::from_xyz(0.0, 0.0, ARDEAN_VIEW_Z),
        ));
    }
}

/// The camera zoom: the size of what is shown, where 1.0 is the normal size
#[must_use]
pub fn camera_zoom(projection: &Projection) -> f32 {
    match projection {
        Projection::Orthographic(orthographic) => orthographic.scale,
        _ => 1.0,
    }
}

/// Look around from where the character is, and show what it sees
fn update_ardean_view(
    level: Res<CurrentLevel>,
    players: Query<(&Body, Has<crate::game::ThickSkin>), With<Player>>,
    walk_enemies: Query<(&Body, &WalkEnemy), Without<Player>>,
    crosses: Query<&Body, (With<Cross>, Without<Player>)>,
    extra_lives: Query<&Body, (With<ExtraLife>, Without<Player>)>,
    plants: Query<(&Body, &crate::plant_enemy::PlantEnemy), Without<Player>>,
    enemies: Query<(&Body, &crate::enemies::Enemy), Without<Player>>,
    nsana: Query<
        (&Body, Has<crate::tba_kryd::TbaKryd>),
        (
            Or<(With<crate::nsana::Nsana>, With<crate::tba_kryd::TbaKryd>)>,
            Without<Player>,
        ),
    >,
    mobs: Query<(&Body, &crate::mobs::Mob), Without<Player>>,
    bodies: Query<&Body>,
    colour_blind: Option<Res<crate::colour_blind::ColourBlind>>,
    cameras: Query<&Projection, With<MainCamera>>,
    mut views: Query<(&Mesh2d, &mut Transform), With<ArdeanView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    level_number: Option<Res<crate::game::LevelNumber>>,
    state: Option<Res<State<AppState>>>,
) {
    let opening = state.is_some_and(|state| *state.get() == AppState::Opening);
    let sun = sun_angle(level_number.map_or(1, |number| number.0), opening);
    for projection in &cameras {
        for (player, thick_skin) in &players {
            let big = thick_skin;
            let (inner, outer) = view_radii_of(camera_zoom(projection), big);
            let things: Vec<(Vec2, Thing)> = walk_enemies
                .iter()
                .map(|(enemy, walker)| {
                    (
                        enemy.position,
                        Thing::Walker(walker.kind, walker.direction > 0.0),
                    )
                })
                .chain(crosses.iter().map(|cross| (cross.position, Thing::Cross)))
                .chain(
                    extra_lives
                        .iter()
                        .map(|extra_life| (extra_life.position, Thing::ExtraLife)),
                )
                .chain(plants.iter().filter_map(|(body, plant)| {
                    plant
                        .exposed(body.position.x)
                        .map(|exposed| (exposed.position, Thing::PlantEnemy))
                }))
                .chain(enemies.iter().flat_map(|(body, enemy)| {
                    enemy
                        .parts(body)
                        .into_iter()
                        .map(|part| (part.position, Thing::Enemy(enemy.kind)))
                        .collect::<Vec<_>>()
                }))
                // An nsana, or a Tba Kryd
                .chain(nsana.iter().map(|(body, tba_kryd)| {
                    let thing = if tba_kryd {
                        Thing::TbaKryd
                    } else {
                        Thing::Nsana
                    };
                    (body.position, thing)
                }))
                // A mob is seen as the blocks it covers
                .chain(mobs.iter().flat_map(|(body, mob)| {
                    let blocks = (body.size.x / crate::level::TILE_SIZE).round() as i32;
                    (0..blocks).map(move |index| {
                        let x = body.position.x - body.size.x / 2.0
                            + (index as f32 + 0.5) * crate::level::TILE_SIZE;
                        (Vec2::new(x, body.position.y), Thing::Mob(mob.0))
                    })
                }))
                .collect();
            // Everything with a body casts a shadow: the players, the enemies, the mobs and the
            // items
            let casters: Vec<crate::light::Caster> = bodies
                .iter()
                .map(|body| (body.position, body.size / 2.0))
                .collect();
            let mut colors = view_colors_with(
                &level.0,
                &things,
                &casters,
                player.position,
                SIGHT_DISTANCE,
                sun,
                colour_blind
                    .as_ref()
                    .is_some_and(|colour_blind| colour_blind.0),
            );
            add_the_sun(&mut colors, sun);
            for (mesh, mut transform) in &mut views {
                transform.translation.x = player.position.x;
                transform.translation.y = player.position.y;
                meshes
                    .insert(&mesh.0, ring_mesh(&colors, inner, outer))
                    .unwrap();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests R6.13: The Ardean View shows the position of the sun, when the sun is in view
    /// Tests R27.2: The angle of the sun follows the time of day of the journey (see R17.7):
    /// low in the east in the morning, in level 1, high above Dahl Radam, in level 5, and low in
    /// the west in the evening, in level 9. The 'Opening sequence' is in the afternoon
    #[test]
    fn the_ardean_view_shows_the_sun() {
        // East is at angle zero, west at half a turn
        let degrees = |angle: f32| angle.to_degrees();
        assert!(degrees(sun_angle(1, false)) < 45.0);
        assert!((degrees(sun_angle(5, false)) - 90.0).abs() < 1.0);
        assert!(degrees(sun_angle(9, false)) > 135.0);
        let afternoon = degrees(sun_angle(1, true));
        assert!(afternoon > 90.0 && afternoon < 180.0);
        // In an empty sky, the sun is seen where it is
        let level = Level::new(40, 40);
        let origin = Vec2::new(20.5 * TILE_SIZE, 20.0 * TILE_SIZE);
        let mut colors = view_colors(&level, &[], origin, SIGHT_DISTANCE);
        add_the_sun(&mut colors, sun_angle(5, false));
        assert_eq!(colors[90], SUN_COLOR);
        assert_eq!(colors[0], NOTHING_COLOR);
        // A block in front of the sun hides it
        let mut level = Level::new(40, 40);
        level.set_tile(20, 17, crate::level::Tile::Ground);
        let mut colors = view_colors(&level, &[], origin, SIGHT_DISTANCE);
        add_the_sun(&mut colors, sun_angle(5, false));
        assert_ne!(colors[90], SUN_COLOR);
    }
    /// Tests R27.3: The sun is always a bit higher than the angle of the slopes of the levels,
    /// so that the far side of a slope is not in shadow as a whole
    #[test]
    fn the_sun_is_higher_than_the_slopes() {
        // A slope is how much the ground rises or falls over this many blocks
        let length = 16;
        for number in 1..=crate::level::LEVEL_COUNT {
            let level = Level::load(crate::level::level_path(number)).unwrap();
            let height = |column: i32| {
                (0..level.height() as i32)
                    .find(|&row| level.tile(column, row) != crate::level::Tile::Empty)
                    .map_or(0, |row| level.height() as i32 - row)
            };
            let steepest = (0..level.width() as i32 - length)
                .map(|column| {
                    let rise = (height(column + length) - height(column)).abs() as f32;
                    (rise / length as f32).atan().to_degrees()
                })
                .fold(0.0, f32::max);
            let angle = sun_angle(number, false).to_degrees();
            let elevation = angle.min(180.0 - angle);
            assert!(
                elevation >= steepest + 3.0,
                "level {number}: {elevation} {steepest}"
            );
        }
    }

    use crate::game::LevelPath;
    use crate::test_utils::*;

    /// An empty level of 10x10 tiles
    fn empty_level() -> Level {
        Level::new(10, 10)
    }

    fn center_of(column: usize, row: usize) -> Vec2 {
        crate::physics::tile_center(&empty_level(), column, row)
    }

    /// Helps to test R10.1: Different tiles have different colors, to distinguish them
    #[test]
    fn tiles_have_the_colors_of_the_tileset() {
        let ground = Color::from(Srgba::hex("#808080").unwrap());
        let light_ground = Color::from(Srgba::hex("#ffffff").unwrap());
        assert_eq!(tile_color(Tile::Ground, Side::Vertical), Some(ground));
        assert_eq!(
            tile_color(Tile::Ground, Side::Horizontal),
            Some(light_ground)
        );
        // A pit_edge block looks the same as a regular ground block
        assert_eq!(tile_color(Tile::PitEdge, Side::Vertical), Some(ground));
        // A tile without vertical lines shows the color of its tile at its sides
        let quicksand = Color::from(Srgba::hex("#c8a050").unwrap());
        assert_eq!(tile_color(Tile::Quicksand, Side::Vertical), Some(quicksand));
        assert_eq!(tile_color(Tile::Empty, Side::Vertical), None);
    }

    #[test]
    fn sees_the_first_tile_in_each_direction() {
        let mut level = empty_level();
        level.set_tile(8, 5, Tile::Finish);
        level.set_tile(1, 5, Tile::Ground);
        level.set_tile(4, 1, Tile::Question);
        level.set_tile(4, 8, Tile::PowerUpBlock);
        let origin = center_of(4, 5);
        assert_eq!(
            first_tile_seen(&level, origin, Vec2::X, 1000.0),
            Some((Tile::Finish, Side::Vertical))
        );
        assert_eq!(
            first_tile_seen(&level, origin, Vec2::NEG_X, 1000.0),
            Some((Tile::Ground, Side::Vertical))
        );
        assert_eq!(
            first_tile_seen(&level, origin, Vec2::Y, 1000.0),
            Some((Tile::Question, Side::Horizontal))
        );
        assert_eq!(
            first_tile_seen(&level, origin, Vec2::NEG_Y, 1000.0),
            Some((Tile::PowerUpBlock, Side::Horizontal))
        );
    }

    /// Tests R6.6: At each angle, the circle shows the color of the outline of the first block
    #[test]
    fn cannot_look_behind_anything() {
        let mut level = empty_level();
        level.set_tile(6, 5, Tile::Finish);
        level.set_tile(8, 5, Tile::Question);
        assert_eq!(
            first_tile_seen(&level, center_of(4, 5), Vec2::X, 1000.0),
            Some((Tile::Finish, Side::Vertical))
        );
    }

    #[test]
    fn sees_along_a_diagonal() {
        let mut level = empty_level();
        level.set_tile(6, 3, Tile::Ground);
        let direction = Vec2::new(1.0, 1.0);
        assert_eq!(
            first_tile_seen(&level, center_of(4, 5), direction, 1000.0).map(|(tile, _)| tile),
            Some(Tile::Ground)
        );
    }

    #[test]
    fn sees_nothing_far_away_or_in_empty_space() {
        let mut level = empty_level();
        level.set_tile(9, 5, Tile::Finish);
        assert_eq!(
            first_tile_seen(&level, center_of(4, 5), Vec2::X, 50.0),
            None
        );
        assert_eq!(
            first_tile_seen(&level, center_of(4, 5), Vec2::Y, 1000.0),
            None
        );
    }

    #[test]
    fn view_has_a_color_per_degree() {
        let mut level = empty_level();
        for column in 0..10 {
            level.set_tile(column, 9, Tile::Ground);
        }
        let colors = view_colors(&level, &[], center_of(4, 5), 1000.0);
        assert_eq!(colors.len(), 360);
        // Looking down, the character sees the ground; looking up, nothing
        assert_eq!(
            colors[270],
            tile_color(Tile::Ground, Side::Horizontal).unwrap()
        );
        assert_eq!(colors[90], NOTHING_COLOR);
    }

    /// Tests R6.4: The Ardean View is a circle around the character, as big as fits on the screen,
    #[test]
    fn view_fits_on_the_screen_and_is_20_pixels_thick() {
        assert_eq!(THICKNESS_PIXELS, 20.0);
        let (inner, outer) = view_radii(1.0);
        assert_eq!(outer, VIEW_HEIGHT / 2.0);
        assert!(((outer - inner) * WINDOW_HEIGHT_PIXELS / VIEW_HEIGHT - 20.0).abs() < 0.001);
        let (zoomed_inner, zoomed_outer) = view_radii(2.0);
        assert_eq!(zoomed_outer, 2.0 * outer);
        assert!((zoomed_outer - zoomed_inner - 2.0 * (outer - inner)).abs() < 0.001);
    }

    /// Tests R6.5: The circle is 20 pixels thick. In the Ardean View, it is visible whether
    #[test]
    fn the_view_of_a_player_with_thick_skin_is_twice_as_thick() {
        let (inner, outer) = view_radii(1.0);
        let (big_inner, big_outer) = view_radii_of(1.0, true);
        assert_eq!(big_outer, outer);
        assert!((big_outer - big_inner - 2.0 * (outer - inner)).abs() < 0.001);
        assert_eq!(view_radii_of(1.0, false), (inner, outer));
    }

    #[test]
    fn ring_has_a_colored_quad_per_segment() {
        let colors = [Color::WHITE, Color::BLACK, Color::WHITE];
        let mesh = ring_mesh(&colors, 1.0, 2.0);
        assert_eq!(mesh.count_vertices(), 12);
        assert_eq!(mesh.indices().unwrap().len(), 18);
    }

    #[test]
    fn camera_zoom_is_read_from_the_projection() {
        assert_eq!(
            camera_zoom(&Projection::Orthographic(
                OrthographicProjection::default_2d()
            )),
            1.0
        );
        assert_eq!(
            camera_zoom(&Projection::Perspective(PerspectiveProjection::default())),
            1.0
        );
    }

    fn play_level_1() -> App {
        let mut app = test_app();
        app.insert_resource(LevelPath::default());
        go_to(&mut app, AppState::Playing);
        app.update();
        app
    }

    /// Tests R6.1: The twist of the game is the Ardean View, which shows the 1D view that a 2D character has of the world
    #[test]
    fn ardean_view_is_around_the_player_and_over_everything() {
        let mut app = play_level_1();
        assert_eq!(count::<ArdeanView>(&mut app), 1);
        let player = *app
            .world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<ArdeanView>>();
        let transform = query.single(app.world()).unwrap();
        assert_eq!(transform.translation.truncate(), player.position);
        assert_eq!(transform.translation.z, ARDEAN_VIEW_Z);
    }

    /// Tests R6.10: The Ardean View updates when the character moves
    #[test]
    fn ardean_view_updates_when_the_player_moves() {
        let mut app = play_level_1();
        let handle = app
            .world_mut()
            .query_filtered::<&Mesh2d, With<ArdeanView>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        let colors_before = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&handle)
            .unwrap()
            .attribute(Mesh::ATTRIBUTE_COLOR)
            .unwrap()
            .len();
        assert_eq!(colors_before, 4 * SEGMENTS);
        hold(&mut app, KeyCode::ArrowRight);
        for _ in 0..20 {
            app.update();
        }
        release(&mut app, KeyCode::ArrowRight);
        let player = *app
            .world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<ArdeanView>>();
        assert_eq!(
            query.single(app.world()).unwrap().translation.x,
            player.position.x
        );
    }

    /// Tests R6.7: The Ardean View shows the lighter color when it sees a horizontal outline,
    #[test]
    fn sees_a_box_and_its_side() {
        let half = Vec2::splat(8.0);
        let center = Vec2::new(50.0, 0.0);
        assert_eq!(
            box_hit(Vec2::ZERO, Vec2::X, center, half),
            Some((42.0, Side::Vertical))
        );
        let above = Vec2::new(0.0, 50.0);
        assert_eq!(
            box_hit(Vec2::ZERO, Vec2::Y, above, half),
            Some((42.0, Side::Horizontal))
        );
        // Looking away from the box, or past it
        assert_eq!(box_hit(Vec2::ZERO, Vec2::NEG_X, center, half), None);
        assert_eq!(box_hit(Vec2::ZERO, Vec2::Y, center, half), None);
    }

    /// Tests R6.9: The Ardean View sees enemies and items too, with the same rules as tiles
    #[test]
    fn sees_enemies_before_tiles_behind_them() {
        let mut level = empty_level();
        level.set_tile(8, 5, Tile::Finish);
        let origin = center_of(4, 5);
        let enemy = center_of(6, 5);
        let seen = color_seen(
            &level,
            &[(
                enemy,
                Thing::Walker(crate::walkers::WalkerKind::Harmless, false),
            )],
            origin,
            Vec2::X,
            1000.0,
        )
        .unwrap();
        assert!(
            outline_colors(Thing::Walker(crate::walkers::WalkerKind::Harmless, false))
                .contains(&seen)
        );
        // Without the enemy, the brick is seen
        assert_eq!(
            color_seen(&level, &[], origin, Vec2::X, 1000.0),
            tile_color(Tile::Finish, Side::Vertical)
        );
        // An enemy behind a tile cannot be seen
        let behind = center_of(9, 5);
        assert_eq!(
            color_seen(
                &level,
                &[(
                    behind,
                    Thing::Walker(crate::walkers::WalkerKind::Harmless, false)
                )],
                origin,
                Vec2::X,
                1000.0
            ),
            tile_color(Tile::Finish, Side::Vertical)
        );
    }

    /// The colors of the lines of the outline of a thing
    fn outline_colors(thing: Thing) -> Vec<Color> {
        thing_outline(thing)
            .unwrap()
            .iter()
            .map(|segment| segment.color)
            .collect()
    }

    /// Tests R6.8: The Ardean View sees the outlines of enemies as they are drawn, at any angle
    #[test]
    fn the_ardean_view_sees_the_outlines_of_enemies_at_any_angle() {
        let level = empty_level();
        let origin = center_of(2, 5);
        let enemy = center_of(6, 5);
        for thing in [
            Thing::Walker(crate::walkers::WalkerKind::Harmless, false),
            Thing::Walker(crate::walkers::WalkerKind::Upwards, true),
            Thing::Enemy(crate::enemies::EnemyKind::Floater(
                crate::floating::FloaterKind::Aggressive,
            )),
        ] {
            let mut seen = Vec::new();
            for step in -20..=20 {
                let direction = (enemy + Vec2::new(0.0, step as f32 * 0.4)) - origin;
                if let Some(color) =
                    color_seen(&level, &[(enemy, thing)], origin, direction, 1000.0)
                {
                    assert!(outline_colors(thing).contains(&color), "{thing:?}");
                    if !seen.contains(&color) {
                        seen.push(color);
                    }
                }
            }
            // Slanted lines are seen in colors between the lighter and the darker color
            assert!(seen.len() >= 3, "{thing:?}");
        }
    }

    /// Helps to test R6.8: The Ardean View sees the outlines of enemies as they are drawn, at any angle
    #[test]
    fn the_ardean_view_does_not_see_an_enemy_where_its_outline_is_not() {
        // The top corners of the walk_enemy are outside of its outline
        let level = empty_level();
        let enemy = center_of(6, 5);
        let origin = enemy + Vec2::new(-40.0, 7.5);
        assert_eq!(
            color_seen(
                &level,
                &[(
                    enemy,
                    Thing::Walker(crate::walkers::WalkerKind::Harmless, false)
                )],
                origin,
                Vec2::X,
                1000.0
            ),
            None
        );
    }

    #[test]
    fn a_line_of_an_enemy_outline_is_darker_when_steeper() {
        for thing in [
            Thing::Walker(crate::walkers::WalkerKind::Harmless, false),
            Thing::Enemy(crate::enemies::EnemyKind::Floater(
                crate::floating::FloaterKind::Aggressive,
            )),
        ] {
            let vertical = thing_color(thing, Side::Vertical).unwrap();
            let horizontal = thing_color(thing, Side::Horizontal).unwrap();
            let steepest = thing_outline(thing)
                .unwrap()
                .iter()
                .max_by(|a, b| a.steepness().total_cmp(&b.steepness()))
                .unwrap()
                .color;
            assert_eq!(vertical, steepest);
            assert_ne!(vertical, horizontal);
        }
        // Plants are seen as boxes
        assert!(thing_outline(Thing::PlantEnemy).is_none());
    }

    #[test]
    fn enemies_are_darker_vertically() {
        let vertical = thing_color(
            Thing::Walker(crate::walkers::WalkerKind::Harmless, false),
            Side::Vertical,
        )
        .unwrap()
        .to_srgba();
        let horizontal = thing_color(
            Thing::Walker(crate::walkers::WalkerKind::Harmless, false),
            Side::Horizontal,
        )
        .unwrap()
        .to_srgba();
        assert!(
            vertical.red + vertical.green + vertical.blue
                < horizontal.red + horizontal.green + horizontal.blue
        );
    }

    /// Tests R6.11: Whatever the zoom, the character sees 13 blocks far in all directions in the Ardean View,
    /// so that, in the menu screens, it also sees the enemies in the corners of the room
    #[test]
    fn character_sees_13_blocks_far() {
        assert_eq!(SIGHT_DISTANCE, 13.0 * TILE_SIZE);
        let mut level = Level::new(30, 3);
        let origin = crate::physics::tile_center(&level, 0, 1);
        // A block whose near side is 12.5 blocks away can be seen, one 14.5 blocks away cannot
        level.set_tile(13, 1, Tile::Finish);
        let colors = view_colors(&level, &[], origin, SIGHT_DISTANCE);
        assert_ne!(colors[0], NOTHING_COLOR);
        level.set_tile(13, 1, Tile::Empty);
        level.set_tile(15, 1, Tile::Finish);
        let colors = view_colors(&level, &[], origin, SIGHT_DISTANCE);
        assert_eq!(colors[0], NOTHING_COLOR);
    }

    #[test]
    fn sees_crosses_in_red() {
        let level = empty_level();
        let cross = center_of(6, 5);
        let seen = color_seen(
            &level,
            &[(cross, Thing::Cross)],
            center_of(4, 5),
            Vec2::X,
            1000.0,
        )
        .unwrap();
        assert!(outline_colors(Thing::Cross).contains(&seen));
        let red = seen.to_srgba();
        assert!(red.red > red.green && red.red > red.blue);
    }

    /// Helps to test R6.8: The Ardean View sees the outlines of enemies as they are drawn, at any angle
    #[test]
    fn the_ardean_view_sees_the_outlines_of_items_at_any_angle() {
        for thing in [Thing::Cross, Thing::ExtraLife] {
            assert!(thing_outline(thing).is_some(), "{thing:?}");
        }
    }

    /// Helps to test R6.9: The Ardean View sees enemies and power-ups too, with the same rules as tiles
    #[test]
    fn ardean_view_sees_crosses_while_playing() {
        let mut app = play_level_1();
        let player = *app
            .world_mut()
            .query_filtered::<&Body, With<Player>>()
            .single(app.world())
            .unwrap();
        let assets = app.world().resource::<crate::assets::GameAssets>().clone();
        crate::game::spawn_cross(
            &mut app.world_mut().commands(),
            &assets,
            player.position + Vec2::new(0.0, 3.0 * TILE_SIZE),
        );
        app.world_mut().flush();
        app.update();
        let handle = app
            .world_mut()
            .query_filtered::<&Mesh2d, With<ArdeanView>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        let mesh = app.world().resource::<Assets<Mesh>>().get(&handle).unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
            mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("The Ardean View has vertex colors");
        };
        // Looking straight up, the character sees the underside of the cross,
        // which is in its own shadow, as it is away from the sun
        let red = crate::light::in_shadow(thing_color(Thing::Cross, Side::Horizontal).unwrap())
            .to_linear()
            .to_f32_array();
        assert_eq!(colors[4 * 90], red);
    }

    #[test]
    fn sees_the_nearest_of_two_things() {
        let level = empty_level();
        let near = (center_of(6, 5), Thing::Cross);
        let far = (
            center_of(8, 5),
            Thing::Walker(crate::walkers::WalkerKind::Harmless, false),
        );
        let seen = color_seen(&level, &[far, near], center_of(4, 5), Vec2::X, 1000.0).unwrap();
        assert!(outline_colors(Thing::Cross).contains(&seen));
    }

    /// Helps to test R6.9: The Ardean View sees enemies and power-ups too, with the same rules as tiles
    #[test]
    fn sees_walking_enemies_in_their_colors() {
        let mut colors = std::collections::HashSet::new();
        // Walkers are seen with their spikes, as `Thing::Walker`
        for kind in crate::enemies::EnemyKind::ALL
            .into_iter()
            .filter(|kind| !matches!(kind, crate::enemies::EnemyKind::Walker(_)))
        {
            let vertical = thing_color(Thing::Enemy(kind), Side::Vertical).unwrap();
            let horizontal = thing_color(Thing::Enemy(kind), Side::Horizontal).unwrap();
            assert_ne!(vertical, horizontal);
            colors.insert(format!("{vertical:?}"));
        }
        // Floating enemies share the colors of their compartments: green and magenta
        assert!(colors.len() > 2);
    }

    #[test]
    fn sees_plants_in_their_colors() {
        let vertical = thing_color(Thing::PlantEnemy, Side::Vertical).unwrap();
        let horizontal = thing_color(Thing::PlantEnemy, Side::Horizontal).unwrap();
        assert_ne!(vertical, horizontal);
    }

    #[test]
    fn sees_extra_lives_in_greens() {
        for side in [Side::Horizontal, Side::Vertical] {
            let color = thing_color(Thing::ExtraLife, side).unwrap().to_srgba();
            assert!(color.green > color.red && color.green > color.blue);
        }
    }

    #[test]
    fn power_up_and_star_blocks_look_like_question_blocks() {
        for tile in [Tile::PowerUpBlock, Tile::ExtraLifeBlock] {
            for side in [Side::Horizontal, Side::Vertical] {
                let color = tile_color(tile, side).unwrap().to_srgba();
                let question = tile_color(Tile::Question, side).unwrap().to_srgba();
                assert!((color.red - question.red).abs() < 0.05);
                assert!((color.green - question.green).abs() < 0.05);
                assert!((color.blue - question.blue).abs() < 0.05);
            }
        }
    }

    /// Tests R6.12: How far the player can see is called 1 Ardean Distance, or 1 AD for short
    #[test]
    fn how_far_the_player_sees_is_one_ardean_distance() {
        assert!((ARDEAN_DISTANCE - SIGHT_DISTANCE).abs() < f32::EPSILON);
        assert!(read_requirements().contains("1 Ardean Distance, or 1 AD"));
    }

    fn read_requirements() -> String {
        std::fs::read_to_string("docs/requirements.md").unwrap()
    }
}
