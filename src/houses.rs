//! The keys of the houses and the houses below ground.
//!
//! A player finds keys in crates in the ground. With one key, the 2D view shows the houses
//! below the closed doors. With three keys, the player can enter a house,
//! by standing on its door and pressing Down.
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_small.svg" alt="house_small" height="64">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_family.svg" alt="house_family" height="64">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/house_city.svg" alt="house_city" height="64">

use crate::app_state::AppState;
use crate::assets::GameAssets;
use crate::controls::{Action, KeyBindings};
use crate::game::{CurrentLevel, Death, LevelCleared, LevelNumber, Player};
use crate::level::{Level, TILE_SIZE, Tile};
use crate::physics::{Body, tile_center};
use crate::players::Players;
use bevy::prelude::*;
use std::collections::HashSet;

/// The number of keys needed to enter a house
pub const KEYS_TO_ENTER: usize = 3;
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

/// The sizes of the houses: all are 4 blocks high, a staircase above a room of 3 blocks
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

/// The levels in which there is a city
const CITY_LEVELS: [usize; 4] = [1, 4, 8, 9];

/// Is there a city in a level?
#[must_use]
pub fn is_city(level_number: usize) -> bool {
    CITY_LEVELS.contains(&level_number)
}

/// How many blocks a house can lie deeper than directly below its door
const MAX_DEPTH: usize = 5;

/// A house below ground
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct House {
    pub kind: HouseKind,
    /// The column and row of the stairs of its closed door.
    /// The stairs of the house are right below these
    pub column: usize,
    pub row: usize,
    /// How many blocks of extra stairs there are between the door and the house
    pub depth: usize,
}

impl House {
    /// The leftmost column of the house: the stairs in its sprite are one block from its left,
    /// so that the stairs line up with the stairs of its door
    #[must_use]
    pub fn left(self) -> usize {
        self.column - 1
    }

    /// The blocks that the house takes up: its room of 4 rows, and its extra stairs
    fn blocks(self) -> impl Iterator<Item = (usize, usize)> {
        let top = self.row + self.depth;
        let left = self.left();
        let room = (left..left + self.kind.width())
            .flat_map(move |column| (top + 1..=top + 4).map(move |row| (column, row)));
        let stairs = (self.row + 1..=top).map(move |row| (self.column, row));
        room.chain(stairs)
    }

    /// Is there only ground where the house is, and no other house?
    /// Below the level is ground too
    fn fits(self, level: &Level, taken: &HashSet<(usize, usize)>) -> bool {
        let below_level = |row: usize| row >= level.height();
        let in_ground = self.blocks().all(|(column, row)| {
            column < level.width()
                && !taken.contains(&(column, row))
                && (below_level(row)
                    || matches!(
                        level.tile(column as i32, row as i32),
                        Tile::Ground | Tile::Brick
                    ))
        });
        // Above its roof is ground, and no plant, that goes down into the block below it
        let top = self.row + self.depth;
        let left = self.left();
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
    // A house needs a block left of its door's stairs, for its room
    doors.retain(|&(column, _)| column >= 1);
    for (index, &(column, row)) in doors.iter().enumerate() {
        let room = doors
            .get(index + 1)
            .map_or(usize::MAX, |&(next, _)| next - column);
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
            .find(|house| house.kind.width() <= room && house.fits(level, &taken));
        if let Some(house) = house {
            taken.extend(house.blocks());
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

/// The player is in a house: the game waits. First the player walks down the stairs
/// to the room of the house. Only when inside, the extra life or story appears,
/// and the timer starts
#[derive(Resource, Debug)]
pub struct InHouse {
    /// How long the player stays inside
    pub timer: Timer,
    /// The player that walks into the house
    player: Entity,
    /// Where the player still walks to, the next one last
    walk: Vec<Vec2>,
    /// What the character says once inside, as a key of `assets/locales/<language>/houses.ftl`
    reward: &'static str,
    /// Does the player get an extra life once inside?
    life: bool,
    /// Is the player inside, so that the reward is given?
    inside: bool,
}

/// How fast a player walks into a house, in blocks per second
const WALK_SPEED: f32 = 8.0;

impl InHouse {
    /// Is the player still on its way down the stairs?
    #[must_use]
    pub fn is_walking(&self) -> bool {
        !self.walk.is_empty()
    }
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
        let left = door.x - 1.5 * TILE_SIZE;
        let bottom_of_door = door.y - TILE_SIZE / 2.0;
        let size = Vec2::new(house.kind.width() as f32, 4.0) * TILE_SIZE;
        let top = bottom_of_door - house.depth as f32 * TILE_SIZE;
        let room = Vec2::new(left + size.x / 2.0, top - size.y / 2.0);
        let mut outline = |image: Handle<Image>, center: Vec2, size: Vec2, flip_x: bool| {
            commands.spawn((
                ChildOf(parent),
                HouseOutline,
                Sprite {
                    custom_size: Some(size),
                    flip_x,
                    ..Sprite::from_image(image)
                },
                Visibility::Hidden,
                Transform::from_translation(center.extend(-0.5)),
            ));
        };
        outline(
            assets.houses[house.kind as usize].clone(),
            room,
            size,
            false,
        );
        // A deeper house has a staircase that goes back and forth, below the door
        for step in 0..house.depth {
            let center = Vec2::new(door.x, bottom_of_door - (step as f32 + 0.5) * TILE_SIZE);
            let flip_x = (house.depth - step) % 2 == 1;
            let size = Vec2::splat(TILE_SIZE);
            outline(assets.house_stairs.clone(), center, size, flip_x);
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
                (show_houses, stay_in_house, end_talk),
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

/// The houses are shown (in the 2D view) when the player has a key
fn show_houses(players: Res<Players>, mut houses: Query<&mut Visibility, With<HouseOutline>>) {
    let wanted = if players.keys[players.current].is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut visibility in &mut houses {
        visibility.set_if_neq(wanted);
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

/// A player that stands on a closed door and presses Down enters the house below it,
/// with three keys. The first house of a level gives an extra life, others tell a story
fn enter_house(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    language: Res<crate::locale::Language>,
    level: Res<CurrentLevel>,
    number: Res<LevelNumber>,
    mut all_players: ResMut<Players>,
    mut players: Query<(Entity, &mut Body, &Player)>,
) {
    if !keys.just_pressed(bindings.key(Action::Down)) {
        return;
    }
    for (entity, mut body, player) in &mut players {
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
        let current = all_players.current;
        let found = all_players.keys[current].len();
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
        let first_in_level = !all_players.houses[current]
            .iter()
            .any(|&(level, _)| level == number.0);
        // A house gives its reward once
        let new = all_players.houses[current].insert((number.0, door));
        let told = all_players.houses[current].len();
        let life = new && first_in_level;
        let reward = if life {
            "house-life"
        } else {
            STORIES[told % STORIES.len()]
        };
        body.velocity = Vec2::ZERO;
        // Down the stairs, below the stairs of the door, to the room
        let walk = houses_in(&level.0, is_city(number.0))
            .into_iter()
            .find(|house| house.column == door)
            .map(|house| {
                let top = house.row + house.depth;
                let height = level.0.height() as f32;
                let floor = |column: usize, row: usize| {
                    Vec2::new(
                        (column as f32 + 0.5) * TILE_SIZE,
                        (height - 1.0 - row as f32) * TILE_SIZE + body.size.y / 2.0,
                    )
                };
                let mut walk: Vec<Vec2> = (house.row..=top + 1)
                    .map(|row| floor(house.column, row))
                    .collect();
                walk.push(floor(house.column + 2, top + 1));
                walk.reverse();
                walk
            })
            // Every door has a house
            .unwrap();
        commands.insert_resource(InHouse {
            timer: Timer::from_seconds(HOUSE_SECONDS, TimerMode::Once),
            player: entity,
            walk,
            reward,
            life,
            inside: false,
        });
        break;
    }
}

/// The player walks down the stairs. Once inside the house, the extra life or story
/// appears. After a while, the player comes out of the house
fn stay_in_house(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Res<crate::locale::Language>,
    time: Res<Time>,
    house: Option<ResMut<InHouse>>,
    mut all_players: ResMut<Players>,
    mut bodies: Query<&mut Body>,
) {
    let Some(mut house) = house else {
        return;
    };
    if house.is_walking() {
        let mut step = WALK_SPEED * TILE_SIZE * time.delta_secs();
        let mut body = bodies.get_mut(house.player).unwrap();
        // A step can go around a corner of the stairs
        while step > 0.0 {
            let Some(&target) = house.walk.last() else {
                break;
            };
            let distance = body.position.distance(target);
            if distance <= step {
                body.position = target;
                step -= distance;
                house.walk.pop();
            } else {
                let direction = (target - body.position) / distance;
                body.position += direction * step;
                step = 0.0;
            }
        }
        if house.is_walking() {
            return;
        }
    }
    if !house.inside {
        // Inside
        house.inside = true;
        if house.life {
            let current = all_players.current;
            all_players.lives[current] += 1;
        }
        say(
            &mut commands,
            &mut images,
            *language,
            house.reward,
            HOUSE_SECONDS,
        );
    }
    if house.timer.tick(time.delta()).is_finished() {
        commands.remove_resource::<InHouse>();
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
        for _ in 0..800 {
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
            let mut query = app
                .world_mut()
                .query_filtered::<(&Visibility, &ChildOf), With<HouseOutline>>();
            let houses: Vec<_> = query
                .iter(app.world())
                .map(|(visibility, parent)| (*visibility, parent.parent()))
                .collect();
            assert_eq!(houses.len(), 1);
            assert_eq!(houses[0].0, wanted);
            // Part of the 2D view
            assert!(app.world().get::<RegularView>(houses[0].1).is_some());
        }
    }

    /// Tests R10.13: A house is a staircase above a room of 3 blocks high.
    /// Houses are 4, 7 or 11 blocks wide, and never overlap
    #[test]
    fn houses_come_in_three_sizes_that_do_not_overlap() {
        let mut sizes = std::collections::HashSet::new();
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            let houses = houses_in(&level, is_city(number));
            assert_eq!(houses.len(), level.find(Tile::ClosedDoor).len());
            sizes.extend(houses.iter().map(|house| house.kind.width()));
            for pair in houses.windows(2) {
                assert!(
                    pair[0].left() + pair[0].kind.width() <= pair[1].left(),
                    "level {number}"
                );
            }
        }
        assert_eq!(sizes, [4, 7, 11].into());
        for kind in HouseKind::ALL {
            let path = format!("assets/sprites/{}.svg", kind.name());
            let svg = std::fs::read_to_string(path).unwrap();
            let width = kind.width() * 16;
            assert!(svg.contains(&format!(r#"width="{width}" height="64""#)));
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
        while app.world().resource::<InHouse>().is_walking() {
            app.update();
        }
        app.update();
        assert_eq!(players(&app).lives(), lives + 1);
        let mut balloons = app.world_mut().query::<&crate::tutorial::TextBalloon>();
        let said: Vec<String> = balloons.iter(app.world()).map(|b| b.0.clone()).collect();
        let stories: Vec<String> = STORIES
            .iter()
            .map(|key| crate::locale::text(crate::locale::Language::English, key, &[]))
            .collect();
        assert!(said.iter().any(|text| stories.contains(text)), "{said:?}");
    }

    /// Tests R10.19: A player that enters a house walks down the stairs and is really inside
    /// the house. The extra life or story only appear once the player is inside.
    /// The stairs of a house line up with the stairs of its door
    #[test]
    fn a_player_walks_down_the_stairs_into_the_house() {
        let mut app = play(3);
        let lives = players(&app).lives();
        press_down_at(&mut app, 11);
        // On its way: no reward yet
        let house = app.world().resource::<InHouse>();
        assert!(house.is_walking());
        assert_eq!(players(&app).lives(), lives);
        let start = app
            .world_mut()
            .query::<&Body>()
            .iter(app.world())
            .next()
            .unwrap()
            .position;
        for _ in 0..1000 {
            if !app.world().resource::<InHouse>().is_walking() {
                break;
            }
            app.update();
        }
        // Inside, below the door and in the room
        let end = app
            .world_mut()
            .query::<&Body>()
            .iter(app.world())
            .next()
            .unwrap()
            .position;
        assert!(end.y < start.y - TILE_SIZE / 2.0);
        assert_eq!(players(&app).lives(), lives + 1);
        leave(&mut app);
        // The stairs of the house are right below the stairs of the door
        for number in 1..=9 {
            let level = Level::load(level_path(number)).unwrap();
            for house in houses_in(&level, is_city(number)) {
                assert_eq!(
                    level.tile(house.column as i32, house.row as i32),
                    Tile::ClosedDoorStairs
                );
                assert!(
                    house
                        .blocks()
                        .any(|block| block == (house.column, house.row + house.depth + 1))
                );
                assert_eq!(house.left() + 1, house.column);
            }
        }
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
                let top = house.row + house.depth;
                let room = (house.left()..house.left() + house.kind.width())
                    .flat_map(|column| (top + 1..=top + 4).map(move |row| (column, row)));
                let stairs = (house.row + 1..=top).map(|row| (house.column, row));
                for (column, row) in room.chain(stairs) {
                    let tile = level.tile(column as i32, row as i32);
                    assert!(
                        row >= level.height() || matches!(tile, Tile::Ground | Tile::Brick),
                        "level {number}: {tile:?} at column {column}, row {row}"
                    );
                    assert!(taken.insert((column, row)), "level {number}");
                }
                // The ground goes on above the house: nothing is cut off at its roof
                for column in house.left()..house.left() + house.kind.width() {
                    let tile = level.tile(column as i32, top as i32);
                    assert!(
                        !matches!(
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
}
