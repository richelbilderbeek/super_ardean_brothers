//! Images and the sprites made from them.

use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::tile_center;
use crate::svg::{SVG_SCALE, svg_to_image};
use bevy::prelude::*;

/// The images used in the game
#[derive(Resource, Debug, Clone, Default)]
pub struct GameAssets {
    pub tileset: Handle<Image>,
    pub tileset_layout: Handle<TextureAtlasLayout>,
    /// The animation frames of the player, with its track at different positions
    pub player_frames: Vec<Handle<Image>>,
    /// The animation frames of the cross item, with its track at different positions
    pub cross_frames: Vec<Handle<Image>>,
    /// The walker enemies, in the order of `WalkerKind::ALL`
    pub walkers: Vec<Handle<Image>>,
    /// The extra life item
    pub extra_life: Handle<Image>,
    /// The outlines of the houses, from small to big
    pub houses: Vec<Handle<Image>>,
    /// The extra stairs to a house that lies deeper
    pub house_stairs: Handle<Image>,
    pub flashbang: Handle<Image>,
    /// The `plant_enemy`, that lives in its block in the ground
    pub plant_enemy: Handle<Image>,
    /// The floating enemies, in the order of `FloaterKind::ALL`
    pub floaters: Vec<Handle<Image>>,
    /// The bouncing enemies, in the order of `BouncerKind::ALL`
    pub bouncers: Vec<Handle<Image>>,
    pub balat_srar: Handle<Image>,
    pub mil_dwili: Handle<Image>,
    /// A Mil Dwili with its arms extended
    pub mil_dwili_striking: Handle<Image>,
    pub tahti_neml: Handle<Image>,
    pub bes_sallur: Handle<Image>,
    pub nsana: Handle<Image>,
    pub bar_prala: Handle<Image>,
    pub shrine: Handle<Image>,
    pub zar_hyet: Handle<Image>,
    pub tba_kryd: Handle<Image>,
    pub ra_nifid: Handle<Image>,
    pub ilma_kabosh: Handle<Image>,
    pub jirri_basla: Handle<Image>,
    /// What enemies throw
    /// The sad music on the 'Game Over' screen
    pub game_over_music: Handle<AudioSource>,
    /// The sound played when the player takes an extra life
    pub extra_life_sound: Handle<AudioSource>,
    /// A key turning in a lock
    pub key_sound: Handle<AudioSource>,
    /// The animation frames of player 2, Drabk, and of Drabk filled in
    pub player_2_frames: Vec<Handle<Image>>,
    /// The animation frames of player 1 and player 2 with thick skin: a twice as thick outline
    pub player_thick_frames: Vec<Handle<Image>>,
    /// The animation frames of the players with the colour-blind colours:
    /// player 1, player 2, player 1 with thick skin and player 2 with thick skin
    pub player_colour_blind_frames: Vec<Vec<Handle<Image>>>,
    /// The animation frames of the cross with the colour-blind colours
    pub cross_colour_blind_frames: Vec<Handle<Image>>,
    /// The insides of the players, shown in the 2D view below their outline:
    /// player 1, player 2, and these two with the colour-blind colours.
    /// The insides do not move: only the outline of a player needs animation frames
    pub player_insides: Vec<Handle<Image>>,
    pub player_2_thick_frames: Vec<Handle<Image>>,
    /// The animation frames of the enemies with a moving outline, per `MovingSprite`:
    /// first with the regular colours, then with the colour-blind colours
    pub moving_outline_frames: Vec<Vec<Handle<Image>>>,
    /// The song played when the player died
    pub death_music: Handle<AudioSource>,
    /// The sound played when the player is hit, yet invincible
    pub hit_sound: Handle<AudioSource>,
    /// The sound played when the player takes a cross and gets thick skin
    pub grow_sound: Handle<AudioSource>,
    /// The sound played when the player jumps on an enemy
    pub stomp_sound: Handle<AudioSource>,
    /// The song played when a level is cleared
    pub level_cleared_music: Handle<AudioSource>,
    /// The song played when the game is won
    pub game_won_music: Handle<AudioSource>,
}

/// The player and items are shown big, so their images are drawn at this many pixels per SVG unit
pub const PLAYER_SVG_SCALE: f32 = 16.0;

/// The number of animation frames of the player's track
pub const TRACK_FRAMES: usize = 48;

/// The length of one dash of the player's track, in pixels, as in `player_1.svg`
pub const TRACK_DASH: f32 = 6.0;

/// The image of player 1, Yendred, of which the outline looks like the track of a tank
pub const PLAYER_SVG: &str = include_str!("../assets/sprites/player_1.svg");

/// The image of the cross item, of which the outline looks like the track of a tank
#[cfg(test)]
const CROSS_SVG: &str = include_str!("../assets/sprites/cross.svg");

/// The image of player 2, Drabk
#[cfg(test)]
const PLAYER_2_SVG: &str = PLAYER_2_OUTLINE_SVG;

/// The images of player 1, the cross and player 2 in the 2D view, which also show their insides,
/// from which their animation frames are drawn
pub const TRACK_SOURCES: [&str; 3] = [
    include_str!("../assets/sprites_2d/player_1.svg"),
    include_str!("../assets/sprites_2d/cross.svg"),
    include_str!("../assets/sprites_2d/player_2.svg"),
];

/// The distance after which the track looks the same again, in pixels:
/// a thick dash and a thin dash
#[must_use]
pub fn track_period() -> f32 {
    2.0 * TRACK_DASH
}

/// An image with a track, with its track moved along the outline over a distance.
/// A positive distance moves the track clockwise
///
/// # Panics
///
/// When a dash offset in the image is not a number
#[must_use]
pub fn track_svg(source: &str, distance: f32) -> String {
    use std::fmt::Write;
    let mut parts = source.split("<path");
    let mut svg = parts.next().unwrap().to_string();
    for part in parts {
        let Some((before, after)) = part.split_once("stroke-dashoffset=\"") else {
            svg += "<path";
            svg += part;
            continue;
        };
        let (offset, rest) = after.split_once('"').unwrap();
        let offset: f32 = offset.parse().unwrap();
        // Adding 0.0 turns -0.0 into 0.0
        let offset = (offset - distance).rem_euclid(track_period()) + 0.0;
        // A dashed line that shows no dash is left out: drawing it gives a warning
        if !shows_a_dash(offset, path_length(part)) {
            svg += &part[part.find("/>").map_or(part.len(), |end| end + 2)..];
            continue;
        }
        let _ = write!(svg, "<path{before}stroke-dashoffset=\"{offset}\"{rest}");
    }
    svg
}

/// The length of the lines of an SVG path element, of which the path data has only M and L
fn path_length(element: &str) -> f32 {
    let data = element.split(" d=\"").nth(1).unwrap_or_default();
    let numbers: Vec<f32> = data
        .split('"')
        .next()
        .unwrap()
        .replace(['M', 'L', 'Z'], " ")
        .split_whitespace()
        .filter_map(|number| number.parse().ok())
        .collect();
    let (pairs, _) = numbers.as_chunks::<2>();
    pairs
        .iter()
        .map(|&[x, y]| Vec2::new(x, y))
        .collect::<Vec<_>>()
        .windows(2)
        .map(|pair| pair[0].distance(pair[1]))
        .sum()
}

/// Does a dashed line of a moving outline show a dash?
/// Its dashes start `offset` into the pattern of a dash and a gap, each `TRACK_DASH` long
#[must_use]
pub fn shows_a_dash(offset: f32, length: f32) -> bool {
    let offset = offset.rem_euclid(track_period());
    offset < TRACK_DASH || track_period() - offset < length
}

/// The animation frame of the player's track, after it moved over a distance
#[must_use]
pub fn track_frame(distance: f32) -> usize {
    let fraction = distance.rem_euclid(track_period()) / track_period();
    (fraction * TRACK_FRAMES as f32).floor() as usize % TRACK_FRAMES
}

/// All animation frames of an image with a track, drawn
fn draw_track_frames(source: &str) -> Vec<Image> {
    draw_track_frames_at(source, PLAYER_SVG_SCALE)
}

/// All animation frames of an image with a track, drawn with `scale` pixels per SVG unit
fn draw_track_frames_at(source: &str, scale: f32) -> Vec<Image> {
    (0..TRACK_FRAMES)
        .map(|frame| {
            let distance = frame as f32 * track_period() / TRACK_FRAMES as f32;
            let svg = track_svg(source, distance);
            svg_to_image(svg.as_bytes(), scale).expect("The image is valid")
        })
        .collect()
}

/// The animation frames of the enemies with a moving outline, drawn only once
/// The images of the enemies with a moving outline in the 2D view, with the colour-blind colours,
/// in the order of `MovingSprite::ALL`
const MOVING_SPRITES_COLOUR_BLIND: [&str; 5] = [
    include_str!("../assets/sprites_2d_colour_blind/harmless_walker.svg"),
    include_str!("../assets/sprites_2d_colour_blind/forward_walker.svg"),
    include_str!("../assets/sprites_2d_colour_blind/horizontal_walker.svg"),
    include_str!("../assets/sprites_2d_colour_blind/upwards_walker.svg"),
    include_str!("../assets/sprites_2d_colour_blind/aggressive_walker.svg"),
];

static MOVING_OUTLINE_IMAGES: std::sync::LazyLock<Vec<Vec<Image>>> =
    std::sync::LazyLock::new(|| {
        // The regular colours first, then the colour-blind colours
        crate::enemies::MovingSprite::ALL
            .iter()
            .map(|sprite| sprite.svg_2d())
            .chain(MOVING_SPRITES_COLOUR_BLIND)
            .map(|svg| draw_track_frames_at(svg, SVG_SCALE))
            .collect()
    });

/// The animation frames of the players and the cross, drawn only once.
/// The players are shown as their outlines, apart from in the 2D view, which also shows their
/// insides. The cross is only shown in the 2D view
static TRACK_FRAME_IMAGES: std::sync::LazyLock<[Vec<Image>; 10]> = std::sync::LazyLock::new(|| {
    [
        draw_track_frames(PLAYER_SVG),
        draw_track_frames(TRACK_SOURCES[1]),
        draw_track_frames(PLAYER_2_OUTLINE_SVG),
        draw_track_frames(&thick_svg(PLAYER_SVG)),
        draw_track_frames(&thick_svg(PLAYER_2_OUTLINE_SVG)),
        draw_track_frames(PLAYER_COLOUR_BLIND_SVG),
        draw_track_frames(PLAYER_2_COLOUR_BLIND_SVG),
        draw_track_frames(&thick_svg(PLAYER_COLOUR_BLIND_SVG)),
        draw_track_frames(&thick_svg(PLAYER_2_COLOUR_BLIND_SVG)),
        draw_track_frames(CROSS_2D_COLOUR_BLIND_SVG),
    ]
});

/// The outline of player 1 with the colour-blind colours
const PLAYER_COLOUR_BLIND_SVG: &str = include_str!("../assets/sprites_colour_blind/player_1.svg");

/// The outline of player 2 with the colour-blind colours
const PLAYER_2_COLOUR_BLIND_SVG: &str = include_str!("../assets/sprites_colour_blind/player_2.svg");

/// The cross in the 2D view with the colour-blind colours
const CROSS_2D_COLOUR_BLIND_SVG: &str = include_str!("../assets/sprites_2d_colour_blind/cross.svg");

/// The insides of the players, as one image each, as they do not move:
/// player 1, player 2, and these two with the colour-blind colours.
/// These are the images of the 2D view, of which the outline is covered
/// by the animation frames of the outline
static INSIDES_IMAGES: std::sync::LazyLock<[Image; 4]> = std::sync::LazyLock::new(|| {
    [
        TRACK_SOURCES[0],
        TRACK_SOURCES[2],
        include_str!("../assets/sprites_2d_colour_blind/player_1.svg"),
        include_str!("../assets/sprites_2d_colour_blind/player_2.svg"),
    ]
    .map(|source| {
        crate::svg::svg_to_image(source.as_bytes(), PLAYER_SVG_SCALE).expect("The image is valid")
    })
});

/// The outline of player 2, Drabk
const PLAYER_2_OUTLINE_SVG: &str = include_str!("../assets/sprites/player_2.svg");

/// The image of a player with thick skin: its outline is twice as thick
#[must_use]
pub fn thick_svg(svg: &str) -> String {
    svg.replace("stroke-width=\"0.75\"", "stroke-width=\"1.5\"")
}

/// All animation frames of an image with a track:
/// 0 is player 1, 1 is the cross, 2 is player 2, 3 and 4 are players 1 and 2 with thick skin
fn track_frames(which: usize, images: &mut Assets<Image>) -> Vec<Handle<Image>> {
    TRACK_FRAME_IMAGES[which]
        .iter()
        .map(|image| images.add(image.clone()))
        .collect()
}

/// Load the images
pub fn load_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut images: ResMut<Assets<Image>>,
) {
    let tile_count = (Tile::ALL.len() - 1 + GROUND_EDGES_COUNT) as u32;
    let tile_pixels = (TILE_SIZE * SVG_SCALE) as u32;
    let layout =
        TextureAtlasLayout::from_grid(UVec2::splat(tile_pixels), tile_count, 1, None, None);
    commands.insert_resource(GameAssets {
        tileset: asset_server.load("levels/tileset.svg"),
        tileset_layout: layouts.add(layout),
        player_frames: track_frames(0, &mut images),
        cross_frames: track_frames(1, &mut images),
        walkers: crate::walkers::WalkerKind::ALL
            .iter()
            .map(|kind| asset_server.load(format!("sprites/{}.svg", kind.name())))
            .collect(),
        extra_life: asset_server.load("sprites/extra_life.svg"),
        house_stairs: asset_server.load("sprites/house_stairs.svg"),
        houses: crate::houses::HouseKind::ALL
            .iter()
            .map(|kind| asset_server.load(format!("sprites/{}.svg", kind.name())))
            .collect(),
        flashbang: asset_server.load("sprites/flashbang.svg"),
        plant_enemy: asset_server.load("sprites/plant_enemy.svg"),
        floaters: crate::floating::FloaterKind::ALL
            .iter()
            .map(|kind| asset_server.load(format!("sprites/{}.svg", kind.name())))
            .collect(),
        bouncers: crate::bouncing::BouncerKind::ALL
            .iter()
            .map(|kind| asset_server.load(format!("sprites/{}.svg", kind.name())))
            .collect(),
        balat_srar: asset_server.load("sprites/balat_srar.svg"),
        mil_dwili: asset_server.load("sprites/mil_dwili.svg"),
        mil_dwili_striking: asset_server.load("sprites/mil_dwili_striking.svg"),
        tahti_neml: asset_server.load("sprites/tahti_neml.svg"),
        bes_sallur: asset_server.load("sprites/bes_sallur.svg"),
        nsana: asset_server.load("sprites/nsana.svg"),
        bar_prala: asset_server.load("sprites/bar_prala.svg"),
        shrine: asset_server.load("sprites/shrine.svg"),
        zar_hyet: asset_server.load("sprites/zar_hyet.svg"),
        tba_kryd: asset_server.load("sprites/tba_kryd.svg"),
        ra_nifid: asset_server.load("sprites/ra_nifid.svg"),
        ilma_kabosh: asset_server.load("sprites/ilma_kabosh.svg"),
        jirri_basla: asset_server.load("sprites/jirri_basla.svg"),
        game_over_music: asset_server.load("music/game_over.ogg"),
        extra_life_sound: asset_server.load("sounds/extra_life.ogg"),
        key_sound: asset_server.load("sounds/key.ogg"),
        player_2_frames: track_frames(2, &mut images),
        player_thick_frames: track_frames(3, &mut images),
        player_colour_blind_frames: (5..9)
            .map(|which| track_frames(which, &mut images))
            .collect(),
        cross_colour_blind_frames: track_frames(9, &mut images),
        player_insides: INSIDES_IMAGES
            .iter()
            .map(|image| images.add(image.clone()))
            .collect(),
        player_2_thick_frames: track_frames(4, &mut images),
        moving_outline_frames: MOVING_OUTLINE_IMAGES
            .iter()
            .map(|frames| {
                frames
                    .iter()
                    .map(|image| images.add(image.clone()))
                    .collect()
            })
            .collect(),
        death_music: asset_server.load("music/death.ogg"),
        hit_sound: asset_server.load("sounds/hit.ogg"),
        grow_sound: asset_server.load("sounds/grow.ogg"),
        stomp_sound: asset_server.load("sounds/stomp.ogg"),
        level_cleared_music: asset_server.load("music/level_cleared.ogg"),
        game_won_music: asset_server.load("music/game_won.ogg"),
    });
}

/// The sides of a ground block that show a line: those without ground next to it
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // One for every side
pub struct GroundEdges {
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
    pub left: bool,
}

/// The number of kinds of ground blocks in the game: one for every combination of sides
pub const GROUND_EDGES_COUNT: usize = 2 * GROUND_EDGE_KINDS;

impl GroundEdges {
    /// The index of the image of this kind of ground block, in the tileset of the game:
    /// after the tiles, where the bits of the index are 1 top, 2 right, 4 bottom, 8 left
    #[must_use]
    pub fn atlas_index(self) -> usize {
        Tile::ALL.len() - 1
            + usize::from(self.top)
            + 2 * usize::from(self.right)
            + 4 * usize::from(self.bottom)
            + 8 * usize::from(self.left)
    }
}

/// The sides of a ground block that show a line: those without ground next to it.
/// The sides of the level and what is below the level count as ground
#[must_use]
pub fn ground_edges(level: &Level, column: i32, row: i32) -> GroundEdges {
    let width = level.width() as i32;
    let height = level.height() as i32;
    let ground = |column: i32, row: i32| {
        if row < 0 {
            return false;
        }
        if column < 0 || column >= width || row >= height {
            return true;
        }
        // A crate in the ground is part of the ground.
        // The ground stops at the wall of finish blocks, without a line at its side
        matches!(
            level.tile(column, row),
            Tile::Ground
                | Tile::Brick
                | Tile::QuestionUp
                | Tile::PowerUpBlockUp
                | Tile::ExtraLifeBlockUp
                | Tile::FlashbangBlockUp
                | Tile::KeyBlockUp
                | Tile::PitEdge
                | Tile::PlantEnemy
                | Tile::Quicksand
                | Tile::Finish
                | Tile::ClosedDoorStairs
                | Tile::ClosedDoor
        )
    };
    GroundEdges {
        top: !ground(column, row - 1),
        right: !ground(column + 1, row),
        bottom: !ground(column, row + 1),
        left: !ground(column - 1, row),
    }
}

/// Empty tiles are hidden, and so is the inside of the ground, which shows no lines
#[must_use]
pub fn visibility_at(level: &Level, column: i32, row: i32) -> Visibility {
    let tile = level.tile(column, row);
    if matches!(tile, Tile::Ground | Tile::PitEdge | Tile::Brick)
        && ground_edges(level, column, row) == GroundEdges::default()
    {
        Visibility::Hidden
    } else if tile == Tile::Quicksand && level.tile(column, row - 1) == Tile::Quicksand {
        // Of quicksand, only the top line is visible
        Visibility::Hidden
    } else {
        tile_visibility(tile)
    }
}

/// The number of images of ground blocks, one for each combination of sides with a line
pub const GROUND_EDGE_KINDS: usize = 16;

/// The index in the tileset of the game of the image of a tile at a place in a level
#[must_use]
pub fn atlas_index_at(level: &Level, column: i32, row: i32) -> usize {
    let tile = level.tile(column, row);
    // A pit_edge block looks the same as a regular ground block.
    // A brick looks the same too, but red: its images are after those of the ground blocks
    if matches!(tile, Tile::Ground | Tile::PitEdge) {
        ground_edges(level, column, row).atlas_index()
    } else if tile == Tile::Brick {
        ground_edges(level, column, row).atlas_index() + GROUND_EDGE_KINDS
    } else {
        tile.atlas_index().unwrap_or(0)
    }
}

/// The position of a tile in a level
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct TileCell {
    pub column: usize,
    pub row: usize,
}

/// A sprite of an image, shown at the size of one tile
#[must_use]
pub fn sprite_of(image: &Handle<Image>) -> Sprite {
    Sprite {
        custom_size: Some(Vec2::splat(TILE_SIZE)),
        ..Sprite::from_image(image.clone())
    }
}

/// The sprite of a tile. Empty tiles get the first image, but are hidden.
#[must_use]
pub fn tile_sprite(assets: &GameAssets, tile: Tile) -> Sprite {
    Sprite {
        custom_size: Some(Vec2::splat(TILE_SIZE)),
        ..Sprite::from_atlas_image(
            assets.tileset.clone(),
            TextureAtlas {
                layout: assets.tileset_layout.clone(),
                index: tile.atlas_index().unwrap_or(0),
            },
        )
    }
}

/// Empty tiles are hidden
#[must_use]
pub fn tile_visibility(tile: Tile) -> Visibility {
    if tile == Tile::Empty {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    }
}

/// Spawn a sprite for every cell of the level, as children of a parent
pub fn spawn_tiles(commands: &mut Commands, level: &Level, assets: &GameAssets, parent: Entity) {
    for row in 0..level.height() {
        for column in 0..level.width() {
            let tile = level.tile(column as i32, row as i32);
            let mut sprite = tile_sprite(assets, tile);
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = atlas_index_at(level, column as i32, row as i32);
            }
            commands.spawn((
                ChildOf(parent),
                TileCell { column, row },
                sprite,
                visibility_at(level, column as i32, row as i32),
                Transform::from_translation(tile_center(level, column, row).extend(0.0)),
            ));
        }
    }
}

/// Make the tile sprites show the tiles of the level
pub fn refresh_tiles(level: &Level, tiles: &mut Query<(&TileCell, &mut Sprite, &mut Visibility)>) {
    for (cell, mut sprite, mut visibility) in tiles.iter_mut() {
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = atlas_index_at(level, cell.column as i32, cell.row as i32);
        }
        *visibility = visibility_at(level, cell.column as i32, cell.row as i32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    /// Tests R10.6: The ground is shown as its outline only, not its insides: a ground block shows
    /// a line only at its sides where there is no ground next to it
    /// Tests R10.6.2: For example, a ground block with ground at its left, right and below shows
    /// only a line at its top
    /// Tests R10.6.3: The sides of the level and what is below the level count as ground
    #[test]
    fn the_ground_is_shown_as_its_outline_only() {
        let mut level = Level::new(5, 4);
        for column in 0..5 {
            for row in 2..4 {
                level.set_tile(column, row, Tile::Ground);
            }
        }
        level.set_tile(2, 1, Tile::Ground);
        // A ground block with ground at its left, right and below: only a line at its top
        assert_eq!(
            ground_edges(&level, 1, 2),
            GroundEdges {
                top: true,
                right: false,
                bottom: false,
                left: false
            }
        );
        // A ground block on top of the hill: lines at its top, left and right
        assert_eq!(
            ground_edges(&level, 2, 1),
            GroundEdges {
                top: true,
                right: true,
                bottom: false,
                left: true
            }
        );
        // Below the hill, inside the ground, and at the sides and the bottom of the level: no lines
        assert_eq!(ground_edges(&level, 2, 2), GroundEdges::default());
        assert_eq!(ground_edges(&level, 0, 3), GroundEdges::default());
        // Above the level is no ground
        level.set_tile(4, 0, Tile::Ground);
        assert!(ground_edges(&level, 4, 0).top);
        // Each kind of ground block has its own image
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        for index in 0..16 {
            assert!(tileset.contains(&format!(r#"id="ground_edges_{index}""#)));
        }
        let a = ground_edges(&level, 1, 2).atlas_index();
        let b = ground_edges(&level, 2, 1).atlas_index();
        assert_ne!(a, b);
        assert!(a >= Tile::ALL.len() - 1);
    }

    /// Helps to test R11.1: There are three types of power-ups: crosses, flashbangs and extra lives
    #[test]
    fn there_are_three_power_ups() {
        for path in [
            "assets/sprites/cross.svg",
            "assets/sprites/flashbang.svg",
            "assets/sprites/extra_life.svg",
        ] {
            assert!(std::path::Path::new(path).exists(), "{path}");
        }
        for path in [
            "assets/sprites/fire_flower.svg",
            "assets/sprites/fire_ball.svg",
            "assets/sprites/star.svg",
            "assets/sprites/player_1_solid.svg",
            "assets/sprites/player_2_solid.svg",
            "assets/music/star_power.ogg",
        ] {
            assert!(!std::path::Path::new(path).exists(), "{path}");
        }
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        assert!(!tileset.contains("star_block"));
    }

    #[test]
    fn assets_are_loaded_at_startup() {
        let app = test_app();
        assert!(app.world().get_resource::<GameAssets>().is_some());
    }

    #[test]
    fn empty_tiles_are_hidden() {
        assert_eq!(tile_visibility(Tile::Empty), Visibility::Hidden);
        assert_eq!(tile_visibility(Tile::Question), Visibility::Inherited);
    }

    #[test]
    fn tile_sprite_uses_the_atlas_index() {
        let sprite = tile_sprite(&GameAssets::default(), Tile::Question);
        assert_eq!(sprite.custom_size, Some(Vec2::splat(TILE_SIZE)));
        assert_eq!(sprite.texture_atlas.unwrap().index, 1);
    }

    #[test]
    fn sprites_have_the_size_of_a_tile() {
        let sprite = sprite_of(&Handle::default());
        assert_eq!(sprite.custom_size, Some(Vec2::splat(TILE_SIZE)));
    }
    /// The values of an attribute in an SVG file, such as all stroke colors
    fn attribute_values(svg: &str, attribute: &str) -> Vec<String> {
        svg.split(&format!(" {attribute}=\""))
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap().to_string())
            .collect()
    }

    /// The part of the tileset of the tile with an id, such as 'ground'
    fn tile_group(svg: &str, id: &str) -> String {
        let start = svg.find(&format!("<g id=\"{id}\"")).unwrap();
        svg[start..].split("</g>").next().unwrap().to_string()
    }

    /// The brightness of a color such as '#c06020'
    fn brightness(color: &str) -> f32 {
        let color = Srgba::hex(color).unwrap();
        color.red + color.green + color.blue
    }

    /// Tests R10.1: Different tiles have different colors, to distinguish them,
    /// apart from the crates of the second kind, of which the contents are a surprise
    #[test]
    fn every_tile_has_its_own_colors() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let groups: std::collections::HashSet<_> = svg
            .split("<g ")
            .skip(1)
            // The kinds of ground blocks are all ground
            .filter(|group| {
                !group.starts_with(r#"id="ground_edges_"#)
                    && !group.starts_with(r#"id="brick_edges_"#)
            })
            // The crates of the second kind look the same
            .filter(|group| !group.contains(r#"_up""#) || group.starts_with(r#"id="question_up""#))
            .map(|group| {
                let content = group.split_once(' ').unwrap().1;
                attribute_values(content, "stroke").join(",")
            })
            .collect();
        // Not empty, and four crates of the second kind look as the first one
        assert_eq!(groups.len(), Tile::ALL.len() - 1 - 4);
    }

    /// Tests R8.3: Vertical lines are always darker than horizontal lines, in every sprite and tile,
    #[test]
    fn horizontal_outlines_of_blocks_are_lighter() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        // A finish block has only a vertical line
        for id in ["ground", "question", "pit_edge"] {
            let group = tile_group(&svg, id);
            let strokes = attribute_values(&group, "stroke");
            let (vertical, horizontal) = (&strokes[0], &strokes[1]);
            assert!(group.contains(r#"class="horizontal""#), "{id}");
            assert!(brightness(horizontal) > brightness(vertical), "{id}");
        }
    }

    /// Helps to test R8.2: For the Ardean View, every sprite and tile is only an outline, without lines inside it
    #[test]
    fn sprites_have_thick_outlines() {
        // The player has a thin track instead
        {
            let path = "assets/levels/tileset.svg";
            let svg = std::fs::read_to_string(path).unwrap();
            let widths: Vec<f32> = attribute_values(&svg, "stroke-width")
                .iter()
                .map(|width| width.parse().unwrap())
                .collect();
            assert!(widths.iter().any(|&width| width >= 1.5), "{path}");
        }
    }

    /// Tests R8.2: For the Ardean View, every sprite and tile is only an outline, without lines inside it
    #[test]
    fn every_tile_is_only_an_outline() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let tiles: Vec<&str> = svg.split("<g ").skip(1).collect();
        // The tiles, and the kinds of ground blocks of the game
        assert_eq!(tiles.len(), Tile::ALL.len() - 1 + GROUND_EDGES_COUNT);
        for tile in tiles {
            let content = tile
                .split_once('>')
                .unwrap()
                .1
                .split("</g>")
                .next()
                .unwrap();
            // At most a horizontal and a vertical part, without anything filled.
            // The tiles of enemies are their outlines, of which every line has its own color
            if !content.contains("class=\"segment\"") {
                assert!(content.matches('<').count() <= 2, "{tile}");
            }
            assert!(tile.contains(r#"fill="none""#), "{tile}");
        }
    }

    /// Tests R3.6: The game runs without warnings
    #[test]
    fn every_dashed_line_of_a_moving_outline_shows_a_dash() {
        // A dashed line that shows no dash gives a warning when it is drawn
        let sources: Vec<&str> = crate::enemies::MovingSprite::ALL
            .iter()
            .map(|sprite| sprite.svg())
            .chain([PLAYER_SVG, PLAYER_2_SVG, CROSS_SVG])
            .collect();
        for source in sources {
            for frame in 0..TRACK_FRAMES {
                let distance = frame as f32 * track_period() / TRACK_FRAMES as f32;
                let svg = track_svg(source, distance);
                for path in svg.split("<path").skip(1) {
                    let Some(offset) = path.split("stroke-dashoffset=\"").nth(1) else {
                        continue;
                    };
                    let offset: f32 = offset.split('"').next().unwrap().parse().unwrap();
                    let numbers: Vec<f32> = path
                        .split(" d=\"")
                        .nth(1)
                        .unwrap()
                        .split('"')
                        .next()
                        .unwrap()
                        .replace(['M', 'L'], " ")
                        .split_whitespace()
                        .map(|number| number.parse().unwrap())
                        .collect();
                    let length = Vec2::new(numbers[0], numbers[1])
                        .distance(Vec2::new(numbers[2], numbers[3]));
                    assert!(shows_a_dash(offset, length), "{offset} {length}");
                }
            }
        }
    }

    #[test]
    fn track_dashes_are_long_and_move_smoothly() {
        assert_eq!(TRACK_DASH, 6.0);
        // A frame for every 0.25 pixel that the track moves
        assert_eq!(track_period() / TRACK_FRAMES as f32, 0.25);
    }

    #[test]
    fn track_frames_repeat() {
        assert_eq!(track_frame(0.0), 0);
        assert_eq!(track_frame(track_period() / 2.0), TRACK_FRAMES / 2);
        assert_eq!(track_frame(track_period()), 0);
        assert_eq!(
            track_frame(-track_period() / TRACK_FRAMES as f32),
            TRACK_FRAMES - 1
        );
    }

    #[test]
    fn all_track_frames_are_loaded() {
        let app = test_app();
        let assets = app.world().resource::<GameAssets>();
        assert_eq!(assets.player_frames.len(), TRACK_FRAMES);
        let images = app.world().resource::<Assets<Image>>();
        assert_eq!(
            images.get(&assets.player_frames[0]).unwrap().width(),
            16 * PLAYER_SVG_SCALE as u32
        );
    }

    #[test]
    fn all_cross_frames_are_loaded() {
        let app = test_app();
        let assets = app.world().resource::<GameAssets>();
        assert_eq!(assets.cross_frames.len(), TRACK_FRAMES);
        assert_ne!(assets.cross_frames[0], assets.player_frames[0]);
    }

    #[test]
    fn every_file_that_is_loaded_exists() {
        let code = std::fs::read_to_string("src/assets.rs").unwrap();
        for part in code.split("asset_server.load(\"").skip(1) {
            let path = part.split('"').next().unwrap();
            assert!(
                std::path::Path::new(&format!("assets/{path}")).exists(),
                "{path}"
            );
        }
    }

    #[test]
    fn sound_files_exist() {
        for path in [
            "music/death.ogg",
            "sounds/hit.ogg",
            "sounds/grow.ogg",
            "sounds/stomp.ogg",
            "sounds/extra_life.ogg",
            "music/game_over.ogg",
            "music/level_cleared.ogg",
            "music/game_won.ogg",
        ] {
            assert!(std::path::Path::new("assets").join(path).exists(), "{path}");
        }
    }

    /// Helps to test R15.4: Every level ends with a vertical wall of white finish blocks, at the right
    #[test]
    fn finish_blocks_are_white() {
        let svg = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let strokes = attribute_values(&tile_group(&svg, "finish"), "stroke");
        assert!(
            strokes.iter().all(|color| brightness(color) > 2.4),
            "{strokes:?}"
        );
    }

    /// Tests R2.5: There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens)
    #[test]
    fn player_2_drabk_is_green_and_player_1_yendred_is_red() {
        let colors = |path: &str| -> Vec<Srgba> {
            let svg = std::fs::read_to_string(path).unwrap();
            attribute_values(&svg, "stroke")
                .iter()
                .map(|color| Srgba::hex(color).unwrap())
                .collect()
        };
        for color in colors("assets/sprites/player_1.svg") {
            assert!(color.red > color.green && color.red > color.blue);
        }
        for color in colors("assets/sprites/player_2.svg") {
            assert!(color.green > color.red && color.green > color.blue);
        }
    }

    /// The enemies
    const ENEMIES: [&str; 1] = ["plant_enemy"];

    /// The colors of an outline, flattest line first
    fn colors_by_steepness(name: &str) -> Vec<Srgba> {
        let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
        let mut segments = crate::outline::outline_segments(&svg);
        segments.sort_by(|a, b| a.steepness().total_cmp(&b.steepness()));
        segments
            .iter()
            .map(|segment| segment.color.to_srgba())
            .collect()
    }

    /// Tests R8.4: The players and the items (the cross, the fire flower, the star and the extra life)
    #[test]
    fn players_and_items_are_outlines_at_any_angle_darker_when_steeper() {
        for name in ["player_1", "player_2", "cross", "extra_life"] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            let segments = crate::outline::outline_segments(&svg);
            assert!(segments.len() > 4, "{name}");
            for (previous, segment) in segments.iter().zip(segments.iter().cycle().skip(1)) {
                assert!(previous.end.distance(segment.start) < 0.001, "{name}");
            }
            assert!(
                segments
                    .iter()
                    .any(|segment| segment.steepness() > 0.1 && segment.steepness() < 0.9),
                "{name}"
            );
            let shade = |segment: &crate::outline::Segment| {
                let color = segment.color.to_srgba();
                color.red + color.green + color.blue
            };
            for a in &segments {
                for b in &segments {
                    if a.steepness() > b.steepness() + 0.01 {
                        assert!(shade(a) <= shade(b) + 0.001, "{name}");
                    }
                }
            }
        }
        // Yendred is in reds, Drabk in greens, the cross is red, the extra life green
        for name in ["player_1", "cross"] {
            for color in colors_by_steepness(name) {
                assert!(color.red > color.green && color.red > color.blue, "{name}");
            }
        }
        for name in ["player_2", "extra_life"] {
            for color in colors_by_steepness(name) {
                assert!(
                    color.green > color.red && color.green > color.blue,
                    "{name}"
                );
            }
        }
    }

    /// The dash offsets of the dashed lines of an image, by their path data
    fn dash_offsets(svg: &str) -> std::collections::HashMap<String, f32> {
        svg.split("<path")
            .skip(1)
            .filter_map(|path| {
                let offset = path
                    .split("stroke-dashoffset=\"")
                    .nth(1)?
                    .split('"')
                    .next()?;
                let data = path.split(" d=\"").nth(1)?.split('"').next()?;
                Some((data.to_string(), offset.parse().unwrap()))
            })
            .collect()
    }

    /// Moving clockwise lowers the offset of every dashed line that is still drawn,
    /// within one period
    fn assert_moved_along(svg: &str, distance: f32) {
        let before = dash_offsets(svg);
        let after = dash_offsets(&track_svg(svg, distance));
        assert!(!after.is_empty());
        for (data, after) in after {
            let before = before[&data];
            assert!(((before - distance).rem_euclid(track_period()) - after).abs() < 0.001);
        }
    }

    /// Tests R11.3: The cross is the outline of a cross:
    /// a vertical and a horizontal bar that cross in the middle
    #[test]
    fn the_cross_is_two_bars_that_cross_in_the_middle() {
        let svg = std::fs::read_to_string("assets/sprites/cross.svg").unwrap();
        let points: Vec<Vec2> = crate::outline::outline_segments(&svg)
            .iter()
            .map(|segment| segment.start)
            .collect();
        let width = |low: f32, high: f32| {
            let xs: Vec<f32> = points
                .iter()
                .filter(|point| (low..=high).contains(&point.y))
                .map(|point| point.x)
                .collect();
            xs.iter().copied().fold(f32::MIN, f32::max)
                - xs.iter().copied().fold(f32::MAX, f32::min)
        };
        // The horizontal bar, in the middle, is much wider than the vertical bar,
        // at the top and at the bottom
        assert!(width(-0.15, 0.15) > 2.5 * width(0.3, 0.5));
        assert!(width(-0.15, 0.15) > 2.5 * width(-0.5, -0.3));
        // It is as big as a block
        assert!(width(-0.15, 0.15) > 0.8);
    }

    /// Helps to test R9.5: The outline of the player looks like the continuous track of a tank
    #[test]
    fn the_players_and_the_cross_have_a_moving_outline() {
        for name in ["player_1", "player_2", "cross"] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            let offsets = attribute_values(&svg, "stroke-dashoffset");
            assert_eq!(
                offsets.len(),
                crate::outline::outline_segments(&svg).len(),
                "{name}"
            );
            assert!(svg.contains("stroke-width=\"0.75\""), "{name}");
        }
        // Moving clockwise lowers every offset, which stays within one period
        let player = std::fs::read_to_string("assets/sprites/player_1.svg").unwrap();
        assert_moved_along(&player, 0.5);
    }

    /// Tests R12.1: Every enemy is an outline of lines at any angle and curves.
    #[test]
    fn enemies_are_outlines_of_lines_at_any_angle() {
        for name in ENEMIES {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            let segments = crate::outline::outline_segments(&svg);
            assert!(segments.len() > 4, "{name}");
            // One outline: every line starts where the previous one ends
            for (previous, segment) in segments.iter().zip(segments.iter().cycle().skip(1)) {
                assert!(previous.end.distance(segment.start) < 0.001, "{name}");
            }
            // Lines at any angle, not only horizontal and vertical
            assert!(
                segments
                    .iter()
                    .any(|segment| segment.steepness() > 0.1 && segment.steepness() < 0.9),
                "{name}"
            );
        }
    }

    /// Helps to test R12.3: The outline of an enemy that walks (not one that flies, floats or swims)
    #[test]
    fn walking_enemies_have_a_moving_outline_that_moves_like_the_track_of_the_player() {
        for name in [
            "harmless_walker",
            "forward_walker",
            "horizontal_walker",
            "upwards_walker",
            "aggressive_walker",
        ] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            let offsets = attribute_values(&svg, "stroke-dashoffset");
            assert_eq!(
                offsets.len(),
                crate::outline::outline_segments(&svg).len(),
                "{name}"
            );
            // Moving the track moves every dash along the outline
            assert_moved_along(&svg, 1.0);
        }
        // Enemies that fly, float or swim do not have a moving outline
        for name in [
            "harmless_floater",
            "forward_floater",
            "downward_floater",
            "upwards_floater",
            "aggressive_floater",
            "harmless_bouncer",
            "forward_bouncer",
            "downward_bouncer",
            "upwards_bouncer",
            "aggressive_bouncer",
            "plant_enemy",
        ] {
            let svg = std::fs::read_to_string(format!("assets/sprites/{name}.svg")).unwrap();
            assert!(!svg.contains("stroke-dashoffset"), "{name}");
        }
    }

    /// The ids of the tiles of a tileset, in order
    fn tile_ids(svg: &str) -> Vec<String> {
        attribute_values(svg, "id")
    }

    /// The tiles of the tileset are in the same order as in `Tile::ALL`,
    /// so that every tile is drawn with its own image
    /// Helps to test R15.13: In level design, with Tiled, the tiles show what they will be in the game
    #[test]
    fn the_tileset_has_the_tiles_in_the_order_of_the_game() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let ids: Vec<String> = tile_ids(&tileset)
            .into_iter()
            .filter(|id| !id.starts_with("ground_edges_") && !id.starts_with("brick_edges_"))
            .collect();
        assert_eq!(ids.len(), Tile::ALL.len() - 1);
        // Some tiles have a name that differs from their id, such as 'crate' for 'question'
        for tile in &Tile::ALL[1..] {
            if let Some(index) = ids.iter().position(|id| id == tile.name()) {
                assert_eq!(Some(index), tile.atlas_index(), "{tile:?}");
            }
        }
    }

    /// Tests R15.13: In level design, with Tiled, the tiles show what they will be in the game:
    /// blocks and pipes are filled in, and the kinds of crates look different
    /// Tests R15.13.1: In level design, enemies are fully filled in, in their own color
    /// Tests R15.13.2: The tileset for level design is
    /// [`tileset_design.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/tileset_design.svg);
    /// the game itself only uses outlines
    #[test]
    fn the_tileset_for_level_design_has_the_same_tiles_with_information_inside() {
        let tileset = std::fs::read_to_string("assets/levels/tileset.svg").unwrap();
        let design = std::fs::read_to_string("assets/levels/tileset_design.svg").unwrap();
        // The game has kinds of ground blocks too, after the tiles
        let game_tiles: Vec<String> = tile_ids(&tileset)
            .into_iter()
            .filter(|id| !id.starts_with("ground_edges_") && !id.starts_with("brick_edges_"))
            .collect();
        assert_eq!(tile_ids(&design), game_tiles);
        // Blocks are filled in
        assert!(tile_group(&design, "ground").contains("fill-opacity"));
        assert!(!tile_group(&tileset, "ground").contains("fill-opacity"));
        // The kinds of crates look different
        let mut letters = std::collections::HashSet::new();
        for id in ["question", "power_up_block", "extra_life_block"] {
            let group = tile_group(&design, id);
            let letter = group
                .split("<text")
                .nth(1)
                .unwrap()
                .split('>')
                .nth(1)
                .unwrap();
            letters.insert(letter.split('<').next().unwrap().to_string());
        }
        assert_eq!(letters.len(), 3);
        // Enemies are fully filled in, in their own color
        for id in [
            "harmless_walker",
            "forward_walker",
            "horizontal_walker",
            "upwards_walker",
            "aggressive_walker",
            "harmless_floater",
            "forward_floater",
            "downward_floater",
            "upwards_floater",
            "aggressive_floater",
            "harmless_bouncer",
            "forward_bouncer",
            "downward_bouncer",
            "upwards_bouncer",
            "aggressive_bouncer",
        ] {
            let group = tile_group(&design, id);
            let color = attribute_values(&group, "stroke")[0].clone();
            assert!(group.contains(&format!("fill=\"{color}\"")), "{id}");
            assert!(
                !tile_group(&tileset, id).contains(&format!("fill=\"{color}\"")),
                "{id}"
            );
        }
    }

    /// Tests R10.3.2: The sprite of quicksand reflects quicksand in a 2D world: only its top line
    /// is visible. The top line is not perfectly straight, but has a subtle wobble,
    /// due to the nature of quicksand
    #[test]
    fn only_the_wobbly_top_line_of_quicksand_is_visible() {
        // The sprite is one line, at its top, that wobbles: it is drawn with curves
        let tileset = include_str!("../assets/levels/tileset.svg");
        let index = Tile::Quicksand.atlas_index().unwrap();
        let group = tileset
            .split("<g ")
            .nth(index + 1)
            .unwrap()
            .split("</g>")
            .next()
            .unwrap();
        assert_eq!(group.matches("<path").count(), 1, "{group}");
        assert!(group.contains(" Q"), "{group}");
        // In a patch of quicksand of two blocks deep, only the top block shows its line
        let mut level = Level::new(1, 3);
        level.set_tile(0, 1, Tile::Quicksand);
        level.set_tile(0, 2, Tile::Quicksand);
        assert_eq!(visibility_at(&level, 0, 1), Visibility::Inherited);
        assert_eq!(visibility_at(&level, 0, 2), Visibility::Hidden);
    }
}
