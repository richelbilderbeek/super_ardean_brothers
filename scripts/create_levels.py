#!/usr/bin/env python3
"""Create all 9 levels: assets/levels/level_1.tmx to level_9.tmx.

Every level is 200 blocks wide. Level 1 is an easy walk out of Punizla.
The rules for every level:

- the ground is connected from the start to the end: there are no gaps.
  Instead of pits, there are lower areas, two blocks deeper than the ground around them,
  with quicksand at their bottom, or holding water and a balat_srar
- the ground blocks at the edges of a lower area are pit_edge blocks,
  at which walker enemies turn around
- the center of the continent is higher than its edges: levels 1 to 4 go up,
  levels 6 to 9 go down, by at least 5 blocks, and level 5 is in the highest region, Dahl Radam
- there are no floating blocks: the crates are in the ground
- a plant_enemy comes out of its block in the ground, between two regular ground blocks
- every level ends with a vertical wall of finish blocks
- each level introduces a new type of enemy, of which there are at least 1 in 3 enemies,
  and has 5 enemies more than the level before

Usage, from the root of the repository:

    python3 scripts/create_levels.py
"""

import random

# The width and height of every level, in blocks
WIDTH = 200
HEIGHT = 15

# The Tiled global tile IDs, as in Tile::ALL in src/level.rs
EMPTY, GROUND, QUESTION, PLAYER_START = 0, 1, 2, 3
# A walk_enemy tile is a harmless_walker
WALK_ENEMY, FINISH, POWER_UP_BLOCK, EXTRA_LIFE_BLOCK = 4, 5, 6, 7
HARMLESS_FLOATER = 8
QUESTION_UP, POWER_UP_BLOCK_UP, EXTRA_LIFE_BLOCK_UP = 9, 10, 11
FORWARD_WALKER, HORIZONTAL_WALKER, UPWARDS_WALKER, AGGRESSIVE_WALKER = 12, 13, 14, 15
QUICKSAND, WATER, PIT_EDGE, PLANT_ENEMY, BALAT_SRAR = 16, 17, 18, 19, 20
FORWARD_FLOATER, DOWNWARD_FLOATER, UPWARDS_FLOATER, AGGRESSIVE_FLOATER = 21, 22, 23, 24
CLOSED_DOOR_STAIRS, CLOSED_DOOR = 25, 26
HARMLESS_BOUNCER, FORWARD_BOUNCER, DOWNWARD_BOUNCER, UPWARDS_BOUNCER, AGGRESSIVE_BOUNCER = (
    27, 28, 29, 30, 31)
FLASHBANG_BLOCK_UP = 32
BES_SALLUR = 33
NSANA = 34
BRICK = 35
BAR_PRALA, JIRRI_BASLA = 36, 37
MIL_DWILI, TAHTI_NEML = 38, 39
KEY_BLOCK_UP = 40
SHRINE = 41
ZAR_HYET = 42
RA_NIFID = 43
ILMA_KABOSH = 44
TILE_COUNT = 44

# Bricks and hard blocks are only used while a menu level is made: in the end,
# these become ground blocks
OLD_BRICK, HARD_BLOCK = 100, 101

# The kind of each level, which sets the mood of its song
LEVELS = {
    2: ("underground", WIDTH),
    3: ("treetops", WIDTH),
    4: ("city", WIDTH),
    5: ("overground", WIDTH),
    6: ("water", WIDTH),
    7: ("bridge", WIDTH),
    8: ("city", WIDTH),
    9: ("overground", WIDTH),
}

# The types of enemies that each level introduces: levels 1 to 3 introduce one,
# levels 4 to 6 introduce two, levels 7 to 9 introduce three:
# a walker enemy, a floating enemy and a bouncing enemy.
# Level 4, the first on Dahl Radam, introduces the bes_sallur
NEW_ENEMIES = [
    [WALK_ENEMY, PLANT_ENEMY],
    [HARMLESS_FLOATER, FORWARD_WALKER],
    [HARMLESS_BOUNCER, FORWARD_FLOATER, TAHTI_NEML],
    [BES_SALLUR, FORWARD_BOUNCER],
    [BALAT_SRAR, HORIZONTAL_WALKER],
    [DOWNWARD_FLOATER, DOWNWARD_BOUNCER, MIL_DWILI],
    [UPWARDS_WALKER, UPWARDS_FLOATER],
    [UPWARDS_BOUNCER, AGGRESSIVE_WALKER],
    [AGGRESSIVE_FLOATER, AGGRESSIVE_BOUNCER],
]
# All types of enemies, in the order that the levels introduce these
ENEMY_ORDER = [kind for kinds in NEW_ENEMIES for kind in kinds]
WALKERS = [WALK_ENEMY, FORWARD_WALKER, HORIZONTAL_WALKER, UPWARDS_WALKER, AGGRESSIVE_WALKER]
FLOATERS = [HARMLESS_FLOATER, FORWARD_FLOATER, DOWNWARD_FLOATER, UPWARDS_FLOATER, AGGRESSIVE_FLOATER]
BOUNCERS = [HARMLESS_BOUNCER, FORWARD_BOUNCER, DOWNWARD_BOUNCER, UPWARDS_BOUNCER, AGGRESSIVE_BOUNCER]

# The columns where the player starts, and where the wall of finish blocks starts
START_COLUMN = 3
FINISH_COLUMN = WIDTH - 1
# The lowest and the highest row of the top of the ground
LOW, HIGH = 12, 6
# How much higher or lower the finish is than the start, in the first and last half of the levels
CLIMB = 6


class Level:
    def __init__(self, width, height=HEIGHT):
        self.width = width
        self.height = height
        self.tiles = [[EMPTY] * width for _ in range(height)]

    def set(self, column, row, tile):
        if 0 <= column < self.width and 0 <= row < self.height:
            self.tiles[row][column] = tile

    def get(self, column, row):
        return self.tiles[row][column]

    def to_tmx(self):
        assert not any(tile in (OLD_BRICK, HARD_BLOCK) for row in self.tiles for tile in row)
        data = ",\n".join(",".join(str(tile) for tile in row) for row in self.tiles)
        return (
            '<?xml version="1.0" encoding="UTF-8"?>\n'
            f'<map version="1.10" tiledversion="1.11.0" orientation="orthogonal" renderorder="right-down" '
            f'width="{self.width}" height="{self.height}" tilewidth="16" tileheight="16" infinite="0" '
            'nextlayerid="2" nextobjectid="1">\n'
            f' <tileset firstgid="1" name="tileset" tilewidth="16" tileheight="16" '
            f'tilecount="{TILE_COUNT}" columns="{TILE_COUNT}">\n'
            f'  <image source="tileset_design.svg" width="{16 * TILE_COUNT}" height="16"/>\n'
            ' </tileset>\n'
            f' <layer id="1" name="level" width="{self.width}" height="{self.height}">\n'
            '  <data encoding="csv">\n'
            f'{data}\n'
            '</data>\n'
            ' </layer>\n'
            '</map>\n'
        )


def without_bricks_and_hard_blocks(level):
    """There are no brick blocks and no hard blocks: these become ground blocks"""
    for row in range(level.height):
        for column in range(level.width):
            if level.get(column, row) in (OLD_BRICK, HARD_BLOCK):
                level.set(column, row, GROUND)


# The levels on Dahl Radam, which each have pits in which a bes_sallur lurks, and how many
DAHL_RADAM = [4, 5, 6]
BES_SALLURS = 2
# The number of Tahti Neml in each level: most near the fields of Jirri Basla, in levels 3 and 7,
# and one in the other levels that are not in a city
# Like the short-tailed shrew on Earth, Tahti Neml mostly live in the cities: levels 4 and 8
TAHTI_NEMLS = {3: 1, 4: 4, 5: 1, 6: 1, 7: 1, 8: 4}
# The number of nsana in a city level. Other levels have one
NSANA_IN_CITIES = 5
# The length of a bes_sallur, and so of its pit, in blocks
BES_SALLUR_LENGTH = 6


def number_of_enemies(number):
    """Level 1 has 6 enemies, and every next level has 1 more"""
    return 6 + (number - 1)


# At most 2 walkers per 40 horizontal blocks, and at most 1 floating enemy per 60 blocks
WALKER_WINDOW, MOST_WALKERS = 40, 2
FLOATER_WINDOW, MOST_FLOATERS = 60, 1
# At most 1 bouncing enemy per 40 blocks
BOUNCER_WINDOW, MOST_BOUNCERS = 40, 1
# The most walkers and floating enemies that fit in a level
MOST_OF_KIND = {"walkers": 6, "floaters": 3, "bouncers": 3}


def group_of(kind):
    """The group of a type of enemy that has a limit, if any"""
    if kind in WALKERS:
        return "walkers"
    if kind in FLOATERS:
        return "floaters"
    if kind in BOUNCERS:
        return "bouncers"
    return None


def fits(columns, column, window, most):
    """Can an enemy be put at a column, with enemies at columns,
    so that no window of blocks has more than the most enemies?"""
    together = columns + [column]
    return all(sum(first <= other < first + window for other in together) <= most
               for first in range(column - window + 1, column + 1))


def wanted_enemies(number, rng):
    """How many enemies of each type a level has.
    Each level introduces one or two new types of enemy, of which there are at least 1 in 4 enemies.
    The other enemies are of the types that earlier levels introduced.
    There are never more walkers or floating enemies than fit in a level"""
    total = number_of_enemies(number)
    wanted = {kind: 0 for kind in ENEMY_ORDER}
    # The bes_sallurs only lurk on Dahl Radam, in a fixed number of pits
    wanted[BES_SALLUR] = BES_SALLURS if number in DAHL_RADAM else 0
    # The Tahti Neml mostly burrow near the fields of Jirri Basla, a few in the other levels
    wanted[TAHTI_NEML] = TAHTI_NEMLS.get(number, 0)

    def room(kind):
        group = group_of(kind)
        if group is None:
            return True
        return sum(wanted[other] for other in ENEMY_ORDER if group_of(other) == group) < MOST_OF_KIND[group]

    def add(kinds):
        kind = rng.choice([kind for kind in kinds if room(kind)])
        wanted[kind] += 1

    fixed = [BES_SALLUR, TAHTI_NEML]
    new = [kind for kind in NEW_ENEMIES[number - 1] if kind not in fixed]
    known = [kind for kinds in NEW_ENEMIES[:number - 1] for kind in kinds if kind not in fixed]
    new_fixed = sum(wanted[kind] for kind in fixed if kind in NEW_ENEMIES[number - 1])
    for _ in range(total if not known else max(len(new), -(-total // 4) - new_fixed)):
        # Each new type equally often
        add([min(new, key=lambda kind: wanted[kind])])
    while sum(wanted.values()) < total:
        add(known)
    return wanted


def heights(number, rng):
    """The row of the top of the ground in every column.
    Levels 1 to 4 go up, levels 6 to 9 go down, level 5 stays high"""
    if number < 5:
        start, end = LOW, LOW - CLIMB
    elif number > 5:
        start, end = LOW - CLIMB, LOW
    else:
        start, end = HIGH, HIGH
    steps = abs(end - start)
    direction = -1 if end < start else 1
    # The steps of one block are spread over the level
    # In a level with a field of Jirri Basla, the field is flat
    field = range(JIRRI_BASLA_FIELD - 1, JIRRI_BASLA_FIELD + JIRRI_BASLAS * JIRRI_BASLA_WIDTH + 2)
    options = [column for column in range(25, FINISH_COLUMN - 15, 6)
               if number not in JIRRI_BASLA_LEVELS or column not in field]
    step_columns = sorted(rng.sample(options, steps)) if steps else []
    result = []
    top = start
    for column in range(WIDTH):
        if column in step_columns:
            top += direction
        result.append(top)
    return result, set(step_columns)


def build(number, seed=None):
    """Create a level, with the features of a level number. The seed makes it random"""
    rng = random.Random(1000 + number if seed is None else seed)
    level = Level(WIDTH)
    tops, steps = heights(number, rng)
    for column, top in enumerate(tops):
        for row in range(top, HEIGHT):
            level.set(column, row, GROUND)
    # Columns that are used for something, so that features do not overlap
    used = set(range(0, 12)) | set(range(FINISH_COLUMN - 12, WIDTH))
    for column in steps:
        used |= {column - 2, column - 1, column, column + 1}

    def flat(first, last):
        """Is the ground flat from column first to last, both included, and nothing used there?"""
        return all(0 <= column < WIDTH and tops[column] == tops[first] and column not in used
                   for column in range(first, last + 1))

    def places(width, margin):
        """The first columns of free flat places of a width, with a margin at both sides"""
        return [column for column in range(WIDTH)
                if flat(column - margin, column + width - 1 + margin)]

    def take(first, last):
        used.update(range(first, last + 1))

    add_neutral_mobs(level, number, places, take, tops, rng)
    wanted = wanted_enemies(number, rng)
    # On Dahl Radam: bes_sallurs, that hide horizontally under the ground,
    # in a pit of 6 blocks wide and 1 block deep, just below the surface.
    # The head of a bes_sallur is at the left of its pit
    for _ in range(wanted[BES_SALLUR]):
        candidates = [column for column in places(BES_SALLUR_LENGTH, 1)
                      if tops[column] + 2 < HEIGHT]
        assert candidates, f"No room for a bes_sallur in level {number}"
        column = rng.choice(candidates)
        top = tops[column]
        for offset in range(BES_SALLUR_LENGTH):
            level.set(column + offset, top + 1, EMPTY)
        level.set(column, top + 1, BES_SALLUR)
        take(column - 1, column + BES_SALLUR_LENGTH)
    # Tahti Neml, that burrow in the upper layer of the ground: under the field of Jirri Basla,
    # or elsewhere
    for index in range(wanted[TAHTI_NEML]):
        if number in JIRRI_BASLA_LEVELS:
            column = JIRRI_BASLA_FIELD + 2 + index * 8
        else:
            candidates = places(1, 1)
            assert candidates, f"No room for a Tahti Neml in level {number}"
            column = rng.choice(candidates)
            take(column - 1, column + 1)
        level.set(column, tops[column], TAHTI_NEML)
    # Lower areas: with quicksand, or holding water and a balat_srar
    areas = []
    balat_srars = wanted[BALAT_SRAR]
    # A balat_srar is two blocks wide: one fits in a lower area of 3 blocks wide
    while balat_srars > 0:
        areas.append((WATER, 1))
        balat_srars -= 1
    # A Mil Dwili floats in a water pit of 6 blocks wide and 5 blocks deep
    areas += [(MIL_DWILI, 1)] * wanted[MIL_DWILI]
    # Every level has lower areas with quicksand
    areas += [(QUICKSAND, 0)] * max(3, 6 - len(areas))
    rng.shuffle(areas)
    # The wide water pits of the Mil Dwili first, while there is still room for these
    areas.sort(key=lambda area: area[0] != MIL_DWILI)
    for kind, count in areas:
        width = 6 if kind == MIL_DWILI else 3 if count > 0 else rng.choice([2, 3])
        candidates = places(width, 2)
        if kind == WATER:
            # Room for three blocks of water, with ground below it
            candidates = [column for column in candidates if tops[column] + 3 < HEIGHT]
        if kind == MIL_DWILI:
            # Room for five blocks of water, with ground below it
            candidates = [column for column in candidates if tops[column] + 5 < HEIGHT]
        if kind == QUICKSAND:
            # Room for two blocks of quicksand, with ground below it
            candidates = [column for column in candidates if tops[column] + 2 < HEIGHT]
        assert candidates, f"No room for a lower area in level {number}"
        column = rng.choice(candidates)
        top = tops[column]
        for offset in range(width):
            if kind == MIL_DWILI:
                for depth in range(5):
                    level.set(column + offset, top + depth, WATER)
            elif kind == WATER:
                # Three blocks deep, so that a balat_srar is completely submerged
                for depth in range(3):
                    level.set(column + offset, top + depth, WATER)
            else:
                # Quicksand of two blocks deep, under a firm-looking crust,
                # at the same height as the ground around it
                level.set(column + offset, top, QUICKSAND)
                level.set(column + offset, top + 1, QUICKSAND)
        # The ground blocks at its edges, at which walkers turn around
        level.set(column - 1, top, PIT_EDGE)
        level.set(column + width, top, PIT_EDGE)
        if kind == MIL_DWILI:
            # A Mil Dwili floats at the surface, in the middle of its pit
            level.set(column + 2, top, MIL_DWILI)
            count = 0
        for _ in range(count):
            # A balat_srar lies on the bottom of the water, on two blocks
            level.set(column, top + 2, BALAT_SRAR)
        take(column - 2, column + width + 1)
    # Crates in the ground, spread over the level: the only crates
    # Each level provides 2 flashbangs
    blocks = [POWER_UP_BLOCK_UP] * 6 + [EXTRA_LIFE_BLOCK_UP] + [FLASHBANG_BLOCK_UP] * 2 + [QUESTION_UP] * 2
    rng.shuffle(blocks)
    for index, block in enumerate(blocks):
        candidates = places(1, 1)
        assert candidates, f"No room for a crate in level {number}"
        wish = 15 + index * (FINISH_COLUMN - 30) // len(blocks)
        column = min(candidates, key=lambda column: abs(column - wish))
        level.set(column, tops[column], block)
        take(column - 1, column + 1)
    # Closed doors, that mark houses, in the ground, between two regular ground blocks:
    # the first and the last level are in cities, the second and the one-but-last have some houses
    houses = {1: 10, 2: 5, len(LEVELS) + 1: 10, len(LEVELS): 5}.get(number, 0)
    for _ in range(houses):
        candidates = places(2, 1)
        assert candidates, f"No room for a closed door in level {number}"
        column = rng.choice(candidates)
        level.set(column, tops[column], CLOSED_DOOR_STAIRS)
        level.set(column + 1, tops[column], CLOSED_DOOR)
        take(column - 1, column + 2)
    # Plants, in their block in the ground, between two regular ground blocks
    for _ in range(wanted[PLANT_ENEMY]):
        candidates = places(1, 1)
        assert candidates, f"No room for a plant in level {number}"
        column = rng.choice(candidates)
        level.set(column, tops[column], PLANT_ENEMY)
        take(column - 1, column + 1)
    # The other enemies: walkers on the ground, floating enemies in the air
    placed = {"walkers": [], "floaters": [], "bouncers": []}
    limits = {"walkers": (WALKER_WINDOW, MOST_WALKERS), "floaters": (FLOATER_WINDOW, MOST_FLOATERS),
              "bouncers": (BOUNCER_WINDOW, MOST_BOUNCERS)}
    # Floating enemies first, as these need the most room
    for kind in FLOATERS + BOUNCERS + WALKERS:
        group = group_of(kind)
        window, most = limits[group]
        for _ in range(wanted[kind]):
            # A floating enemy is in the air, so it does not need free ground under it
            candidates = [column for column in range(12, FINISH_COLUMN - 6)
                          if (kind in FLOATERS or
                              (column not in used and level.get(column, tops[column]) == GROUND))
                          and fits(placed[group], column, window, most)]
            assert candidates, f"No room for enemy {kind} in level {number}"
            # From left to right, so that there is room for the next ones
            column = rng.choice(candidates[:12])
            row = tops[column] - (4 if kind in FLOATERS else 1)
            level.set(column, row, kind)
            if kind not in FLOATERS:
                used.add(column)
            placed[group].append(column)
    # The nsana: neutral mobs, on the ground. The city levels have more of them
    for _ in range(NSANA_IN_CITIES if LEVELS.get(number, ("",))[0] == "city" else 1):
        candidates = [column for column in places(1, 1) if column > 20]
        if not candidates:
            # In a crowded level, without room at its sides
            candidates = [column for column in places(1, 0) if column > 20]
        assert candidates, f"No room for an nsana in level {number}"
        column = rng.choice(candidates)
        level.set(column, tops[column] - 1, NSANA)
        take(column - 1, column + 1)
    level.set(START_COLUMN, tops[START_COLUMN] - 1, PLAYER_START)
    # The end of the level: a vertical wall of finish blocks
    # from the top to the ground. The ground under it is hidden, so that the top line of the ground
    # stops at it
    for column in range(FINISH_COLUMN, WIDTH):
        for row in range(0, tops[column]):
            level.set(column, row, FINISH)
    add_dam_remnants(level, number, tops, steps, rng)
    space_doors(level, tops)
    add_key(level, number, tops, used)
    return level


# How far closed doors are at least apart, so that each has room for the stairs to its house
DOOR_SPACING = 5


def space_doors(level, tops):
    """Move a closed door that is too close to the door at its left, to the right, or else
    move the door at its left further left. This does not use random numbers,
    so that the rest of the level does not change"""
    def free(column, row, door):
        """Can a door move here, with a ground block at its left and at its right?"""
        return all(tops[other] == row
                   and (level.get(other, row) in (GROUND, BRICK) or other in (door, door + 1))
                   for other in range(column - 1, column + 3))

    def move(door, column):
        row = tops[door]
        level.set(door, row, GROUND)
        level.set(door + 1, row, GROUND)
        level.set(column, row, CLOSED_DOOR_STAIRS)
        level.set(column + 1, row, CLOSED_DOOR)

    doors = [column for column in range(WIDTH) if level.get(column, tops[column]) == CLOSED_DOOR_STAIRS]
    for index in range(1, len(doors)):
        left, right = doors[index - 1], doors[index]
        if right - left >= DOOR_SPACING:
            continue
        if free(left + DOOR_SPACING, tops[right], right):
            move(right, left + DOOR_SPACING)
            doors[index] = left + DOOR_SPACING
        else:
            assert free(right - DOOR_SPACING, tops[left], left), f"No room to space the doors at {left}"
            move(left, right - DOOR_SPACING)
            doors[index - 1] = right - DOOR_SPACING


# The levels with a key of a house, each in a crate in the ground.
# With 3 keys, the houses of the last two levels can be entered
KEY_LEVELS = [1, 4, 7]


def add_key(level, number, tops, used):
    """A crate with a key, a third into the level. This does not use random numbers,
    so that the rest of the level does not change"""
    if number not in KEY_LEVELS:
        return
    candidates = [column for column in range(12, FINISH_COLUMN - 12)
                  if all(other not in used and level.get(other, tops[column]) in (GROUND, BRICK)
                         and tops[other] == tops[column]
                         for other in (column - 1, column, column + 1))]
    column = min(candidates, key=lambda column: abs(column - WIDTH // 3))
    level.set(column, tops[column], KEY_BLOCK_UP)


# The Bar Prala, a mushroom, is only far away from the cities, in the middle level
BAR_PRALA_LEVELS, BAR_PRALAS = [5], 3
# The Jirri Basla, a crop of three blocks wide, grows in the levels next to the cities, in a field
JIRRI_BASLA_LEVELS, JIRRI_BASLAS, JIRRI_BASLA_WIDTH = [3, 7], 9, 3
# Where the field of Jirri Basla starts
JIRRI_BASLA_FIELD = 40


# The Zar Hyet, a tiny worm, walks the ground in the levels with rain,
# and most are close to the fields of Jirri Basla, in levels 3 and 7
ZAR_HYETS = {3: 6, 4: 1, 6: 1, 7: 6}


# The Ra Nifid, a neutral mob of one block wide and two blocks high, lives outside of the cities
RA_NIFID_LEVELS = [1, 2, 3, 5, 6, 7, 9]


# The level of Dahl Radam, in the center of which is its shrine
SHRINE_LEVEL, SHRINE_WIDTH = 5, 3


def add_neutral_mobs(level, number, places, take, tops, rng):
    """The stationary neutral mobs: Bar Prala far from the cities, a field of Jirri Basla near these,
    and, standing still in the same way, the shrine in the center of Dahl Radam"""
    if number == SHRINE_LEVEL:
        # On flat ground, as close to the center of the level as possible
        center = WIDTH // 2
        column = min(places(SHRINE_WIDTH, 1), key=lambda column: abs(column - center))
        level.set(column, tops[column] - 1, SHRINE)
        take(column - 2, column + SHRINE_WIDTH + 1)
    if number in RA_NIFID_LEVELS:
        # Not chosen at random, so that the rest of the level stays the same
        candidates = [column for column in places(1, 2) if 20 < column < FINISH_COLUMN - 10]
        assert candidates, f"No room for a Ra Nifid in level {number}"
        column = candidates[len(candidates) // 3]
        level.set(column, tops[column] - 1, RA_NIFID)
        take(column - 2, column + 2)
    if number in BAR_PRALA_LEVELS:
        for _ in range(BAR_PRALAS):
            candidates = [column for column in places(1, 2) if 20 < column < FINISH_COLUMN - 10]
            assert candidates, f"No room for a Bar Prala in level {number}"
            column = rng.choice(candidates)
            level.set(column, tops[column] - 1, BAR_PRALA)
            take(column - 2, column + 2)
    if number in JIRRI_BASLA_LEVELS:
        width = JIRRI_BASLAS * JIRRI_BASLA_WIDTH
        first = JIRRI_BASLA_FIELD
        for index in range(JIRRI_BASLAS):
            level.set(first + index * JIRRI_BASLA_WIDTH, tops[first] - 1, JIRRI_BASLA)
        take(first - 1, first + width)
        # Zar Hyet between the crops
        for index in range(ZAR_HYETS[number]):
            level.set(first + index * JIRRI_BASLA_WIDTH + 1, tops[first] - 1, ZAR_HYET)
    elif number in ZAR_HYETS:
        for _ in range(ZAR_HYETS[number]):
            candidates = places(1, 1)
            assert candidates, f"No room for a Zar Hyet in level {number}"
            # Not chosen at random, so that the rest of the level stays the same
            column = candidates[len(candidates) // 2]
            level.set(column, tops[column] - 1, ZAR_HYET)
            take(column - 1, column + 1)


# The levels where the player enters (level 4) and leaves (level 6) the flat part of the mountain
DAM_LEVELS = [4, 6]


def add_dam_remnants(level, number, tops, steps, rng):
    """In the levels where the player enters and leaves the flat part of the mountain,
    the citizens of each side tried to build a dam, that has been knocked over:
    many of the ground blocks where the slope goes over into the flat part are bricks"""
    if number not in DAM_LEVELS:
        return
    # Level 4 becomes flat after its last step, level 6 is flat before its first step
    edge = max(steps) if number == 4 else min(steps)
    for column in range(edge - 12, edge + 13):
        if not 0 <= column < FINISH_COLUMN or (number == 4) != (column > WIDTH // 2):
            continue
        for depth in range(3):
            row = tops[column] + depth
            # The top of the ground is mostly bricks, deeper down fewer
            if row < HEIGHT and level.get(column, row) == GROUND and rng.random() < 0.8 - 0.25 * depth:
                level.set(column, row, BRICK)


def main():
    for number in range(1, len(LEVELS) + 2):
        with open(f"assets/levels/level_{number}.tmx", "w") as file:
            file.write(build(number).to_tmx())
    # The tutorial level
    with open("assets/levels/tutorial.tmx", "w") as file:
        file.write(build_tutorial().to_tmx())


def build_tutorial():
    """The tutorial level: flat ground of 200 blocks wide, with only the features
    to introduce the most important game mechanics, and then a column of finish blocks"""
    ardean_distance = 13
    surface = HEIGHT - 4
    level = Level(WIDTH + 1)
    for column in range(WIDTH):
        for row in range(surface, HEIGHT):
            level.set(column, row, GROUND)
    for row in range(HEIGHT):
        level.set(WIDTH, row, FINISH)
    level.set(START_COLUMN, surface - 1, PLAYER_START)
    # One higher ground block, 1.1 Ardean Distance right of the player's start
    level.set(START_COLUMN + round(1.1 * ardean_distance), surface - 1, GROUND)
    # A pit with water, 2 blocks wide and 3 blocks deep, 3 Ardean Distances right of the start
    pit = START_COLUMN + 3 * ardean_distance
    for column in range(pit, pit + 2):
        for row in range(surface, surface + 3):
            level.set(column, row, WATER)
    # A crate with a cross in the ground, 4 Ardean Distances right of the start
    level.set(START_COLUMN + 4 * ardean_distance, surface, POWER_UP_BLOCK_UP)
    # A harmless walker, 5 Ardean Distances right of the start
    level.set(START_COLUMN + 5 * ardean_distance, surface - 1, WALK_ENEMY)
    # A pit with quicksand, 2 blocks wide and 2 blocks deep, 6 Ardean Distances right of the start
    quicksand = START_COLUMN + 6 * ardean_distance
    for column in range(quicksand, quicksand + 2):
        level.set(column, surface, QUICKSAND)
        level.set(column, surface + 1, QUICKSAND)
    return level

if __name__ == "__main__":
    main()
