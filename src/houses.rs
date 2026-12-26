//! The keys of the houses and the houses below ground.
//!
//! A player finds keys in crates in the ground. With one key, the 2D view shows the houses
//! below the closed doors. With three keys, the player can enter a house,
//! by standing on its door and pressing Down. The door opens, and a straight flight of stairs,
//! with headroom, goes down to the left, into the house. A house has floors, joined by swing
//! stairs, that are swung up against the ceiling when not in use.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_small.svg" alt="house_small" height="112">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_family.svg" alt="house_family" height="112">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_city.svg" alt="house_city" height="160">

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::controls::{Action, KeyBindings};
use crate::game::{CurrentLevel, Death, LevelCleared, LevelNumber, PLAYER_SIZE, Player};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{Body, tile_center};
use crate::players::Players;
use bevy::prelude::*;
use std::collections::HashSet;

/// The number of keys needed to enter a house
pub const KEYS_TO_ENTER: usize = 3;
/// How fast a player walks on the stairs and in a house, in pixels per second
const HOUSE_WALK_SPEED: f32 = 100.0;
/// How long a player stays in a house, in seconds
pub const HOUSE_SECONDS: f32 = 6.0;
/// How long the character says something about its keys, in seconds
const TALK_SECONDS: f32 = 4.0;
/// The stories told in houses, as keys of `assets/locales/<language>/houses.ftl`
pub const STORIES: [&str; 8] = [
    "house-story-1",
    "house-story-2",
    "house-story-3",
    "house-story-4",
    "house-story-5",
    "house-story-6",
    "house-story-7",
    "house-story-8",
];

/// The sizes of the houses
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseKind {
    Small,
    Family,
    City,
}

impl HouseKind {
    /// All kinds, from small to big
    pub const ALL: [HouseKind; 3] = [HouseKind::Small, HouseKind::Family, HouseKind::City];

    /// The name of its sprite
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            HouseKind::Small => "house_small",
            HouseKind::Family => "house_family",
            HouseKind::City => "house_city",
        }
    }

    /// The number of floors
    #[must_use]
    pub fn floors(self) -> usize {
        match self {
            HouseKind::Small | HouseKind::Family => 2,
            HouseKind::City => 3,
        }
    }

    /// The height in blocks: headroom above the top floor, and 3 blocks per floor
    #[must_use]
    pub fn height(self) -> usize {
        1 + FLOOR_HEIGHT * self.floors()
    }

    /// The width in blocks
    #[must_use]
    pub fn width(self) -> usize {
        match self {
            HouseKind::Small => 4,
            HouseKind::Family => 7,
            HouseKind::City => 11,
        }
    }
}

/// The height of a floor of a house, in blocks
const FLOOR_HEIGHT: usize = 3;
/// Where the swing stairs between floors start and end, in pixels from the left wall
const STAIR_ENDS: [f32; 2] = [8.0, 8.0 + FLOOR_HEIGHT as f32 * TILE_SIZE];

/// The levels in which there is a city
const CITY_LEVELS: [usize; 4] = [1, 4, 8, 9];

/// Is there a city in a level?
#[must_use]
pub fn is_city(level_number: usize) -> bool {
    CITY_LEVELS.contains(&level_number)
}

/// How many blocks a house can lie deeper than directly below its door
const MAX_DEPTH: usize = 8;

/// A house below ground
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct House {
    pub kind: HouseKind,
    /// The column and row of the stairs of its closed door
    pub column: usize,
    pub row: usize,
    /// How many blocks of extra stairs there are between the door and the house
    pub depth: usize,
}

impl House {
    /// The number of flights of its stairs: one per block, from the surface to its top floor
    fn flights(self) -> usize {
        self.depth + 5
    }

    /// The column of the left wall of its room. The house lies to the left of its door,
    /// where the straight flight of stairs arrives. None at the left edge of the level
    fn left(self) -> Option<usize> {
        self.column.checked_sub(self.depth + self.kind.width())
    }

    /// The swing stairs down from a floor, counted from 0 at the top: where they start
    /// and end, from the left wall and the top floor. They go down to the right and left in turn
    fn floor_stair(floor: usize) -> (Vec2, Vec2) {
        let [a, b] = STAIR_ENDS;
        let (from, to) = if floor.is_multiple_of(2) {
            (a, b)
        } else {
            (b, a)
        };
        let drop = |floors: usize| -((floors * FLOOR_HEIGHT) as f32 * TILE_SIZE);
        (Vec2::new(from, drop(floor)), Vec2::new(to, drop(floor + 1)))
    }

    /// Where a player walks into the house: the places of the center of its body.
    /// From the door, straight down the stairs, then down the swing stairs,
    /// to the middle of the lowest floor
    fn way_in(self, level: &Level, start: Vec2) -> Vec<Vec2> {
        let door = tile_center(level, self.column, self.row);
        let surface = door.y + TILE_SIZE / 2.0;
        let feet = Vec2::new(0.0, PLAYER_SIZE.y / 2.0);
        // The stairs start at the right side of the door, and go down to the left
        let top = Vec2::new(door.x + 1.5 * TILE_SIZE, surface);
        let drop = self.flights() as f32 * TILE_SIZE;
        let foot = top - Vec2::splat(drop);
        let left = door.x - TILE_SIZE / 2.0 - (self.depth + self.kind.width()) as f32 * TILE_SIZE;
        let top_floor = Vec2::new(left, foot.y);
        let mut path = vec![start, top + feet, foot + feet];
        for floor in 0..self.kind.floors() - 1 {
            let (from, to) = Self::floor_stair(floor);
            path.extend([top_floor + from + feet, top_floor + to + feet]);
        }
        let width = self.kind.width() as f32 * TILE_SIZE;
        let below = ((self.kind.floors() - 1) * FLOOR_HEIGHT) as f32 * TILE_SIZE;
        path.push(top_floor + Vec2::new(width / 2.0, -below) + feet);
        path
    }

    /// The blocks that the house takes up: its rooms, and the way down to it,
    /// with the stairs and the headroom above them. None at the left edge of the level
    fn blocks(self) -> Option<HashSet<(usize, usize)>> {
        let left = self.left()?;
        let ceiling = self.row + self.depth + 1;
        let mut blocks: HashSet<(usize, usize)> = (left..left + self.kind.width())
            .flat_map(|column| {
                (ceiling..ceiling + self.kind.height()).map(move |row| (column, row))
            })
            .collect();
        for step in 0..self.depth + 2 {
            let column = self.column - step;
            blocks.extend([column + 1, column, column - 1].map(|column| (column, self.row + step)));
        }
        Some(blocks)
    }

    /// Is there only ground where the house is, and no other house?
    /// Below the level is ground too
    fn fits(self, level: &Level, taken: &HashSet<(usize, usize)>) -> bool {
        let (Some(left), Some(blocks)) = (self.left(), self.blocks()) else {
            return false;
        };
        let below_level = |row: usize| row >= level.height();
        let in_ground = blocks.into_iter().all(|(column, row)| {
            // Its own door is where the stairs start
            let own_door = row == self.row && (column == self.column || column == self.column + 1);
            column < level.width()
                && !taken.contains(&(column, row))
                && (own_door
                    || below_level(row)
                    || matches!(
                        level.tile(column as i32, row as i32),
                        Tile::Ground | Tile::Brick
                    ))
        });
        // Above its roof is ground, and no plant, that goes down into the block below it
        let top = self.row + self.depth;
        let covered = (left..left + self.kind.width()).all(|column| {
            let tile = level.tile(column as i32, top as i32);
            below_level(top) || (tile.is_solid() && tile != Tile::PlantEnemy)
        });
        in_ground && covered
    }
}

/// The houses of a level, below its closed doors. The houses take turns in size,
/// but never overlap with each other or anything else below ground:
/// a house that would, lies deeper or is smaller
#[must_use]
pub fn houses_in(level: &Level, city: bool) -> Vec<House> {
    // A city house is only built in a city
    let sizes: &[HouseKind] = if city {
        &HouseKind::ALL
    } else {
        &[HouseKind::Small, HouseKind::Family]
    };
    let mut doors = level.find(Tile::ClosedDoorStairs);
    doors.sort_unstable();
    let mut taken = HashSet::new();
    let mut houses = vec![];
    for (index, &(column, row)) in doors.iter().enumerate() {
        let wanted = &sizes[..=index % sizes.len()];
        // A house of the wanted size lies deeper, before it gets smaller
        let house = wanted
            .iter()
            .rev()
            .flat_map(|&kind| {
                (0..=MAX_DEPTH).map(move |depth| House {
                    kind,
                    column,
                    row,
                    depth,
                })
            })
            .find(|house| house.fits(level, &taken));
        if let Some(house) = house {
            taken.extend(house.blocks().into_iter().flatten());
            houses.push(house);
        }
    }
    houses
}

/// Marks the sound of a key turning in a lock, played when the player finds a key
#[derive(Component)]
pub struct KeySound;

/// The outline of a house below ground
#[derive(Component)]
pub struct HouseOutline;

/// A flight of the stairs of a house
#[derive(Component)]
pub struct HouseStairs;

/// A part of the swing stairs between two floors
#[derive(Component)]
pub struct FloorStair;

/// A part of a stair inside a house, that swings: shown either down or swung up
#[derive(Component)]
pub struct SwingStair {
    /// The column and row of the door of its house
    door: (usize, usize),
    /// Is this how it looks when swung up, against the ceiling?
    up: bool,
}

/// The player is on its way into, in, or out of a house: the game waits
#[derive(Resource, Debug)]
pub struct InHouse {
    /// Where the player walks: from the door, down the stairs, into the house
    path: Vec<Vec2>,
    /// The place in the path that the player walks to
    next: usize,
    /// How long the player still stays inside
    stay: Timer,
    /// Is the player on its way out?
    leaving: bool,
    /// The column and row of the stairs of the door
    door: usize,
    row: usize,
}

/// What the character says about keys and houses
#[derive(Component)]
pub struct HouseTalk(pub Timer);

/// Spawn the outlines of the houses, which are only shown when the player has a key
pub fn spawn_houses(
    commands: &mut Commands,
    assets: &GameAssets,
    level: &Level,
    city: bool,
    parent: Entity,
) {
    for house in houses_in(level, city) {
        let door = tile_center(level, house.column, house.row);
        let surface = door.y + TILE_SIZE / 2.0;
        let size = Vec2::new(house.kind.width() as f32, house.kind.height() as f32) * TILE_SIZE;
        let left = door.x - TILE_SIZE / 2.0 - (house.depth + house.kind.width()) as f32 * TILE_SIZE;
        let top = surface - (house.depth + 1) as f32 * TILE_SIZE;
        let room = Vec2::new(left + size.x / 2.0, top - size.y / 2.0);
        let outline = |image: Handle<Image>, center: Vec2, size: Vec2, flip_x: bool| {
            (
                ChildOf(parent),
                HouseOutline,
                Sprite {
                    custom_size: Some(size),
                    flip_x,
                    ..Sprite::from_image(image)
                },
                Visibility::Hidden,
                Transform::from_translation(center.extend(-0.5)),
            )
        };
        let image = assets.houses[house.kind as usize].clone();
        commands.spawn((outline(image, room, size, false), house));
        // A block of stairs, that starts in the column `x` and ends one block down
        let step = |x: f32, y: f32, leftward: bool| {
            let center = Vec2::new(x, y - TILE_SIZE / 2.0);
            let size = Vec2::splat(TILE_SIZE);
            outline(assets.house_stairs.clone(), center, size, leftward)
        };
        let of = |up| SwingStair {
            door: (house.column, house.row),
            up,
        };
        // How a block of swing stairs looks swung up: flat, under the ceiling
        let swung_up = |x: f32, ceiling: f32| {
            let size = Vec2::new(TILE_SIZE, TILE_SIZE / 4.0);
            let center = Vec2::new(x, ceiling - size.y / 2.0);
            (
                outline(assets.house_stairs.clone(), center, size, true),
                of(true),
            )
        };
        let row_top = |row: usize| surface - row as f32 * TILE_SIZE;
        // One straight flight, from the door down to the top floor.
        // Its part inside the house swings
        for row in 0..house.flights() {
            let x = door.x + (1.0 - row as f32) * TILE_SIZE;
            let flight = (step(x, row_top(row), true), HouseStairs);
            if row < house.depth + 2 {
                commands.spawn(flight);
            } else {
                commands.spawn((flight, of(false)));
                commands.spawn(swung_up(x, row_top(house.depth + 2)));
            }
        }
        // The ceiling above the stairs: 2 blocks of headroom, down to the room
        for row in 0..house.depth + 2 {
            let x = door.x - (1.0 + row as f32) * TILE_SIZE;
            commands.spawn(step(x, row_top(row), true));
        }
        // The swing stairs between the floors
        let top_floor = Vec2::new(left, row_top(house.flights()));
        for floor in 0..house.kind.floors() - 1 {
            let (from, to) = House::floor_stair(floor);
            let start = top_floor + from;
            let direction = (to.x - from.x).signum();
            for block in 0..FLOOR_HEIGHT {
                let x = start.x + direction * (block as f32 + 0.5) * TILE_SIZE;
                let y = start.y - block as f32 * TILE_SIZE;
                let down = (step(x, y, direction < 0.0), HouseStairs, of(false));
                commands.spawn((down, FloorStair));
                commands.spawn((swung_up(x, start.y), FloorStair));
            }
        }
    }
}

/// Keys and houses
pub struct HousesPlugin;

impl Plugin for HousesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (show_houses, walk_in_house, open_door, end_talk),
                enter_house
                    .run_if(not(resource_exists::<InHouse>))
                    .run_if(not(resource_exists::<Death>))
                    .run_if(not(resource_exists::<LevelCleared>)),
            )
                .run_if(in_state(AppState::Playing))
                .run_if(resource_exists::<CurrentLevel>),
        );
    }
}

/// The houses are shown (in the 2D view) when the player has a key.
/// The swing stairs of a house are down while the player walks in or out of it,
/// else they are swung up
fn show_houses(
    players: Res<Players>,
    house: Option<Res<InHouse>>,
    mut houses: Query<(&mut Visibility, Option<&SwingStair>), With<HouseOutline>>,
) {
    let found = !players.keys[players.current].is_empty();
    let walking = house
        .filter(|house| house.leaving || house.next < house.path.len())
        .map(|house| (house.door, house.row));
    for (mut visibility, stair) in &mut houses {
        let shown = found && stair.is_none_or(|stair| stair.up != (walking == Some(stair.door)));
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Say something, in a text balloon
pub fn say(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    language: crate::locale::Language,
    key: &str,
    seconds: f32,
) {
    let text = crate::locale::text(language, key, &[]);
    let balloon = crate::tutorial::spawn_text_balloon_in(
        commands,
        images,
        vec![crate::key_text::Part::Text(text.clone())],
        &text,
        AppState::Playing,
        Node {
            bottom: percent(crate::tutorial::TEXT_BALLOON_BOTTOM),
            ..default()
        },
    );
    commands
        .entity(balloon)
        .insert(HouseTalk(Timer::from_seconds(seconds, TimerMode::Once)));
}

/// What the character says about keys and houses goes away after a while
fn end_talk(mut commands: Commands, time: Res<Time>, mut talks: Query<(Entity, &mut HouseTalk)>) {
    for (entity, mut talk) in &mut talks {
        if talk.0.tick(time.delta()).is_finished() {
            commands.entity(entity).try_despawn();
        }
    }
}

/// A player that stands on a closed door and presses Down walks into the house below it,
/// with three keys
fn enter_house(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    language: Res<crate::locale::Language>,
    level: Res<CurrentLevel>,
    all_players: Res<Players>,
    houses: Query<&House>,
    mut players: Query<(&mut Body, &Player)>,
) {
    if !keys.just_pressed(bindings.key(Action::Down)) {
        return;
    }
    for (mut body, player) in &mut players {
        if !player.on_ground {
            continue;
        }
        let column = (body.position.x / TILE_SIZE).floor() as i32;
        let world_row = ((body.position.y - body.size.y / 2.0 - 0.5) / TILE_SIZE).floor() as i32;
        let row = level.0.height() as i32 - 1 - world_row;
        let door = match level.0.tile(column, row) {
            Tile::ClosedDoorStairs => column as usize,
            Tile::ClosedDoor => column as usize - 1,
            _ => continue,
        };
        let found = all_players.keys[all_players.current].len();
        if found == 0 {
            continue;
        }
        if found < KEYS_TO_ENTER {
            say(
                &mut commands,
                &mut images,
                *language,
                "house-locked",
                TALK_SECONDS,
            );
            continue;
        }
        // The house below this door, if any
        for house in houses
            .iter()
            .filter(|house| (house.column, house.row) == (door, row as usize))
            .take(1)
        {
            body.velocity = Vec2::ZERO;
            commands.insert_resource(InHouse {
                path: house.way_in(&level.0, body.position),
                next: 1,
                stay: Timer::from_seconds(HOUSE_SECONDS, TimerMode::Once),
                leaving: false,
                door,
                row: row as usize,
            });
        }
    }
}

/// The player walks down the stairs into the house. Once inside, it gets its reward:
/// the first house of a level gives an extra life, others tell a story.
/// After a while, it walks back up to its door
fn walk_in_house(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    time: Res<Time>,
    language: Res<crate::locale::Language>,
    number: Res<LevelNumber>,
    mut all_players: ResMut<Players>,
    house: Option<ResMut<InHouse>>,
    mut players: Query<&mut Body, With<Player>>,
) {
    let Some(mut house) = house else {
        return;
    };
    for mut body in &mut players {
        if let Some(&goal) = house.path.get(house.next) {
            body.position = body
                .position
                .move_towards(goal, HOUSE_WALK_SPEED * time.delta_secs());
            body.velocity = Vec2::ZERO;
            if body.position != goal {
                continue;
            }
            if !house.leaving {
                house.next += 1;
                if house.next == house.path.len() {
                    let reward = reward(&mut all_players, number.0, house.door);
                    say(&mut commands, &mut images, *language, reward, HOUSE_SECONDS);
                }
            } else if house.next == 0 {
                commands.remove_resource::<InHouse>();
            } else {
                house.next -= 1;
            }
        } else if house.stay.tick(time.delta()).is_finished() {
            house.leaving = true;
            house.next = house.path.len() - 1;
        }
    }
}

/// The door is open, both halves of it, while a player goes through it or is in its house
fn open_door(
    house: Option<Res<InHouse>>,
    mut tiles: Query<(&crate::assets::TileCell, &mut Visibility), Without<HouseOutline>>,
    mut open: Local<Option<(usize, usize)>>,
) {
    let wanted = house.map(|house| (house.door, house.row));
    if wanted == *open {
        return;
    }
    for (cell, mut visibility) in &mut tiles {
        let of = |(door, row): (usize, usize)| {
            cell.row == row && (cell.column == door || cell.column == door + 1)
        };
        if wanted.is_some_and(of) {
            *visibility = Visibility::Hidden;
        } else if open.is_some_and(of) {
            *visibility = Visibility::Inherited;
        }
    }
    *open = wanted;
}

/// What a player finds in a house, as a key of `assets/locales/<language>/houses.ftl`
fn reward(players: &mut Players, level_number: usize, door: usize) -> &'static str {
    let current = players.current;
    let first_in_level = !players.houses[current]
        .iter()
        .any(|&(level, _)| level == level_number);
    // A house gives its reward once
    let new = players.houses[current].insert((level_number, door));
    if new && first_in_level {
        players.lives[current] += 1;
        "house-life"
    } else {
        STORIES[players.houses[current].len() % STORIES.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests_support::{flat_level, set_player};
    use crate::game::{LevelPath, PLAYER_SIZE, RegularView};
    use crate::level::level_path;
    use crate::test_utils::*;

    /// A flat level with a closed door at columns 10 and 11, and a key crate at column 5
    fn play(keys: usize) -> App {
        let mut app = test_app();
        let path = temp_level_path(&format!("houses_{keys}_{:?}", std::thread::current().id()));
        let mut level = flat_level();
        level.set_tile(10, 13, Tile::ClosedDoorStairs);
        level.set_tile(11, 13, Tile::ClosedDoor);
        level.set_tile(5, 13, Tile::KeyBlockUp);
        level.save(&path).unwrap();
        app.insert_resource(LevelPath(path));
        go_to(&mut app, AppState::Playing);
        app.update();
        app.world_mut().resource_mut::<Players>().keys[0] = (100..100 + keys).collect();
        app
    }

    /// Stand on a column and press Down
    fn press_down_at(app: &mut App, column: usize) {
        let x = (column as f32 + 0.5) * TILE_SIZE;
        // The ground is the two lowest rows
        let position = Vec2::new(x, 2.0 * TILE_SIZE + PLAYER_SIZE.y / 2.0);
        set_player(app, position, Vec2::ZERO);
        app.update();
        app.update();
        hold(app, KeyCode::ArrowDown);
        app.update();
        release(app, KeyCode::ArrowDown);
        app.update();
    }

    fn players(app: &App) -> &Players {
        app.world().resource::<Players>()
    }

    fn inside(app: &App) -> bool {
        app.world().contains_resource::<InHouse>()
    }

    /// Wait until the player is out of the house
    fn leave(app: &mut App) {
        for _ in 0..1500 {
            app.update();
        }
        assert!(!inside(app));
    }

    /// Tests R10.10: Levels 1, 4 and 7 each have one key of a house, in a crate in the ground.
    /// Other levels have none
    #[test]
    fn levels_1_4_and_7_have_a_key() {
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            let expected = usize::from([1, 4, 7].contains(&number));
            assert_eq!(
                level.find(Tile::KeyBlockUp).len(),
                expected,
                "level {number}"
            );
        }
    }

    /// Tests R10.11: A player that opens a key crate gets its key, and keeps it when dying.
    /// Each level gives a player only one key
    #[test]
    fn a_key_is_found_once_per_level_and_kept() {
        let mut app = play(0);
        press_down_at(&mut app, 5);
        assert_eq!(players(&app).keys[0].len(), 1);
        assert_eq!(players(&app).keys[1].len(), 0);
        let mut all = players(&app).clone();
        all.die();
        assert_eq!(all.keys[0].len(), 1);
        // The same level, again
        app.world_mut()
            .resource_mut::<CurrentLevel>()
            .0
            .set_tile(5, 13, Tile::KeyBlockUp);
        press_down_at(&mut app, 5);
        assert_eq!(players(&app).keys[0].len(), 1);
        // The second and third key
        for keys in [1, 2] {
            let mut app = play(keys);
            press_down_at(&mut app, 5);
            assert_eq!(players(&app).keys[0].len(), keys + 1);
        }
    }

    /// Tests R10.12: With a key, the 2D view shows the houses below the closed doors.
    /// Without a key, it does not
    #[test]
    fn houses_are_only_shown_with_a_key() {
        for (keys, wanted) in [(0, Visibility::Hidden), (1, Visibility::Inherited)] {
            let mut app = play(keys);
            app.update();
            // The house and its stairs
            assert_eq!(count::<House>(&mut app), 1);
            let mut query = app
                .world_mut()
                .query_filtered::<(&Visibility, &ChildOf), With<HouseOutline>>();
            let houses: Vec<_> = query
                .iter(app.world())
                .map(|(visibility, parent)| (*visibility, parent.parent()))
                .collect();
            // The room, 5 blocks of stairs and 2 of the ceiling above them, 3 of them
            // swung up, and the stairs between the 2 floors, both down and swung up
            assert_eq!(houses.len(), 1 + 5 + 2 + 3 + 6);
            // Of the swing stairs, only the swung up ones are shown
            let shown = houses.iter().filter(|house| house.0 == wanted).count();
            assert!(shown == houses.len() || wanted == Visibility::Inherited && shown == 11);
            // Part of the 2D view
            assert!(app.world().get::<RegularView>(houses[0].1).is_some());
        }
    }

    /// Tests R10.13: A house has at least two floors, each 3 blocks high: small and family houses
    /// have 2, city houses 3. Houses are 4, 7 or 11 blocks wide, and never overlap
    #[test]
    fn houses_come_in_three_sizes_that_do_not_overlap() {
        let mut sizes = std::collections::HashSet::new();
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            let houses = houses_in(&level, is_city(number));
            assert_eq!(houses.len(), level.find(Tile::ClosedDoor).len());
            sizes.extend(houses.iter().map(|house| house.kind.width()));
            let mut taken = HashSet::new();
            for house in houses {
                for block in house.blocks().unwrap() {
                    assert!(taken.insert(block), "level {number}");
                }
            }
        }
        assert_eq!(sizes, [4, 7, 11].into());
        assert_eq!(HouseKind::ALL.map(HouseKind::floors), [2, 2, 3]);
        for kind in HouseKind::ALL {
            let height = 16 * (1 + 3 * kind.floors());
            let path = format!("assets/sprites/{}.svg", kind.name());
            let svg = std::fs::read_to_string(path).unwrap();
            let width = kind.width() * 16;
            assert!(svg.contains(&format!(r#"width="{width}" height="{height}""#)));
        }
    }

    /// Tests R10.14: With 3 keys, a player enters a house by standing on its door
    /// and pressing Down. The game then shows the 2D view and waits. After 6 seconds,
    /// the player is out again. With fewer keys, the player cannot enter
    #[test]
    fn a_house_is_entered_with_3_keys() {
        for keys in [0, 2] {
            let mut app = play(keys);
            press_down_at(&mut app, 11);
            assert!(!inside(&app), "{keys} keys");
        }
        // Not while in the air
        let mut app = play(3);
        set_player(
            &mut app,
            Vec2::new(11.5 * TILE_SIZE, 6.0 * TILE_SIZE),
            Vec2::ZERO,
        );
        press(&mut app, KeyCode::ArrowDown);
        assert!(!inside(&app));
        for column in [10, 11] {
            let mut app = play(3);
            press_down_at(&mut app, column);
            assert!(inside(&app));
            let mut views = app
                .world_mut()
                .query_filtered::<&Visibility, With<RegularView>>();
            assert!(
                views
                    .iter(app.world())
                    .all(|view| *view == Visibility::Inherited)
            );
            leave(&mut app);
        }
    }

    /// Tests R10.15: The first house that a player enters in a level gives an extra life.
    /// Other houses, and a house entered before, tell a story about Arde
    #[test]
    fn a_house_gives_an_extra_life_or_a_story() {
        let mut app = play(3);
        let lives = players(&app).lives();
        press_down_at(&mut app, 11);
        leave(&mut app);
        assert_eq!(players(&app).lives(), lives + 1);
        press_down_at(&mut app, 11);
        walk_in(&mut app);
        assert_eq!(players(&app).lives(), lives + 1);
        let mut balloons = app.world_mut().query::<&crate::tutorial::TextBalloon>();
        let said: Vec<String> = balloons.iter(app.world()).map(|b| b.0.clone()).collect();
        let stories: Vec<String> = STORIES
            .iter()
            .map(|key| crate::locale::text(crate::locale::Language::English, key, &[]))
            .collect();
        assert!(said.iter().any(|text| stories.contains(text)), "{said:?}");
    }

    /// Tests R10.16: A house never overlaps with anything else below ground,
    /// such as quicksand, water, a pit or a plant: around its room is only ground.
    /// A house that would, is smaller or deeper, with a longer staircase
    #[test]
    fn a_house_never_overlaps_with_anything_below_ground() {
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            let houses = houses_in(&level, is_city(number));
            // Every door has a house
            assert_eq!(houses.len(), level.find(Tile::ClosedDoor).len());
            let mut taken = std::collections::HashSet::new();
            for house in houses {
                let left = house.column - house.depth - house.kind.width();
                let ceiling = house.row + house.depth + 1;
                let mut blocks: HashSet<(usize, usize)> = (left..left + house.kind.width())
                    .flat_map(|column| {
                        let rows = 1 + 3 * house.kind.floors();
                        (ceiling..ceiling + rows).map(move |row| (column, row))
                    })
                    .collect();
                // The way down: the stairs and the headroom above them
                for step in 0..house.depth + 2 {
                    for column in house.column - step - 1..=house.column - step + 1 {
                        blocks.insert((column, house.row + step));
                    }
                }
                for (column, row) in blocks {
                    let tile = level.tile(column as i32, row as i32);
                    let door = row == house.row
                        && matches!(tile, Tile::ClosedDoorStairs | Tile::ClosedDoor);
                    assert!(
                        door || row >= level.height() || matches!(tile, Tile::Ground | Tile::Brick),
                        "level {number}: {tile:?} at column {column}, row {row}"
                    );
                    assert!(taken.insert((column, row)), "level {number}");
                }
                // The ground goes on above the room: nothing is cut off at its roof
                for column in left..left + house.kind.width() {
                    let tile = level.tile(column as i32, ceiling as i32 - 1);
                    assert!(
                        ceiling > level.height()
                            || !matches!(
                                tile,
                                Tile::Empty | Tile::Water | Tile::Quicksand | Tile::PlantEnemy
                            ),
                        "level {number}: {tile:?} above column {column}"
                    );
                }
            }
        }
    }

    /// Tests R10.18: A city house, 11 blocks wide, is only below ground where there is a city:
    /// in the city levels, levels 1, 4, 8 and 9. Elsewhere, houses are small or family houses
    #[test]
    fn city_houses_are_only_in_cities() {
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            let houses = houses_in(&level, is_city(number));
            assert_eq!(houses.len(), level.find(Tile::ClosedDoor).len());
            let has_city_house = houses.iter().any(|house| house.kind == HouseKind::City);
            // Levels 1, 8 and 9 are the cities with doors
            assert_eq!(
                has_city_house,
                [1, 8, 9].contains(&number),
                "level {number}"
            );
        }
    }

    /// Tests R10.17: When a player finds a key, the sound of a key turning in a lock is played.
    /// A crate that gives no new key makes no such sound
    #[test]
    fn finding_a_key_sounds_like_a_key_turning_in_a_lock() {
        let mut app = play(0);
        press_down_at(&mut app, 5);
        assert_eq!(count::<KeySound>(&mut app), 1);
        assert!(std::path::Path::new("assets/sounds/key.ogg").exists());
        // The same level, again: the player already has this key
        let mut query = app.world_mut().query_filtered::<Entity, With<KeySound>>();
        let sound = query.single(app.world()).unwrap();
        app.world_mut().despawn(sound);
        app.world_mut()
            .resource_mut::<CurrentLevel>()
            .0
            .set_tile(5, 13, Tile::KeyBlockUp);
        press_down_at(&mut app, 5);
        assert_eq!(count::<KeySound>(&mut app), 0);
    }

    /// Where the player is
    fn player_position(app: &mut App) -> Vec2 {
        let mut query = app.world_mut().query_filtered::<&Body, With<Player>>();
        query.single(app.world()).unwrap().position
    }

    /// Wait until the player has walked into the house
    fn walk_in(app: &mut App) {
        for _ in 0..1000 {
            let house = app.world().resource::<InHouse>();
            if house.next == house.path.len() {
                return;
            }
            app.update();
        }
        panic!("The player never got inside");
    }

    fn balloons(app: &mut App) -> usize {
        count::<crate::tutorial::TextBalloon>(app)
    }

    /// Tests R10.19: A player that enters a house walks down its stairs to its lowest floor,
    /// and is inside the house, which is big enough for it. The extra life or the story only
    /// appear once the player is inside
    #[test]
    fn the_reward_appears_once_the_player_is_inside_the_house() {
        let mut app = play(3);
        let lives = players(&app).lives();
        let said = balloons(&mut app);
        press_down_at(&mut app, 11);
        // Where the player stood on the door
        let start = Vec2::new(11.5 * TILE_SIZE, 2.0 * TILE_SIZE + PLAYER_SIZE.y / 2.0);
        // Still on the stairs: nothing yet
        assert_eq!(players(&app).lives(), lives);
        assert_eq!(balloons(&mut app), said);
        walk_in(&mut app);
        assert_eq!(players(&app).lives(), lives + 1);
        assert_eq!(balloons(&mut app), said + 1);
        // The player is in the middle of the small house, on its lowest floor, 8 blocks down
        let level = app.world().resource::<CurrentLevel>().0.clone();
        let door = tile_center(&level, 10, 13);
        let floor = door.y + TILE_SIZE / 2.0 - 8.0 * TILE_SIZE;
        let middle = door.x - TILE_SIZE / 2.0 - 2.0 * TILE_SIZE;
        let inside_house = Vec2::new(middle, floor + PLAYER_SIZE.y / 2.0);
        let position = player_position(&mut app);
        assert!(
            position.distance(inside_house) < 0.1,
            "{position} {inside_house}"
        );
        // The room is 3 blocks high, and the player fits in
        const { assert!(PLAYER_SIZE.y <= 3.0 * TILE_SIZE) };
        leave(&mut app);
        app.update();
        assert!(player_position(&mut app).distance(start) < 1.0);
    }

    /// Tests R10.20: A house has one straight flight of stairs, from its door down to the left,
    /// with 2 blocks of headroom, into the top floor of the house, which lies to the left of
    /// its door
    #[test]
    fn a_house_has_one_straight_flight_of_stairs() {
        // A door at the left edge of a level has no room for the stairs
        let mut edge = Level::new(10, 15);
        edge.set_tile(1, 5, Tile::ClosedDoorStairs);
        assert_eq!(houses_in(&edge, false).len(), 0);
        let mut app = play(3);
        let level = app.world().resource::<CurrentLevel>().0.clone();
        let door = tile_center(&level, 10, 13);
        let mut query = app
            .world_mut()
            .query_filtered::<(&Transform, &Sprite), (With<HouseStairs>, Without<FloorStair>)>();
        let mut stairs: Vec<(Vec2, bool)> = query
            .iter(app.world())
            .map(|(transform, sprite)| (transform.translation.truncate(), sprite.flip_x))
            .collect();
        stairs.sort_by(|a, b| b.0.y.total_cmp(&a.0.y));
        // From the surface to the top floor: the door, then 4 rows of the house
        assert_eq!(stairs.len(), 5);
        for (step, (center, flip_x)) in stairs.into_iter().enumerate() {
            let step = step as f32 * TILE_SIZE;
            // Down to the left, starting in the right half of the door
            assert_eq!(center, door + Vec2::new(TILE_SIZE - step, -step));
            assert!(flip_x);
        }
        // The house is left of its door
        let mut query = app.world_mut().query_filtered::<&Transform, With<House>>();
        let room = query.single(app.world()).unwrap().translation.x;
        assert!(room + 2.0 * TILE_SIZE <= door.x - TILE_SIZE / 2.0);
    }

    /// Tests R10.21: Both halves of a door are open while a player is on its way into its house,
    /// in it, or on its way out
    #[test]
    fn a_door_is_open_while_the_player_is_in_its_house() {
        let mut app = play(3);
        let door = |app: &mut App| {
            let mut query = app
                .world_mut()
                .query::<(&crate::assets::TileCell, &Visibility)>();
            let halves: Vec<Visibility> = query
                .iter(app.world())
                .filter(|(cell, _)| cell.row == 13 && [10, 11].contains(&cell.column))
                .map(|(_, visibility)| *visibility)
                .collect();
            assert_eq!(halves.len(), 2);
            halves
        };
        assert!(!door(&mut app).contains(&Visibility::Hidden));
        press_down_at(&mut app, 11);
        assert_eq!(door(&mut app), [Visibility::Hidden; 2]);
        leave(&mut app);
        app.update();
        assert!(!door(&mut app).contains(&Visibility::Hidden));
    }

    /// Tests R10.23: The floors of a house are joined by swing stairs, that a player walks down,
    /// floor by floor
    #[test]
    fn a_player_walks_down_the_swing_stairs_floor_by_floor() {
        let mut app = play(3);
        let level = app.world().resource::<CurrentLevel>().0.clone();
        let door = tile_center(&level, 10, 13);
        let surface = door.y + TILE_SIZE / 2.0;
        let left = door.x - 4.5 * TILE_SIZE;
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, (With<FloorStair>, With<HouseStairs>)>();
        let mut stairs: Vec<Vec2> = query
            .iter(app.world())
            .map(|transform| transform.translation.truncate())
            .collect();
        stairs.sort_by(|a, b| b.y.total_cmp(&a.y));
        // From the top floor, 5 blocks down, to the lowest floor, down to the right
        let top = Vec2::new(left + 8.0, surface - 5.0 * TILE_SIZE);
        let wanted =
            [1.0, 2.0, 3.0].map(|i| top + Vec2::new(i, -i) * TILE_SIZE - Vec2::new(8.0, -8.0));
        assert_eq!(stairs, wanted);
        // The player goes over these stairs
        press_down_at(&mut app, 11);
        let path = app.world().resource::<InHouse>().path.clone();
        let feet = Vec2::new(0.0, PLAYER_SIZE.y / 2.0);
        assert_eq!(path[3], top + feet);
        assert_eq!(path[4], top + Vec2::new(48.0, -48.0) + feet);
    }

    /// Tests R10.24: The stairs inside a house swing: they are down while a player walks into
    /// or out of the house, else they are swung up against the ceiling
    #[test]
    fn swing_stairs_are_only_down_while_in_use() {
        let mut app = play(3);
        // Are the swing stairs shown down, and are they shown swung up?
        let shown = |app: &mut App| {
            app.update();
            let mut query = app.world_mut().query::<(&SwingStair, &Visibility)>();
            [false, true].map(|up| {
                query
                    .iter(app.world())
                    .any(|(stair, visibility)| stair.up == up && *visibility != Visibility::Hidden)
            })
        };
        assert_eq!(shown(&mut app), [false, true]);
        press_down_at(&mut app, 11);
        assert_eq!(shown(&mut app), [true, false]);
        walk_in(&mut app);
        assert_eq!(shown(&mut app), [false, true]);
        while !app.world().resource::<InHouse>().leaving {
            app.update();
        }
        assert_eq!(shown(&mut app), [true, false]);
        leave(&mut app);
        assert_eq!(shown(&mut app), [false, true]);
    }

    /// Tests R10.25: In a house, furniture is folded into the floor and other things hang on
    /// the side walls, so that nothing on a floor blocks the way
    #[test]
    fn nothing_on_a_floor_of_a_house_blocks_the_way() {
        for kind in HouseKind::ALL {
            let svg = std::fs::read(format!("assets/sprites/{}.svg", kind.name())).unwrap();
            let image = crate::svg::svg_to_image(&svg, 1.0).unwrap();
            let width = image.width() as usize;
            let data = image.data.unwrap();
            for floor in 1..=kind.floors() {
                // Above the fold-away furniture, below what hangs on the walls
                let y = 16 + 48 * floor;
                for row in y - 30..y - 5 {
                    for column in 2..width - 2 {
                        let alpha = data[(row * width + column) * 4 + 3];
                        assert_eq!(alpha, 0, "{} at {column}, {row}", kind.name());
                    }
                }
            }
        }
    }
}
