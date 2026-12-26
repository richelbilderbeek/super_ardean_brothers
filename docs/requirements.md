# Requirements

These are the requirements of Punl: a 2D Journey.
The status of a requirement is 'Done' or 'To do'.
Its proof links to the proof that it is done, or to its GitHub issue.
This file is used to communicate about the game:
add, change or remove requirements here.
Requirements that are no longer needed are removed.

## 1. Requirements

The requirements of these requirements.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R1.1 | All requirements are kept in [`docs/requirements.md`](https://github.com/richelbilderbeek/punl/blob/main/docs/requirements.md), in a table for each section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L545) |
| R1.1.1 | A table of requirements has the columns 'ID' (such as `R1.1`), 'Requirement' (its text), 'Status' and 'Proof' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L548) |
| R1.1.2 | The status of a requirement is 'Done' or 'To do' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L550) |
| R1.1.3 | The 'Proof' column links to one or more pieces of proof that the requirement is done: a test in the code, a screenshot or a GitHub issue that has been closed with success | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L551) |
| R1.1.4 | The pieces of proof are numbered, e.g. '1, 2, 3' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L554) |
| R1.1.5 | The proof for a requirement with the 'To do' status always links to a GitHub issue | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L555) |
| R1.2 | Each requirement has a number, `Ra.b`, where `a` is its section and `b` its place in the section (and `Ra.b.c` for a part of a requirement) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L83) |
| R1.2.1 | Each requirement that is done is tested by one minimal test, of which the documentation says which requirement it tests, such as `/// Tests R1.2: ...` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L85) |
| R1.3 | The section headings are numbered successively, starting at 1, such as '1. Requirements'. The requirements of a section start with the number of their section, such as `R1.`, and are numbered successively, as are their parts | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L117) |
| R1.4 | When a requirement mentions another section, such as [the 'Start level' screen](#start-level-screen), [the 2D view](#7-the-2d-view) or [the main menu](#main-menu), it links to that section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2453) |

## 2. General

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R2.1 | The game is called 'Punl: a 2D Journey' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L152) |
| R2.2 | It is a game inspired by the book 'The Planiverse' by A.K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2191) |
| R2.3 | The website properly attributes the book as its source of inspiration | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L617) |
| R2.4 | The game is a true 2D platform game, which means that there is no hidden third dimension that keeps, for example, floating blocks in place, nor is there a background possible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1054) |
| R2.5 | There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L850) |
| R2.6 | The game makes clear what the story is, on the screen at the start of a level: the player travels over the land of Arde, eastwards, from Punizla to Vanizla, on the continent of Ajem Kollosh. The levels scroll from left to right: from west to east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L601) |
| R2.7 | The game can be played online, on the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L626) |
| R2.7.1 | In the online game, every level can be played: the levels of the journey, [the tutorial level](#16-tutorial-level) and the levels of the menu screens. As a web browser has no files, these levels are part of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1819) |
| R2.7.2 | In the online game, the music and the sounds are heard. As web browsers only allow sound after the player has pressed a key, clicked or touched the page, the sound starts then | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1754) |
| R2.7.3 | A script converts the game to WebAssembly, which Bevy supports | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L627) |
| R2.7.4 | The home page of the website has the link 'Play online', right after the description of the game, that opens the game on a page of its own, in a new tab. There is no 'Play online' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L628) |
| R2.8 | The game can be played on a regular desktop and a tablet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1769) |
| R2.9 | The cross is spelled 'cross', without a capital, as it is not a name | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1639) |
| R2.10 | A block that holds an item is a crate: it is never called a power-up block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1660) |
| R2.11 | In English text, the names of species are written with a capital at each word, e.g. 'Jirri Basla', 'Balat Srar', 'Bes Sallur', 'Bar Prala', 'Mil Dwili' and 'Tahti Neml' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2043) |
| R2.11.1 | Filenames of species stay in lowercase | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2045) |
| R2.11.2 | The nsana are written in lowercase, as humans write 'human' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2046) |

## 3. Technical

Requirements about the code of the game.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R3.1 | The code is at <https://github.com/richelbilderbeek/punl> | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L524) |
| R3.2 | Written in Rust, using the Bevy game engine | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L533) |
| R3.3 | Developed using test-driven development: write a minimal test first, commit, confirm that the code is broken, fix the code, confirm that the code works again, then commit and push | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L539) |
| R3.4 | The game finds its levels wherever it is started from, as it finds its images | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L637) |
| R3.5 | The game builds cleanly: building the game and its tests gives no warnings. The CI script that checks the build fails on a warning | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L925) |
| R3.6 | The game runs without warnings | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L736) |
| R3.7 | The code follows the style of the Clippy linter, in the pedantic setting. A CI script checks this | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L931) |
| R3.8 | The game uses continuous integration scripts to assure quality. The requirements for the continuous integration scripts can be found in the section 'Continuous integration' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1847) |
| R3.9 | The Rust crate of the game is `punl` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L158) |
| R3.10 | All graphics are placeholders, that will be replaced by human-created graphics in the future | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L503) |
| R3.11 | All sound effects and music are placeholders, that will be replaced by human-created sound effects and music in the future | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L513) |

## 4. Game

General requirements for the game.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R4.1 | The game has two modes: 'Beginner' and 'Expert'. The game starts in Beginner mode | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L322) |
| R4.2 | The game has three types of game: 'Tutorial', '1 player' and '2 players' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1316) |
| R4.3 | The game tracks how much time is spent in a run. Only time in the levels is counted, i.e. from the moment a first key is pressed to the moment the last key is pressed to touch the finish line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3791) |
| R4.4 | The game supports multiple languages: English, which is the default, and Swedish | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L175) |
| R4.4.1 | The texts of the game are kept in [Fluent](https://projectfluent.org/) files, `assets/locales/<language>/<name>.ftl`: one folder per language, with the same files | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L194) |
| R4.4.1.1 | Each line of a Fluent file holds a key and its text, and the code only uses the keys | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L196) |
| R4.4.1.2 | Every key of the texts exists in every language | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L198) |
| R4.4.2 | All texts of the game are in these files, in every language | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L248), [2](screenshots/2026-12-24_release_0_24/menu_swedish.png) |

## 5. Controls

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R5.1 | By default, the arrow keys move, the up key (the up arrow) makes the player jump and the action key (Space) makes the player do an action | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/controls.rs#L526) |
| R5.1.1 | Holding the action key for three seconds triggers a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4096) |
| R5.2 | Escape goes back to [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4054) |
| R5.3 | Keys are shown as images of keys, not as words: an arrow key as a key with an arrow on it. This is so in the game (such as on [the 'Options' screen](#options-screen) and in the hints of [the main menu](#main-menu)) and on the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/key_text.rs#L282), [2](screenshots/2026-12-24_release_0_24/options.png) |
| R5.4 | In the menu screens and in the game, the control keys are always shown, only as the images of those keys, so that the game can be played well on a tablet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3028), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.4.1 | At the bottom left, the left and right keys are shown next to each other, with the Escape key above these, with some empty vertical space | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3030), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.4.2 | At the bottom right, the up and down keys are shown next to each other, with the action key above these, with some empty vertical space | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3032), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.4.3 | The left, right, up and down keys are at least twice as big as the other keys | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3034), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.4.4 | The keys do not overlap with [the Ardean View](#6-ardean-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3035), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.5 | The controls provide for the game being played on either a regular desktop and a tablet: the symbols of the control keys can be pressed/clicked at all times and do exactly the same as pressing these keys on a keyboard | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3143), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.6 | Whenever a key is active (e.g. the action key is pressed or clicked), this is made visible by highlighting that key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4136) |
| R5.7 | There is no key for running, i.e. the player character cannot run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2956) |
| R5.8 | On a PC, the game can be controlled by keyboard, mouse and gamepad | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2838) |

## 6. Ardean View

[![The Ardean View](screenshots/2026-12-21_screens/ardean_view.png){ width="384" }](screenshots/2026-12-21_screens/ardean_view.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R6.1 | The twist of the game is the Ardean View, which shows the 1D view that a 2D character has of the world | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L923), [2](images/home_ardean_view.png) |
| R6.2 | The Ardean View is inspired by the book 'The Planiverse' by A.K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1006) |
| R6.3 | The Ardean View is the only view, unless (1) the player uses a flashbang, or (2) [the 2D view](#7-the-2d-view) is shown in [developer mode](#20-developer-mode) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2134), [2](images/how_to_play_flashbang.png) |
| R6.4 | The Ardean View is a circle around the character, as big as fits on the screen, drawn over [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L871), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R6.5 | The circle is 20 pixels thick. In the Ardean View, it is visible whether the player has thick skin: the view of a player with thick skin is twice as thick | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L883), [2](screenshots/2026-12-21_screens/ardean_view.png) |
| R6.6 | At each angle, the circle shows the color of the outline of the first block that the character sees in that direction. The character cannot look behind anything | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L818), [2](images/how_to_play_ardean_view.png) |
| R6.7 | The Ardean View shows the lighter color when it sees a horizontal outline, and the darker color when it sees a vertical outline | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L980), [2](images/how_to_play_ardean_view.png) |
| R6.8 | The Ardean View sees the outlines of enemies as they are drawn, at any angle. A slanted line has a color between the lighter and the darker color: the steeper the line, the darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1052), [2](images/how_to_play_ardean_view.png) |
| R6.9 | The Ardean View sees enemies and power-ups too, with the same rules as tiles. Enemies and power-ups are only shown as images in [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L999), [2](images/how_to_play_ardean_view.png) |
| R6.10 | The Ardean View updates when the character moves | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L941) |
| R6.11 | Whatever the zoom, the character sees 13 blocks far in all directions in the Ardean View, so that, in the menu screens, it also sees the enemies in the corners of the room | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1147) |
| R6.12 | How far the player can see is called 1 Ardean Distance, or 1 AD for short | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1285) |
| R6.13 | The Ardean View shows the position of the sun, when the sun is in view | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L707), [2](screenshots/2026-12-26_release_0_32/sun.png) |

## 7. The 2D View

The 2D view shows the level as it is: the view of a regular 2D platform game.

[![The 2D view](images/two_d_view.png){ width="384" }](images/two_d_view.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R7.1 | The 2D view shows the level as a regular 2D platform game would: its blocks, the players, the enemies and the items as their sprites | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4161), [2](images/two_d_view.png) |
| R7.1.1 | The 2D view is shown in [developer mode](#20-developer-mode) (with F1), after triggering a flashbang, after dying, and while a level is cleared | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4163), [2](images/two_d_view.png) |
| R7.1.2 | When the 2D view is not shown, only [the Ardean View](#6-ardean-view) is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4165), [2](images/two_d_view.png) |
| R7.2 | The 2D view is shown at the zoom in which the screen is around 20 blocks wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2071), [2](images/two_d_view.png) |
| R7.2.1 | When the 2D view is hidden, the zoom is set back, so that the player is half the screen tall | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2072), [2](images/two_d_view.png) |
| R7.2.2 | The zoom of the 2D view is the same wherever the 2D view is shown: in the menu, in the game or elsewhere | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2074), [2](images/two_d_view.png) |
| R7.3 | The 2D view shows a different version of the sprites. These 2D view sprites have the same outline, but do have features on the insides | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1952), [2](screenshots/2026-12-26_release_0_31/sprites_2d.png) |
| R7.3.1 | On every screen, also in the 'Opening sequence', the insides of the main character are only shown when the 2D view is shown, such as after a flashbang or in 2D view mode. Otherwise, the main character is shown as its outline only | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1889) |

## 8. Sprites

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R8.1 | The images are SVG files, with placeholder outlines of the characters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L500), [2](sprites/player_1.svg) |
| R8.2 | For [the Ardean View](#6-ardean-view), every sprite and tile is only an outline, without lines inside it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L712), [2](sprites/harmless_walker.svg) |
| R8.2.1 | For [the 2D View](#7-the-2d-view), every sprite in [the Ardean View](#6-ardean-view) has a version with its internals having features as well | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1234), [2](sprites_2d/player_1.svg) |
| R8.2.2 | The insides of a 2D View sprite resemble the insides of what it shows. For example, all animals have muscles and organs, and a walker enemy has three compartments, separated by harder bone-like tissue | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1257), [2](sprites_2d/harmless_walker.svg) |
| R8.3 | Vertical lines are always darker than horizontal lines, in every sprite and tile, as vertical lines are more dangerous: these indicate cliffs. The steeper a line, the darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L683), [2](sprites/aggressive_floater.svg) |
| R8.4 | The players and the power-ups (the cross and the extra life) are original outlines of lines at any angle and curves, darker when steeper, as enemies are. [The Ardean View](#6-ardean-view) sees the outlines of power-ups as they are drawn | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L882), [2](sprites/cross.svg) |
| R8.5 | As the game is a true 2D game, sprites can never overlap, as there is no third spatial dimension. The exception to this rule is when this rule hurts gameplay too much | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/physics.rs#L567) |
| R8.6 | The shrine of Dahl Radam cannot be walked through, neither by players nor the enemy. Instead, they either bounce against it and/or have to travel over it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L317) |
| R8.7 | All sprite outlines are drawn such that they are maximally distinguishable in [the Ardean View](#6-ardean-view), using the full color of the rainbow | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L330) |
| R8.8 | Pieces of enemy sprite outlines that are dangerous to the player are brightly colored, in magenta, red or orange | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L373), [2](sprites/aggressive_walker.svg) |
| R8.9 | Pieces of enemy sprite outlines that are harmless to the player are brightly colored, in green or cyan | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L387), [2](sprites/harmless_floater.svg) |
| R8.10 | Neutral mobs have sprite outlines that are less bright, with the exception of the nsana | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L407), [2](sprites/ra_nifid.svg) |
| R8.11 | The sprite outlines of nsana are brightly colored blue | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L418), [2](sprites/nsana.svg) |

## 9. The player

[![player_1](sprites/player_1.svg){ width="48" }](sprites/player_1.svg) [![player_2](sprites/player_2.svg){ width="48" }](sprites/player_2.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R9.1 | A player is an nsana: 1 block wide and 2 blocks high, with 2 legs and 4 arms, 2 arms at each side | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3511), [2](sprites/player_1.svg) |
| R9.2 | The game is zoomed in so that the player fills half of the screen's height | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3503), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R9.3 | The player is always in the center of the screen, and can move left and right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3360), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R9.4 | At the start of a level there is an invisible wall, so that neither the player nor enemies can fall off the level at its left side | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3324) |
| R9.5 | The outline of the player looks like the continuous track of a tank, with long parts of alternating colors | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2995), [2](sprites/player_1.svg) |
| R9.5.1 | When the player moves to the right, the track rotates clockwise; to the left, counter-clockwise, so that the player seems to drive itself | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2997), [2](sprites/player_1.svg) |
| R9.5.2 | When the player moves 10 pixels to the right, its outline moves 10 pixels clockwise | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2999), [2](sprites/player_1.svg) |
| R9.6 | The player sprite never overlaps with an enemy sprite: the player bounces off an enemy. The only exception is when an enemy stabs the player with a spike | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L546) |
| R9.7 | The player can push a walker enemy, by walking against a side of it without a spike. This way, the player can push a walker enemy into a lower area. A walker enemy that falls into quicksand sinks into it, and dies when its head is under the quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3251) |
| R9.8 | A player starts with 3 lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/players.rs#L127) |
| R9.9 | When the player touches an extra life, the player gets one more life, with a sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2755) |
| R9.10 | When the player touches a cross, the player gets thick skin, with a 1 second sound effect: its sprite keeps the same size, but its outline is twice as thick. A player can only get thick skin once | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2796) |
| R9.11 | When a player with thick skin is hit, the player loses its thick skin and is invincible for 5 seconds, with a 1 second sound effect. The player sprite flickers while invincible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3740) |
| R9.12 | When a player finishes a level with thick skin, the player starts the next level with thick skin too | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3223) |
| R9.13 | Like all nsana, the main character too ducks for other characters to pass: when the player walks west into an nsana, the player lies down, two blocks wide and one block high, and the nsana walks east over it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L432) |
| R9.13.1 | When the main character ducks, all it can do is wait or use a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L435) |
| R9.13.2 | When the nsana has passed, the main character stands up again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L436) |
| R9.14 | The player can hold a balloon with 1 arm, as in the 'Opening sequence' [![player_1_balloon](sprites/player_1_balloon.svg){ width="24" }](sprites/player_1_balloon.svg) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L752) |

## 10. Blocks

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.1 | Different tiles have different colors, to distinguish them, apart from the crates of the second kind, of which the contents are a surprise | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L659) |

### Crates

A crate is left there by the inhabitants of Arde. What is inside is a surprise until it is opened.

[![question_up](sprites/tiles/question_up.svg){ width="48" }](sprites/tiles/question_up.svg) [![question_up](sprites/design_tiles/question_up.svg){ width="48" }](sprites/design_tiles/question_up.svg) [![power_up_block_up](sprites/design_tiles/power_up_block_up.svg){ width="48" }](sprites/design_tiles/power_up_block_up.svg) [![extra_life_block_up](sprites/design_tiles/extra_life_block_up.svg){ width="48" }](sprites/design_tiles/extra_life_block_up.svg) [![flashbang_block_up](sprites/design_tiles/flashbang_block_up.svg){ width="48" }](sprites/design_tiles/flashbang_block_up.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.2 | A crate is in the ground. The player opens it by standing on it and pressing Down, after which it turns into a ground block, and its item appears above it. Jumping does not open it. A crate does one of these things: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2571) |
| R10.2.1 | turn into a ground block, without an item | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2656) |
| R10.2.2 | create a cross | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2664) |
| R10.2.3 | create an extra life | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2672) |
| R10.2.4 | create a flashbang. Its tile is `flashbang_block_up`, see 'Flashbang' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2679) |
| R10.2.5 | every level has crates in its ground, among which crates that do each of these things. Their tiles are `question_up`, `power_up_block_up`, `extra_life_block_up` and `flashbang_block_up` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1210) |
| R10.2.6 | a crate only shows a line at its top: a simple horizontal dark-yellow line, one block wide. The rest of it is in the ground, hidden from [the 2D view](#7-the-2d-view). It always has a regular ground block at its left and at its right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1129) |
| R10.2.7 | all crates look the same: what is inside a crate is a surprise to the player until opening it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1104) |
| R10.2.8 | a crate that creates a cross is not opened when the player already has thick skin. It can be opened once the player has lost its thick skin | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2703) |

### Quicksand

[![quicksand](sprites/tiles/quicksand.svg){ width="48" }](sprites/tiles/quicksand.svg) [![quicksand](sprites/design_tiles/quicksand.svg){ width="48" }](sprites/design_tiles/quicksand.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.3 | Instead of pits, a level has patches of quicksand, two blocks deep, under a firm-looking crust | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1393) |
| R10.3.1 | Due to the way quicksand comes to be, from water that is trapped in a hollow, quicksand is at the same height as the regular ground blocks around it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1421), [2](screenshots/2026-12-25_release_0_28/quicksand.png) |
| R10.3.2 | The sprite of quicksand reflects quicksand in a 2D world: only its top line is visible. The top line is not perfectly straight, but has a subtle wobble, due to the nature of quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1143), [2](sprites/tiles/quicksand.svg) |
| R10.3.3 | Unlike lava, quicksand does not kill the player that touches it: the player sinks slowly into it and cannot jump out of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1395) |
| R10.3.4 | The player dies when its head is under the quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1397) |

### Water

[![water](sprites/tiles/water.svg){ width="48" }](sprites/tiles/water.svg) [![water](sprites/design_tiles/water.svg){ width="48" }](sprites/design_tiles/water.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.4 | Some lower areas hold water instead of quicksand. The player can walk through water | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1455) |

### Edges of lower areas

[![pit_edge](sprites/tiles/pit_edge.svg){ width="48" }](sprites/tiles/pit_edge.svg) [![pit_edge](sprites/design_tiles/pit_edge.svg){ width="48" }](sprites/design_tiles/pit_edge.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.5 | The ground blocks at the edges of a lower area are `pit_edge` blocks: these look the same as regular ground blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1471) |
| R10.5.1 | A walker enemy turns around at the edge of a `pit_edge` block, instead of walking into the lower area | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1473) |
| R10.5.2 | Walker enemies do walk down stairs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1475) |

### Ground

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.6 | The ground is shown as its outline only, not its insides: a ground block shows a line only at its sides where there is no ground next to it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L540), [2](images/two_d_view.png) |
| R10.6.1 | The horizontal lines of the ground are white, its vertical lines are grey | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1254), [2](images/two_d_view.png) |
| R10.6.2 | For example, a ground block with ground at its left, right and below shows only a line at its top | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L542), [2](images/two_d_view.png) |
| R10.6.3 | The sides of the level and what is below the level count as ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L544), [2](images/two_d_view.png) |
| R10.7 | There are ground blocks and brick blocks that serve as the main blocks for the player to walk on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1279) |
| R10.7.1 | A brick block is identical to a ground block, except that it is red | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1297), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R10.7.2 | Brick blocks are only used in levels 4 and 6, where the player enters and leaves the flat part of the mountain | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1331), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R10.7.2.1 | The brick blocks are the remnants of a dam that the citizens of each side tried to build, which has been knocked over: there are many bricks that the player walks over where the slope goes over into the flat part | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1333), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R10.8 | There are no blocks that float in the air | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1085) |

### Houses

[![closed_door_stairs](sprites/tiles/closed_door_stairs.svg){ width="48" }](sprites/tiles/closed_door_stairs.svg) [![closed_door](sprites/tiles/closed_door.svg){ width="48" }](sprites/tiles/closed_door.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.9 | A closed door marks a house, under the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1651), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R10.9.1 | the first and the last level are in cities, and have at least 10 closed doors. The second and the one-but-last level have 5 closed doors | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1711) |
| R10.9.2 | the left half of a closed door, `closed_door_stairs`, is a swing stairs: it looks like a stairs of at least 3 steps, swung flat: as a stairs going up to the door, rotated 45 degrees clockwise, so that the staircase is horizontal | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1601), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R10.9.2.1 | the right half of a closed door, `closed_door`, is the door, between the swing stairs and the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1604), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R10.9.3 | A closed door lies in the ground and is two blocks wide: a horizontal stairs (`closed_door_stairs`) and the closed door itself (`closed_door`), both white, with a regular ground block at its left and at its right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1652), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R10.9.4 | A closed door has no line at its top, so that it does not look as if there is ground on top of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1655), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R10.9.5 | The player can walk over a closed door | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1657), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R10.10 | Levels 1, 4 and 7 each have one key of a house, in a crate in the ground. Other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L654) |
| R10.11 | A player that opens a key crate gets its key, and keeps it when dying. Each level gives a player only one key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L669) |
| R10.12 | With a key, [the 2D view](#7-the-2d-view) shows the houses below the closed doors. Without a key, it does not | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L695) |
| R10.13 | A house has at least two floors, each 3 blocks high: small and family houses have 2, city houses 3. Houses are 4, 7 or 11 blocks wide, and never overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L722) |
| R10.14 | With 3 keys, a player enters a house by standing on its door and pressing Down. The game then shows [the 2D view](#7-the-2d-view) and waits. After 6 seconds inside, the player walks back up to its door. With fewer keys, the player cannot enter | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L750) |
| R10.15 | The first house that a player enters in a level gives an extra life. Other houses, and a house entered before, tell a story about Arde | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L785) |
| R10.16 | A house never overlaps with anything else below ground, such as quicksand, water, a pit or a plant: around its room is only ground. A house that would, is smaller or deeper, with a longer staircase | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L806) |
| R10.17 | When a player finds a key, the sound of a key turning in a lock is played. A crate that gives no new key makes no such sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L876) |
| R10.18 | A city house, 11 blocks wide, is only below ground where there is a city: in the city levels, levels 1, 4, 8 and 9. Elsewhere, houses are small or family houses | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L858) |
| R10.19 | A player that enters a house walks down its stairs to its lowest floor, and is inside the house, which is big enough for it. The extra life or the story only appear once the player is inside | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L918) |
| R10.20 | A house has one straight flight of stairs, from its door down to the left, with 2 blocks of headroom, into the top floor of the house, which lies to the left of its door | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L953) |
| R10.21 | Both halves of a door are open while a player is on its way into its house, in it, or on its way out | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L987) |
| R10.22 | In [the 2D view](#7-the-2d-view), the sun does not shine below the level, where a deep house can be | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L768) |
| R10.23 | The floors of a house are joined by swing stairs, that a player walks down, floor by floor | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1012) |
| R10.24 | The stairs inside a house swing: they are down while a player walks into or out of the house, else they are swung up against the ceiling | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1042) |
| R10.25 | In a house, furniture is folded into the floor and other things hang on the side walls, so that nothing on a floor blocks the way | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1070) |


## 11. Power-ups

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.1 | Power-ups are never shown on-screen. There are three types of power-ups: crosses, flashbangs and extra lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2628) |

### The cross

[![cross](sprites/cross.svg){ width="48" }](sprites/cross.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.2 | Like the player, the cross is colored in alternating reds. The cross does not move | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2390), [2](sprites/cross.svg) |
| R11.3 | The cross, [`cross.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/sprites/cross.svg), is the outline of a cross: a vertical and a horizontal bar that cross in the middle, of the same size as a block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L954), [2](sprites/cross.svg) |

### Extra life

[![extra_life](sprites/extra_life.svg){ width="48" }](sprites/extra_life.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.4 | The extra life, [`extra_life.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/sprites/extra_life.svg), is a heart in greens, that is stationary | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2738), [2](sprites/extra_life.svg) |

### Flashbang

[![flashbang](sprites/flashbang.svg){ width="48" }](sprites/flashbang.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.5 | In Beginner mode, a player starts with 3 flashbangs. In Expert mode, the player has no flashbangs and cannot pick up flashbangs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L330) |
| R11.6 | A crate with a flashbang creates a flashbang. A player in Beginner mode that touches a flashbang gets one more flashbang. Each level has 2 crates with a flashbang, of the second kind, in its ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L363) |
| R11.6.1 | In Expert mode, crates with a flashbang are not opened | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2718) |
| R11.7 | A flashbang is triggered by holding the action key for 3 seconds, in the game and in any menu | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L413) |
| R11.7.1 | when a flashbang is triggered, a sound is played and the screen flashes white, after which [the 2D view](#7-the-2d-view) is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L484), [2](screenshots/2026-12-23_release_0_21/flashbang.png) |
| R11.7.2 | a flashbang can also be triggered in [the 'About' screen](#about-screen), as in [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L517) |
| R11.7.3 | When a flashbang is triggered, [the 2D view](#7-the-2d-view) is shown for 5 seconds, after which it fades out gradually, in 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L415) |
| R11.7.4 | In the game, triggering a flashbang uses it up | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L417) |
| R11.7.5 | A player without flashbangs cannot trigger a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L418) |

## 12. Enemies

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.1 | Every enemy is an outline of lines at any angle and curves. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L998), [2](sprites/aggressive_walker.svg) |
| R12.2 | A sound effect is played when the player jumps on an enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3537) |
| R12.3 | The outline of an enemy that walks (not one that flies, floats or swims) moves like the player's track: clockwise when it goes right, counter-clockwise when it goes left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L806) |
| R12.4 | There are 20 enemies each with a unique combination of features | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L838) |
| R12.5 | Sprites never overlap: enemies cannot walk through blocks, enemies nor power-ups. When an enemy walks into a block, it turns around: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L168) |
| R12.5.1 | an enemy that bumps into a power-up bounces back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L188) |
| R12.5.2 | when a walker enemy bumps into a bouncing enemy, the walker enemy turns around. Their sprites do not overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L220) |
| R12.5.3 | walker enemies that meet do not bounce back from each other | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L640) |
| R12.5.3.1 | As is the custom of Arde, when two walkers meet, one walker lies down and the other walks over it: the stronger walker, with more spikes, lies down to let the weaker pass | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L641) |
| R12.5.3.2 | When two walkers that meet are equally strong, the walker going down (towards the edges of the continent, where it is lower) lies down, as the walker going up already has the tougher walk | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L644) |
| R12.5.3.3 | When the other has passed, the walker that lay down stands up again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L647) |
| R12.5.4 | whenever a compartment with a spike is touched by the player, for 200 ms, a spike is drawn that extrudes from that compartment | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/spikes.rs#L296), [2](sprites/spike_up.svg) |
| R12.5.4.1 | This is one of the few exceptions where sprites may overlap: when the player and a spike overlap, it is clear that the player is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/spikes.rs#L298), [2](sprites/spike_up.svg) |
| R12.5.5 | a spike unfolds as in the physiology of [issue #1](https://github.com/richelbilderbeek/punl/issues/1): first muscles pull the red shell of the compartment open, then purple muscles push out the folded, zigzag spike until it is straight, after which the spike folds back again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/spikes.rs#L365) |
| R12.6 | Each level introduces two or more new types of enemy, as in Table 1. Level 4, the first on Dahl Radam, introduces the bes_sallur. A level has no enemies of a type that a later level introduces. A plant_enemy is in its block in the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L923) |
| R12.7 | In each level, at least 1 in 4 enemies is of a newly introduced type | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L943) |
| R12.8 | The number of enemies goes up by 1 per level: level 1 has 6 enemies, level 2 has 7 enemies, etc. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L955) |
| R12.8.1 | a level never has more than 2 walker enemies per 40 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L982) |
| R12.8.2 | a level never has more than 1 floating enemy per 60 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L998) |
| R12.8.3 | a level never has more than 1 bouncing enemy per 40 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1010) |
| R12.9 | The requirements and the documentation of the code show which enemies are introduced at which level, in 'Table 1: which enemies are introduced at which level' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1060) |
| R12.9.1 | Table 1 has the columns 'Level', 'Enemy name' (linking to the sprite) and 'Enemy sprite' (linking to the sprite) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1062) |
| R12.9.2 | For levels that introduce more new enemies, Table 1 shows all of these | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1064) |

Table 1: which enemies are introduced at which level

| Level | Enemy name | Enemy sprite |
|-------|------------|--------------|
| 1 | [Harmless walker](sprites/harmless_walker.svg), [Plant enemy](sprites/plant_enemy.svg) | [<img src="sprites/harmless_walker.svg" alt="harmless_walker" width="48">](sprites/harmless_walker.svg) [<img src="sprites/plant_enemy.svg" alt="plant_enemy" width="48">](sprites/plant_enemy.svg) |
| 2 | [Harmless floater](sprites/harmless_floater.svg), [Forward walker](sprites/forward_walker.svg) | [<img src="sprites/harmless_floater.svg" alt="harmless_floater" width="48">](sprites/harmless_floater.svg) [<img src="sprites/forward_walker.svg" alt="forward_walker" width="48">](sprites/forward_walker.svg) |
| 3 | [Harmless bouncer](sprites/harmless_bouncer.svg), [Forward floater](sprites/forward_floater.svg), [Tahti Neml](sprites/tahti_neml.svg) | [<img src="sprites/harmless_bouncer.svg" alt="harmless_bouncer" width="48">](sprites/harmless_bouncer.svg) [<img src="sprites/forward_floater.svg" alt="forward_floater" width="48">](sprites/forward_floater.svg) [<img src="sprites/tahti_neml.svg" alt="tahti_neml" width="48">](sprites/tahti_neml.svg) |
| 4 | [Bes Sallur](sprites/bes_sallur.svg), [Forward bouncer](sprites/forward_bouncer.svg) | [<img src="sprites/bes_sallur.svg" alt="bes_sallur" width="48">](sprites/bes_sallur.svg) [<img src="sprites/forward_bouncer.svg" alt="forward_bouncer" width="48">](sprites/forward_bouncer.svg) |
| 5 | [Balat Srar](sprites/balat_srar.svg), [Horizontal walker](sprites/horizontal_walker.svg) | [<img src="sprites/balat_srar.svg" alt="balat_srar" width="48">](sprites/balat_srar.svg) [<img src="sprites/horizontal_walker.svg" alt="horizontal_walker" width="48">](sprites/horizontal_walker.svg) |
| 6 | [Downward floater](sprites/downward_floater.svg), [Downward bouncer](sprites/downward_bouncer.svg), [Mil Dwili](sprites/mil_dwili.svg) | [<img src="sprites/downward_floater.svg" alt="downward_floater" width="48">](sprites/downward_floater.svg) [<img src="sprites/downward_bouncer.svg" alt="downward_bouncer" width="48">](sprites/downward_bouncer.svg) [<img src="sprites/mil_dwili.svg" alt="mil_dwili" width="48">](sprites/mil_dwili.svg) |
| 7 | [Upwards walker](sprites/upwards_walker.svg), [Upwards floater](sprites/upwards_floater.svg) | [<img src="sprites/upwards_walker.svg" alt="upwards_walker" width="48">](sprites/upwards_walker.svg) [<img src="sprites/upwards_floater.svg" alt="upwards_floater" width="48">](sprites/upwards_floater.svg) |
| 8 | [Upwards bouncer](sprites/upwards_bouncer.svg), [Aggressive walker](sprites/aggressive_walker.svg) | [<img src="sprites/upwards_bouncer.svg" alt="upwards_bouncer" width="48">](sprites/upwards_bouncer.svg) [<img src="sprites/aggressive_walker.svg" alt="aggressive_walker" width="48">](sprites/aggressive_walker.svg) |
| 9 | [Aggressive floater](sprites/aggressive_floater.svg), [Aggressive bouncer](sprites/aggressive_bouncer.svg) | [<img src="sprites/aggressive_floater.svg" alt="aggressive_floater" width="48">](sprites/aggressive_floater.svg) [<img src="sprites/aggressive_bouncer.svg" alt="aggressive_bouncer" width="48">](sprites/aggressive_bouncer.svg) |

### Walker enemies

[![harmless_walker](sprites/harmless_walker.svg){ width="48" }](sprites/harmless_walker.svg) [![forward_walker](sprites/forward_walker.svg){ width="48" }](sprites/forward_walker.svg) [![horizontal_walker](sprites/horizontal_walker.svg){ width="48" }](sprites/horizontal_walker.svg) [![upwards_walker](sprites/upwards_walker.svg){ width="48" }](sprites/upwards_walker.svg) [![aggressive_walker](sprites/aggressive_walker.svg){ width="48" }](sprites/aggressive_walker.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.10 | There are 5 types of walker enemies. A walker enemy walks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L316) |
| R12.10.1 | all walker enemies look like half a circle, half a block high and one block wide, with the flat side at their bottom | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L335), [2](sprites/aggressive_walker.svg) |
| R12.10.2 | a walker enemy has three compartments, like 3 pie pieces over the half circle: one at its back, one in its center and one at its front | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L366), [2](sprites/aggressive_walker.svg) |
| R12.10.2.1 | Each compartment of a walker enemy has a spike, or not | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L368), [2](sprites/aggressive_walker.svg) |
| R12.10.2.2 | The outside of a compartment of a walker enemy with a spike is red, the outside of a compartment without a spike is green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L369), [2](sprites/aggressive_walker.svg) |
| R12.10.2.3 | A walker enemy stabs with its spikes: a spike at the back or front stabs horizontally, a spike in the center stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L371), [2](sprites/aggressive_walker.svg) |
| R12.10.2.4 | The player that touches a spike of a walker enemy is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L373), [2](sprites/aggressive_walker.svg) |
| R12.10.2.5 | A walker enemy that does not stab upwards can be jumped on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L374), [2](sprites/aggressive_walker.svg) |
| R12.10.3 | all red parts of a walker enemy are of the same red, not lighter or darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L442), [2](sprites/aggressive_walker.svg) |
| R12.11 | The types of walker enemies, by their spikes: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L520) |
| R12.11.1 | the harmless_walker has no spikes. It does not harm the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L536), [2](sprites/harmless_walker.svg) |
| R12.11.2 | the forward_walker only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L674), [2](sprites/forward_walker.svg) |
| R12.11.3 | the horizontal_walker has a spike at its front and back, and stabs in both horizontal directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L683), [2](sprites/horizontal_walker.svg) |
| R12.11.4 | the upwards_walker only has a spike in its center, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L693), [2](sprites/upwards_walker.svg) |
| R12.11.5 | the aggressive_walker has all three spikes, and stabs horizontally and upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L702), [2](sprites/aggressive_walker.svg) |
| R12.11.6 | the aggressive_walker has a red underside | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L455), [2](sprites/aggressive_walker.svg) |

### plant_enemy

[![plant_enemy](sprites/plant_enemy.svg){ width="48" }](sprites/plant_enemy.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.12 | A plant enemy is always visible, also when it hides in the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2451), [2](screenshots/2026-12-23_release_0_20/cactus.png) |
| R12.13 | A plant enemy lives in a `plant_enemy` block in the ground, between two regular ground blocks. There are no pipes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L144) |
| R12.13.1 | the outline of a plant_enemy never overlaps with its surroundings: the vertical lines of its block in the ground are at the sides of that block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L193) |
| R12.13.2 | a plant_enemy that comes out of the ground never overlaps with an enemy: an enemy on top of it is pushed upwards by the plant | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2507) |
| R12.13.3 | an enemy that walks into a plant_enemy turns around | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2527) |
| R12.13.4 | a plant_enemy is 1 block wide and 2 blocks high, and looks like a cactus on a short stem, that is mostly spiky | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L231), [2](sprites/plant_enemy.svg) |
| R12.13.5 | A plant enemy hides in the ground for 2 seconds, rises out of it in 1 second, stays up for 1 second, then goes back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L146) |
| R12.13.6 | A plant enemy does not come out while the player is next to or on its block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L148) |
| R12.13.7 | A plant enemy cannot be jumped on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L149) |

### Balat Srar

[![balat_srar](sprites/balat_srar.svg){ width="48" }](sprites/balat_srar.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.14 | A Balat Srar is an animal in a shell that lives at the bottom of the sea, as in the book: it lies still on the bottom of the water of a lower area | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L867), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.1 | a Balat Srar is completely submerged in water: it lies on the bottom of a lower area with water, which is three blocks deep | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L918), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.2 | the first time the player touches a Balat Srar, the player gets energy: the player walks 50% faster for 30 seconds. A Balat Srar gives its energy once | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1379) |
| R12.14.3 | when a Balat Srar gives its energy, it also triggers a flashbang: [the 2D view](#7-the-2d-view) is shown for 30 seconds, of which it fades out in the last 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1403) |
| R12.14.3.1 | The flashbang of a Balat Srar does not use up a flashbang of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1405) |
| R12.14.3.2 | In Expert mode, a Balat Srar gives no flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1406) |
| R12.14.4 | As in the book, a Balat Srar looks like a long leaf, lying down: two blocks wide and one block high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L869), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.5 | A Balat Srar is a neutral mob: when the player touches it, nothing happens | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L871), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.6 | As with nearly everything in a 2D world, the sprites of the player and a Balat Srar never overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L872), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |

### Floating enemies

[![harmless_floater](sprites/harmless_floater.svg){ width="48" }](sprites/harmless_floater.svg) [![forward_floater](sprites/forward_floater.svg){ width="48" }](sprites/forward_floater.svg) [![downward_floater](sprites/downward_floater.svg){ width="48" }](sprites/downward_floater.svg) [![upwards_floater](sprites/upwards_floater.svg){ width="48" }](sprites/upwards_floater.svg) [![aggressive_floater](sprites/aggressive_floater.svg){ width="48" }](sprites/aggressive_floater.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.15 | There are 5 types of floating enemies. A floating enemy floats through the air, as a squid swims: it sinks slowly, then darts up towards the player. Its front is at the side of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L825) |
| R12.15.1 | all floating enemies look like a circle, one block wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L170), [2](sprites/aggressive_floater.svg) |
| R12.15.2 | a floating enemy has 4 compartments, like 4 pie pieces of the circle: at its top, front, bottom and back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L186), [2](sprites/aggressive_floater.svg) |
| R12.15.2.1 | Each compartment of a floating enemy has a spike, or not | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L188), [2](sprites/aggressive_floater.svg) |
| R12.15.2.2 | The outside of a compartment of a floating enemy with a spike is magenta, the outside of a compartment without a spike is green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L189), [2](sprites/aggressive_floater.svg) |
| R12.15.2.3 | The player that touches a compartment of a floating enemy with a spike is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L191), [2](sprites/aggressive_floater.svg) |
| R12.15.2.4 | The player that jumps on a compartment of a floating enemy without a spike kills the floating enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L193), [2](sprites/aggressive_floater.svg) |
| R12.15.3 | the harmless_floater has no spikes. It does not harm the player. It is completely green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L239), [2](sprites/harmless_floater.svg) |
| R12.15.4 | the forward_floater only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L252), [2](sprites/forward_floater.svg) |
| R12.15.5 | the downward_floater only has a spike at its bottom, that stabs downwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L261), [2](sprites/downward_floater.svg) |
| R12.15.6 | the upwards_floater only has a spike at its top, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L270), [2](sprites/upwards_floater.svg) |
| R12.15.7 | the aggressive_floater has all four spikes, and stabs in all horizontal and vertical directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L279), [2](sprites/aggressive_floater.svg) |
| R12.15.8 | a floating enemy always has at least 1 empty block under it: it does not sink lower than that | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1231) |

### Bouncing enemies

[![harmless_bouncer](sprites/harmless_bouncer.svg){ width="48" }](sprites/harmless_bouncer.svg) [![forward_bouncer](sprites/forward_bouncer.svg){ width="48" }](sprites/forward_bouncer.svg) [![downward_bouncer](sprites/downward_bouncer.svg){ width="48" }](sprites/downward_bouncer.svg) [![upwards_bouncer](sprites/upwards_bouncer.svg){ width="48" }](sprites/upwards_bouncer.svg) [![aggressive_bouncer](sprites/aggressive_bouncer.svg){ width="48" }](sprites/aggressive_bouncer.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.16 | There are 5 types of bouncing enemies. A bouncing enemy does not walk: it stays where it is, and jumps up 3 blocks high, again and again. Its front is at the side of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1252) |
| R12.16.1 | all bouncing enemies look like half an ellipse, with the flat side at the bottom, one block wide and one block high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L199), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2 | a bouncing enemy has 4 compartments, as a floating enemy: at its top, front, bottom (its flat side) and back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L228), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2.1 | The outside of a compartment of a bouncing enemy with a spike is magenta, the outside of a compartment without a spike is green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L230), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2.2 | The player that touches a compartment of a bouncing enemy with a spike is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L232), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2.3 | The player that jumps on a compartment of a bouncing enemy without a spike kills the bouncing enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L234), [2](sprites/aggressive_bouncer.svg) |
| R12.16.3 | the harmless_bouncer has no spikes. It does not harm the player. It is completely green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L285), [2](sprites/harmless_bouncer.svg) |
| R12.16.4 | the forward_bouncer only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L298), [2](sprites/forward_bouncer.svg) |
| R12.16.5 | the downward_bouncer only has a spike at its bottom, that stabs downwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L307), [2](sprites/downward_bouncer.svg) |
| R12.16.6 | the upwards_bouncer only has a spike at its top, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L316), [2](sprites/upwards_bouncer.svg) |
| R12.16.7 | the aggressive_bouncer has all four spikes, and stabs in all horizontal and vertical directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L325), [2](sprites/aggressive_bouncer.svg) |

### Bes Sallur

[![bes_sallur](sprites/bes_sallur.svg){ width="192" }](sprites/bes_sallur.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.17 | A Bes Sallur is a dangerous snake, with a head of one block and a body of five blocks, that lives on Dahl Radam, as in the book | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L789), [2](screenshots/2026-12-23_release_0_23/bes_sallur.png) |
| R12.17.1 | when the player walks over its pit, a Bes Sallur bursts up out of the ground, to trap the player between its head and its tail, as in the book: after 0.3 seconds, it rises until it lies on top of the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1168), [2](images/arde_rain.png) |
| R12.17.1.1 | Touching a Bes Sallur that has burst up hurts the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1171), [2](images/arde_rain.png) |
| R12.17.1.2 | After 3 seconds, a Bes Sallur that has burst up slides back under the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1172), [2](images/arde_rain.png) |
| R12.17.2 | The Bes Sallur hunting animation does not pass/teleport through ground blocks: the loose gravel above its pit opens while it is up, and closes when it is back under the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1127) |
| R12.17.3 | Levels 4 to 6 each have 2 Bes Sallur | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L791), [2](screenshots/2026-12-23_release_0_23/bes_sallur.png) |
| R12.17.4 | A Bes Sallur hides under loose gravel: it lies horizontally in a pit of 6 blocks wide and 1 block deep, under the ground, so that the player can walk over it without seeing it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L792), [2](screenshots/2026-12-23_release_0_23/bes_sallur.png) |

### nsana

[![nsana](sprites/nsana.svg){ width="24" }](sprites/nsana.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.18 | Besides the players, there are other nsana in the game: neutral mobs, that have the same outline as the player, as the player is an nsana too, but in blues | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1791), [2](screenshots/2026-12-23_release_0_23/nsana.png) |
| R12.18.1 | When the player meets an nsana, they pass each other following the rules of nsana culture, as in Punizla in the book: the one traveling east walks over the one traveling west, who lies down | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L383) |
| R12.18.1.1 | When the player walks east into an nsana, the nsana lies down, two blocks wide and one block high, and the player walks over it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L386) |
| R12.18.1.2 | When the player has passed, the nsana that lay down stands up again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L388) |
| R12.18.1.3 | When the player walks west into an nsana, the player ducks, see R9.13 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L389) |
| R12.18.2 | nsana walk forward until they reach an obstacle or the edge of a pit, after which they turn around | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L338) |
| R12.18.3 | Every level has 1 nsana, apart from the city levels, levels 4 and 8, which have 5 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1793), [2](screenshots/2026-12-23_release_0_23/nsana.png) |
| R12.18.4 | An nsana starts walking to the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1795), [2](screenshots/2026-12-23_release_0_23/nsana.png) |
| R12.18.5 | As sprites never overlap (R8.5), an nsana that meets a walker enemy walks over it, and steps down on the other side | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L299) |

### Bar Prala

[![bar_prala](sprites/bar_prala.svg){ width="48" }](sprites/bar_prala.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.19 | A Bar Prala is a mushroom: a neutral mob that is stationary. Players and enemies bounce off it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L261), [2](screenshots/2026-12-23_release_0_23/bar_prala.png) |
| R12.19.1 | a Bar Prala is only found far away from the cities: level 5, the middle level, has 3 of these, the other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L392) |

### Jirri Basla

[![jirri_basla](sprites/jirri_basla.svg){ width="96" }](sprites/jirri_basla.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.20 | A Jirri Basla is a crop: a neutral mob that is stationary, three blocks wide. Players and enemies walk on top of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L402), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R12.20.1 | Jirri Basla grow in the levels adjacent to the cities, levels 3 and 7, in a crop field of 9 that are all on the same height. The other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L459), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R12.20.2 | Similar to most sprites, a player or enemy sprite never overlaps with a Jirri Basla sprite | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L270) |

### Mil Dwili

[![mil_dwili](sprites/mil_dwili.svg){ width="48" }](sprites/mil_dwili.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.21 | A Mil Dwili is an enemy that floats in the many water pits of Arde. It is 2 blocks wide and 3 blocks high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L964), [2](screenshots/2026-12-25_zoom_and_dev_mode/dev_mode.png) |
| R12.21.1 | The water pits in which a Mil Dwili floats are 6 blocks wide and 5 blocks high. Level 6 introduces the Mil Dwili | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L984), [2](screenshots/2026-12-24_release_0_24/mil_dwili.png) |
| R12.21.2 | When the player is under a Mil Dwili, the Mil Dwili extends its arms and kills the player at once, even when the player has thick skin | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1071), [2](sprites/mil_dwili_striking.svg) |
| R12.21.3 | The Mil Dwili must be visible by the player from land in [the Ardean View](#6-ardean-view). This means that it must be a bit higher than the water level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1018), [2](screenshots/2026-12-26_release_0_31/mil_dwili_seen.png) |
| R12.21.4 | The player can bounce on the upper part of the Mil Dwili | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1047), [2](screenshots/2026-12-25_release_0_25/mil_dwili_above_water.png) |

### Tahti Neml

[![tahti_neml](sprites/tahti_neml.svg){ width="24" }](sprites/tahti_neml.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.22 | A Tahti Neml is an enemy: a small creature that burrows through the ground, as in the book. It is 0.25 by 0.25 blocks. As it burrows, its sprite may overlap with ground blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L208), [2](sprites/tahti_neml.svg) |
| R12.22.1 | When a Tahti Neml moves through the upper layer of the ground, the ground above it shakes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L230) |
| R12.22.2 | When the player moves on shaking ground, the Tahti Neml digs up and tries to attack the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L256) |
| R12.22.3 | When a Tahti Neml touches the player, it injects poison into the player: the player is 50% slower for 30 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L279) |
| R12.22.4 | As the short-tailed shrew on Earth, which it is most similar to, the Tahti Neml mostly lives in the cities, in levels 4 and 8, and a few live in the other levels. Level 3 introduces the Tahti Neml | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L326) |

### Zar Hyet

[![zar_hyet](sprites/zar_hyet.svg){ width="24" }](sprites/zar_hyet.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.23 | A Zar Hyet is a neutral mob with the size of a roundworm: about 0.2 blocks wide and 0.01 blocks high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L117) |
| R12.23.1 | Like the roundworm on Earth, a Zar Hyet walks the ground in levels with rain | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L134) |
| R12.23.2 | Most Zar Hyet are found close to the fields of Jirri Basla | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L173) |
| R12.23.3 | Players and enemies walk over a Zar Hyet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L191) |

### Ilma Kabosh

[![ilma_kabosh](sprites/ilma_kabosh.svg){ width="24" }](sprites/ilma_kabosh.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.24 | An Ilma Kabosh is 0.5 blocks wide and 0.25 blocks high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L709) |

### Kobor Hoot

[![kobor_hoot](sprites/kobor_hoot.svg){ width="24" }](sprites/kobor_hoot.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.25 | A Kobor Hoot is 0.25 x 0.25 blocks big | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L636) |

### Ara Hoot

[![ara_hoot](sprites/ara_hoot.svg){ width="24" }](sprites/ara_hoot.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.26 | An Ara Hoot is 0.25 x 0.25 blocks big | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L646) |

### Ra Nifid

[![ra_nifid](sprites/ra_nifid.svg){ width="24" }](sprites/ra_nifid.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.27 | A Ra Nifid is a neutral mob that does not harm the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L324) |
| R12.27.1 | Ra Nifid are present in the levels outside of the cities | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L347) |
| R12.27.2 | A Ra Nifid is 2 blocks high and 1 block wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L356) |
| R12.27.3 | A Ra Nifid can walk and jump | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ra_nifid.rs#L111) |
| R12.27.4 | A Ra Nifid walks at twice the speed of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ra_nifid.rs#L153) |
| R12.27.5 | A Ra Nifid jumps as high as a player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ra_nifid.rs#L164) |

### Hadmsh Hab

[![hadmsh_hab](sprites/hadmsh_hab.svg){ width="24" }](sprites/hadmsh_hab.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.28 | A Hadmsh Hab is a neutral mob in the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L656) |
| R12.28.1 | A Hadmsh Hab is a mob shown in the 'Opening sequence', as there the main character floats over the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L689) |
| R12.28.2 | A Hadmsh Hab is 1 block wide and 1 block high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L697) |

## 13. Screens

The rules for all screens, then the rules for each screen.

### Menu screens

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.1 | There are three menu screens: [the main menu](#main-menu), the 'About' screen and the 'Options' screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L31), [2](screenshots/2026-12-24_release_0_24/options.png) |
| R13.1.1 | All menu screens show an Ardean View at the same size as in the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L33) |
| R13.1.2 | In each menu screen, the menu items fit within the circle of the Ardean View | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L80), [2](screenshots/2026-12-26_menu_items/menu.png), [3](screenshots/2026-12-26_menu_items/options.png), [4](screenshots/2026-12-26_menu_items/about.png) |
| R13.1.3 | In each menu screen, [the Ardean View](#6-ardean-view) works the same as in the game, except that in a menu screen, the character is invisible and flies | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L34) |
| R13.1.4 | In each menu screen, the player can use a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L516) |
| R13.1.5 | In each menu screen, the player has an infinite amount of flashbangs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L531) |
| R13.1.6 | Each menu screen has its own level, that matches its size, with multiple enemies and friendly mobs that move, so that the Ardean View changes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L58) |
| R13.1.7 | Each menu screen, as in the game, has [the 2D view](#7-the-2d-view) only shown in [developer mode](#20-developer-mode) or when the player uses a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L175) |
| R13.1.8 | The menu screens have no enemies outside their level: the Ardean View shows the enemies of the level only | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L194) |
| R13.1.9 | The menu screens do not display the (infinite) number of flashbangs the player has | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L118) |

### Main menu

[![Main menu](screenshots/2026-12-21_screens/main_menu.png){ width="384" }](screenshots/2026-12-21_screens/main_menu.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.2 | The main menu has 'Start', a list of the types of game ('Tutorial', '1 player' and '2 players'), a list of the modes ('Beginner' and 'Expert'), 'Options', 'About' and 'Quit' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L800), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.3 | In the main menu, the first letter of every button is written in a bold font, to signal to the user that pressing that button means triggering that menu item | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1001), [2](screenshots/2026-12-25_release_0_25/menu.png) |
| R13.3.1 | The texts of the buttons, and so their keys, change with the language: in every language, the first letter of every button is its key, and no two buttons have the same key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1326), [2](screenshots/2026-12-24_release_0_24/menu_swedish.png) |
| R13.3.1.1 | In Swedish, the buttons are 'Starta', 'Träning', '1 spelare', '2 spelare', 'Nybörjare', 'Expert', 'Inställningar', 'Om' and 'Avsluta' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1329), [2](screenshots/2026-12-24_release_0_24/menu_swedish.png) |
| R13.3.2 | To fit on the screen, 'Start', the list of the types of game and the list of the modes are next to each other, with 'Options', 'About' and 'Quit' next to each other below these | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1003), [2](screenshots/2026-12-25_release_0_25/menu.png) |
| R13.4 | The list of the types of game always shows 'Tutorial', '1 player' and '2 players', of which one is chosen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L877), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.1 | The list of the modes always shows 'Beginner' and 'Expert', of which one is chosen. Pressing 'B' or 'E' chooses that mode. Activating an option chooses it. A game is played in the mode that the menu shows | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1237), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.2 | The options of a list are above each other, in a font that is readable at small sizes, three times as small as the font of the buttons, so that the three types of game together are as high as one button | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1267), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.2.1 | The modes use the same font size as the types of game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1270), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.2.2 | The chosen option of a list is shown in bold | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1271), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.3 | At startup, the game type is 'Tutorial' and the game mode is 'Beginner' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1305) |
| R13.4.4 | Pressing 'T', '1' or '2' chooses that type of game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L879), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.5 | The right arrow chooses the next type of game, the left arrow the previous one | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L880), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.6 | Activating an option of a list chooses it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L882), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.5 | With '1 player' or 'Tutorial', the menu shows the sprite of player 1. With '2 players', it shows the sprites of both players | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L715), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.5.1 | The sprites of the players in the menu are in the center of [the Ardean View](#6-ardean-view), with the title above them and the buttons below them, so that these do not overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L717), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.6 | 'Start' starts a game at level 1: for one player with '1 player', for two players with '2 players'. With 'Tutorial', it starts [the tutorial level](#16-tutorial-level), for one player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1069) |
| R13.6.1 | Finishing [the tutorial level](#16-tutorial-level) goes back to the main menu, with '1 player' as the chosen type of game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1105) |
| R13.7 | 'Quit' quits the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1176) |
| R13.8 | In the menu, in English, pressing 'S' starts the game, 'O' shows [the 'Options' screen](#options-screen), 'A' shows [the 'About' screen](#about-screen) and 'Q' or Escape quits the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1151) |
| R13.9 | The first time the menu is shown, the nsana in the center of the screen says 'Tip: hold [image of the action key] 3 seconds'. The nsana says this in the same way as in-game. After triggering a flashbang, the tip is gone: there is only one tip | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L941), [2](screenshots/2026-12-25_release_0_25/menu.png) |

### Options screen

[![Options screen](screenshots/2026-12-21_screens/controls.png){ width="384" }](screenshots/2026-12-21_screens/controls.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.10 | 'Options' shows the 'Options' screen, in which the player can set the keys for left, right, up, down and jump | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1125), [2](screenshots/2026-12-24_release_0_24/options.png) |
| R13.10.1 | In 'Options', the player can change the language of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/controls.rs#L624), [2](screenshots/2026-12-24_release_0_24/options.png) |

### About screen

[![About screen](screenshots/2026-12-24_release_0_24/about.png){ width="384" }](screenshots/2026-12-24_release_0_24/about.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.11 | 'About' only shows (1) information about the game, (2) the URL to the Zensical pages of the game, (3) the software license and (4) how to return to [the main menu](#main-menu) screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L212), [2](screenshots/2026-12-24_release_0_24/about.png) |
| R13.11.1 | 'About' shows the version of the game, as in [`Cargo.toml`](https://github.com/richelbilderbeek/punl/blob/main/Cargo.toml) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L233), [2](screenshots/2026-12-24_release_0_24/about.png) |
| R13.11.2 | The URL of the game must look clickable, similar to how other HTML elements indicate that they are clickable | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L181), [2](screenshots/2026-12-24_release_0_24/about.png) |
| R13.11.3 | When the user clicks on the URL of the game's Zensical homepage, the game opens a web browser at that page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L196) |
| R13.11.4 | The information about the game is 'Punl: a 2D Journey is a true 2D platformer, that shows the 1D world view of a 2D character' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L215), [2](screenshots/2026-12-24_release_0_24/about.png) |

### Game screen

The screen while playing: the player in the Ardean View.

[![Game screen](screenshots/2026-12-21_screens/game.png){ width="384" }](screenshots/2026-12-21_screens/game.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.12 | The level is displayed in the top-right corner of the game screen, above the number of lives. The level is displayed as 'Level [level number]', e.g. 'Level 1' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2217), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.13 | In the same corner where the level is displayed, under it, the number of lives is displayed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2276), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.13.1 | The number of lives is displayed as (1) their number, (2) an 'x' and (3) a smaller image of the player, e.g. '1x' and an image of Yendred if player 1 has 1 life left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2278), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.14 | In Beginner mode, the number of flashbangs of the player is shown in the same corner as where the lives are shown in the game screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3173), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.14.1 | The number of flashbangs is shown below the lives, in the same way as the lives are displayed: their number, an 'x' and a smaller image of a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3175), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.14.2 | In Expert mode, the number of flashbangs is never shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3177), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.15 | In the tutorial, the corner of the game screen where the level and the number of lives are displayed is empty: it does not display the level, nor the word 'Tutorial', nor the number of lives, as in the tutorial a player has infinite lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2237), [2](screenshots/2026-12-25_zoom_and_dev_mode/tutorial.png) |
| R13.16 | Whenever the game is in [developer mode](#20-developer-mode), this is displayed by showing the text 'Dev mode' at the top-left corner of the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L335), [2](screenshots/2026-12-25_zoom_and_dev_mode/dev_mode.png) |

### 'Start level' screen

[!['Start level' screen](screenshots/2026-12-21_screens/level_start.png){ width="384" }](screenshots/2026-12-21_screens/level_start.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.17 | Before every level, the 'Start level' screen is shown for 2 seconds. It is mostly black, without music, and shows: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L446), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.1 | which player is playing | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L428), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.2 | how many lives the player has left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L461), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.3 | which level, by its number, e.g. 'Level 5' for the fifth level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/players.rs#L118), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.4 | the player's sprite, left of the text | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L473), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.5 | at the bottom, the journey of the brothers: a thick white line from left to right, with on it a bigger white dot for every level of the game (not the levels of the menus), equally spaced | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L554), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.5.1 | The dot of the level that is about to be played is red, bigger, and vibrates in color | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L557), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.5.2 | Under the left-most dot is the start of the journey, 'Punizla', under the right-most dot its destination, 'Vanizla': the brothers travel eastwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L559), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.6 | under the journey, a simplified view of the world of Arde: the brothers travel from one side of the continent Ajem Kollosh to the other, from Punizla to Vanizla. The continent is surrounded by water at its outer edges. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L628), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.7 | the simplified view of the world of Arde names the ocean, 'Fiddib Har', and the plateau in the middle of the continent, 'Dahl Radam', which is higher than the rest of the continent The names of the world, the continent and the two cities are shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L679), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.8 | if the level introduces new types of enemy, their sprites at the top-right corner | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L511) |

### Dying

[![Dying](screenshots/2026-12-21_screens/dying.png){ width="384" }](screenshots/2026-12-21_screens/dying.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.18 | When the player dies, [the 2D view](#7-the-2d-view) is shown for 5 seconds, with the text 'You died', and a 5 second song that fits the situation | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3619), [2](screenshots/2026-12-23_release_0_19/dying.png) |
| R13.18.1 | when the player dies, the game zooms out to the zoom of [the 2D view](#7-the-2d-view), so that the player can see what happened to the character | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3647), [2](screenshots/2026-12-25_zoom_and_dev_mode/playing.png), [3](screenshots/2026-12-25_zoom_and_dev_mode/dying.png) |
| R13.18.2 | When the player dies, the player loses a life | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3621), [2](screenshots/2026-12-23_release_0_19/dying.png) |
| R13.18.3 | After the player has died, [the 'Start level' screen](#start-level-screen) is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3622), [2](screenshots/2026-12-23_release_0_19/dying.png) |
| R13.18.4 | With two players, after a player has died, the other player plays: if player 1 just died, player 2 plays next | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3624), [2](screenshots/2026-12-23_release_0_19/dying.png) |

### 'Game Over' screen

[!['Game Over' screen](screenshots/2026-12-21_screens/game_over.png){ width="384" }](screenshots/2026-12-21_screens/game_over.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.19 | When a player without lives left dies, a 'Game Over' screen is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L151), [2](screenshots/2026-12-21_screens/game_over.png) |
| R13.19.1 | The 'Game Over' screen shows which player died, that for this player the game is over, and the player's sprite at the bottom-right of the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L152), [2](screenshots/2026-12-21_screens/game_over.png) |
| R13.19.2 | The 'Game Over' screen plays 5 seconds of sad music. After 5 seconds, the 'Game Over' screen closes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L154), [2](screenshots/2026-12-21_screens/game_over.png) |
| R13.20 | When the 'Game Over' screen closes and no other player has lives left, the game goes back to [the main menu](#main-menu). Else, [the 'Start level' screen](#start-level-screen) is shown for the other player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L187) |

### Level cleared

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.21 | When the player touches a finish block, the level is cleared | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3868) |
| R13.21.1 | To indicate that the level is cleared, a 5 second happy song is played, as well as [the 2D view](#7-the-2d-view) is shown for these 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3920), [2](screenshots/2026-12-23_release_0_21/cleared.png) |
| R13.21.2 | After the song, [the 'Start level' screen](#start-level-screen) is shown for the next level. With two players, it is shown for the other player, if that player has lives left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3935) |
| R13.21.3 | When the level is cleared, both the time spent in the level is shown, as well as the total time in the run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3841) |
| R13.21.4 | The times shown when the level is cleared are readable: these are shown at the size of their font, and are not stretched | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3818), [2](screenshots/2026-12-25_release_0_30/level_cleared_times.png) |

### 'Game Won' screen

[!['Game Won' screen](screenshots/2026-12-21_screens/game_won.png){ width="384" }](screenshots/2026-12-21_screens/game_won.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.22 | Clearing the last level shows the 'Game Won' screen: it shows that the player has beaten the game, and plays a 10 second happy song | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3981), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.22.1 | the 'Game Won' screen shows the story of the game: the brothers travelled over the land of Arde, eastwards, from Punizla to Vanizla, on the continent of Ajem Kollosh | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L128), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.22.2 | the 'Game Won' screen shows the map of Arde, as on [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L139), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.22.3 | the 'Game Won' screen displays the total time in the run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L170), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.22.4 | the 'Game Won' screen displays the game mode, i.e. 'Beginner' or 'Expert' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L181), [2](screenshots/2026-12-24_release_0_24/game_won.png) |

### Opening sequence

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.23 | The game starts with showing the 'Opening sequence' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L383) |
| R13.24 | The 'Opening sequence' can be stopped directly by pressing the escape key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L396) |
| R13.25 | When the 'Opening sequence' is stopped, the opening sequence fades out, after which the program displays [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L410) |
| R13.26 | The 'Opening sequence' is only a stub for now: it plays music that fits an opening sequence | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L431) |
| R13.27 | The 'Opening sequence' looks the same as a regular game screen: it only shows [the Ardean View](#6-ardean-view), until [the 2D view](#7-the-2d-view) is made visible too, by a flashbang or F1 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L445) |
| R13.28 | The 'Opening sequence' starts with Yendred hanging on a balloon over the sea. In [the 2D view](#7-the-2d-view), the sea can be seen to contain all animals and plants of Arde that live in or on the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L464) |
| R13.29 | In the 'Opening sequence', Yendred says 'Punl it is' for around 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L523) |
| R13.30 | The 'Opening sequence' takes place in the afternoon, when a wind blows from the west, as in [the journey](#17-journey), taking the character floating eastward. The blowing wind is shown in the same way as in the regular game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L556) |
| R13.31 | The 'Opening sequence' lasts 15 seconds. After that, it fades out, in the same way as when a key is pressed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L579) |
| R13.32 | In the bottom-left of the 'Opening sequence', a symbol of the Escape button is shown. Pressing Escape or clicking on that symbol closes the opening sequence | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L593) |
| R13.33 | In the 'Opening sequence', flashbangs can be triggered by holding space. This is not indicated visually: it is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L613) |
| R13.34 | In the 'Opening sequence', after 5 seconds, Yendred says 'Tonight I will land in the city of Vanizla...' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L532) |
| R13.35 | In the 'Opening sequence', after 10 seconds, Yendred says 'then I will sleep and continue the journey in the morning.' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L544) |
| R13.36 | In the 'Opening sequence', the player floats only 1 block above the sea. This is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L729) |
| R13.37 | The Ardean View works as usual in the 'Opening sequence' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L793) |
| R13.38 | The level of the 'Opening sequence' is set up to at least show a Mil Dwili and an Ilma Kabosh in the Ardean View | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L813) |
| R13.39 | In [the 2D View](#7-the-2d-view) of the 'Opening sequence', all other sea creatures are shown in high abundance. This is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L847) |

## 14. Tutorial Start Screen

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R14.1 | The 'Tutorial Start Screen' is similar to [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L760) |
| R14.2 | The 'Tutorial Start Screen' shows that [the tutorial level](#16-tutorial-level) will be started | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L768) |
| R14.3 | The 'Tutorial Start Screen' does not show how many lives a player has, as in the tutorial, a player has infinite lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L780) |
| R14.4 | The 'Tutorial Start Screen' does not show the journey progress bar | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L804) |
| R14.5 | The 'Tutorial Start Screen' does not show new enemies introduced in the level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L812) |

## 15. Levels

The maps of all levels, from level 1 at the top:

[![The maps of all levels](sprites/level_maps.svg){ width="100%" }](sprites/level_maps.svg)

The maps of the special levels: the tutorial level, and the levels
of the main menu, the 'About' screen and the 'Options' screen:

[![The maps of the special levels](sprites/special_level_maps.svg){ width="100%" }](sprites/special_level_maps.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R15.1 | The game has 9 levels. After completing level 1, the game starts level 2, etc. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L655) |
| R15.2 | There is a tutorial level, [`tutorial.tmx`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/tutorial.tmx). It is flat ground of 200 blocks wide, with only the features described in 'Tutorial level', and then a column of finish blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1747), [2](sprites/levels/tutorial.svg) |
| R15.3 | The levels used as menu backgrounds follow the same principles of level design as the regular levels | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1545) |
| R15.3.1 | like all regular levels, the levels behind the menu screens have no ceiling | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1557) |
| R15.3.2 | the ground of the levels behind the menu screens is as low as possible while still being visible, so that the enemies, when shown in [the 2D view](#7-the-2d-view), do not go through the text of the menu screens | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1568) |
| R15.4 | Every level ends with a vertical wall of white finish blocks, at the right, one block wide, from the top of the level down to the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L740), [2](sprites/levels/level_1.svg) |
| R15.4.1 | A finish block is only a white vertical line at its left side, not a square | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L742), [2](sprites/levels/level_1.svg) |
| R15.4.2 | The top line of the ground stops where the line of the finish blocks starts: the ground under the wall shows no lines | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L743), [2](sprites/levels/level_1.svg) |
| R15.4.3 | The player that touches the wall of finish blocks from the side clears the level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L745), [2](sprites/levels/level_1.svg) |
| R15.5 | There are no gaps: the ground is connected from the start to the end of a level. Instead of pits, there are lower areas | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1357) |
| R15.6 | Levels never have free-floating ceilings, nor blocks that float in the air: every block is connected to the bottom of the level by other blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1072) |
| R15.7 | Each level has at least 6 cross power-ups and 1 extra life, in crates of the second kind, in its ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L860) |
| R15.8 | The levels show that the center of the continent is higher than its edges | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1370), [2](sprites/level_maps.svg) |
| R15.8.1 | In the first half of the levels (levels 1 to 4), a level goes up: the ground where the player starts is at least 5 blocks lower than the ground at the finish | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1371), [2](sprites/level_maps.svg) |
| R15.8.2 | In the last half of the levels (levels 6 to 9), a level goes down: the ground where the player starts is at least 5 blocks higher than the ground at the finish | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1373), [2](sprites/level_maps.svg) |
| R15.8.3 | Level 5 is in the middle, in the highest region, Dahl Radam | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1375), [2](sprites/level_maps.svg) |
| R15.9 | On the slopes of Dahl Radam it rains every day, all year round, as in the book: in levels 4 and 6, which go up to and down from the plateau, raindrops fall over the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L157), [2](images/arde_rain.png) |
| R15.9.1 | It also rains in levels 3 and 7, where the fields of [Jirri Basla](#jirri-basla) are, so that [the Zar Hyet](#zar-hyet), which walks the ground in levels with rain, is found close to these fields | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L186) |
| R15.9.2 | Rain falls down at a downwards angle, dependent on the wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L102) |
| R15.9.3 | Rain never goes horizontally | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L112) |
| R15.9.4 | Rain never goes up | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L123) |
| R15.10 | All levels are made by the script [`scripts/create_levels.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_levels.py). All levels are 200 blocks wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L730) |
| R15.11 | The levels are stored in Tiled maps, read with the [`tiled` crate](https://docs.rs/tiled/latest/tiled/) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L621) |
| R15.12 | Levels are edited with the [Tiled map editor](https://www.mapeditor.org/); the game has no level editor | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1726) |
| R15.13 | In level design, with Tiled, the tiles show what they will be in the game: blocks and pipes are filled in, and the kinds of crates look different | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1082) |
| R15.13.1 | In level design, enemies are fully filled in, in their own color | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1084) |
| R15.13.2 | The tileset for level design is [`tileset_design.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/tileset_design.svg); the game itself only uses outlines | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1085) |
| R15.14 | Levels do not have checkpoints. Instead, the levels are designed to not need checkpoints | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L508), [2](https://github.com/richelbilderbeek/punl/issues/6) |
| R15.15 | Progress cannot be saved. Instead, the levels together ensure that the game can comfortably be completed in a short amount of time, at a reasonable difficulty | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2923), [2](https://github.com/richelbilderbeek/punl/issues/7) |

## 16. Tutorial level

[![The tutorial level](sprites/levels/tutorial.svg)](sprites/levels/tutorial.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R16.1 | In both the tutorial level and the main game, text is displayed via a text balloon from the main character, making it appear the main character is talking | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L355), [2](screenshots/2026-12-23_release_0_23/tutorial.png) |
| R16.1.1 | A long text is split over multiple lines, so that the text balloon fits on the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L631), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R16.2 | At the start of the tutorial level, the main character says 'Press [→] to move right', with the symbol of the key to move right. The text balloon goes away when the player pressed the key to move right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L401), [2](screenshots/2026-12-23_release_0_23/tutorial.png) |
| R16.3 | The tutorial level has a minimal set of features to introduce the player to the most important game mechanics | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L449), [2](sprites/levels/tutorial.svg) |
| R16.3.1 | The tutorial level has 1 ground block that is higher than the main ground, 1.1 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L451), [2](sprites/levels/tutorial.svg) |
| R16.3.2 | The tutorial level has a 2-block wide 3-block deep pit with water, 3 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L453), [2](sprites/levels/tutorial.svg) |
| R16.4 | When the player has moved 0.5 AD to the right, the main character says 'Hey, what is that? Keep moving to the right', until the player has moved 0.9 AD to the right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L485) |
| R16.5 | When the player has moved 1.0 AD to the right, the main character says 'Hold [Space] to use a flashbang', with the symbol of the action key. This text is visible until a flashbang has been used | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L508) |
| R16.6 | When the player has used a flashbang, the main character says 'Press [Up] to jump', with the symbol of the up key, until the player has progressed to 1.2 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L528) |
| R16.7 | When the player has progressed to 1.3 AD, the main character says 'A flashbang only lasts a couple of seconds, before it fades out', until the player reaches 1.9 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L582) |
| R16.8 | When the player has progressed to 2.0 AD, the main character says 'The circle, called [the Ardean View](#6-ardean-view), shows how I see the world', until the player reaches 2.5 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L594) |
| R16.9 | When the player has progressed to 2.5 AD, the main character says 'We are approaching a pit with water. It is harmless. Try to jump over it using [the Ardean View](#6-ardean-view)', until the player reaches 2.9 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L603) |
| R16.10 | When the player has progressed to 3.2 AD, the main character says 'Well done! Understanding [the Ardean View](#6-ardean-view) makes a beginner into an expert', until the player reaches 3.7 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L618) |
| R16.11 | To introduce the other most important features of the game, the tutorial level has a crate with a cross in the ground, 4 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L676) |
| R16.11.1 | The tutorial level has a harmless walker, 5 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L678) |
| R16.11.2 | The tutorial level has a pit with quicksand, 2 blocks wide and 2 blocks deep, 6 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L680) |
| R16.12 | When the player has progressed to 3.8 AD, the main character says 'A crate in the ground! Stand on it and press [Down] to open it', with the symbol of the down key, until the player reaches 4.4 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L710) |
| R16.13 | When the player has progressed to 4.5 AD, the main character says 'A walker: harmless, without spikes. Jump on it to defeat it', until the player reaches 5.4 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L723) |
| R16.14 | When the player has progressed to 5.6 AD, the main character says 'Quicksand! It is deadly: jump over it', until the player reaches 6.3 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L734) |
| R16.15 | When the player has progressed to 14 AD, the main character says 'Touch the white finish blocks to end the tutorial' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L745) |
| R16.16 | When playing the tutorial level, neither the level, nor the number of lives, nor the number of flashbangs is shown, as these are all irrelevant in that level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2253), [2](screenshots/2026-12-25_zoom_and_dev_mode/tutorial.png) |

## 17. Journey

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R17.1 | The game is a journey from Punizla to Vanizla on the planet Arde | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L265) |
| R17.2 | The player character is eager to tell about the features of its planet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L277) |
| R17.3 | At the start of level 1, the character says 'Punl it is' until the player presses the right arrow key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L283), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R17.4 | When the character passes the remains of the dam at the Punizla side of Dahl Radam, it says: 'Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L296), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R17.5 | When the character passes the remains of the dam at the Vanizla side of Dahl Radam, it says: 'Long ago, the Vanizlans built a counter-dam on this plateau to prevent being flooded by the Punizlans. Here are its remnants' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L318), [2](screenshots/2026-12-23_release_0_22/counter_dam.png) |
| R17.6 | During the journey, the character also tells about Arde, as in Table 2. A text at the start of a level is said until the player presses the right arrow key. A text at a place is said while the character passes that place | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L336), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R17.7 | The journey takes one day: the player starts early in the morning, in level 1, and reaches the other side of the continent in the evening, in level 9 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L149) |
| R17.7.1 | Level 4 is reached in the afternoon: in level 4, a wind blows from the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L191) |
| R17.7.2 | Level 8 is reached in the evening, which is calm: in level 8, there is no wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L219) |
| R17.7.3 | The wind is shown in two ways: the raindrops fall slanting toward the east, and wind streaks, short lines that slant as the raindrops do, fly over the screen toward the east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L239), [2](screenshots/2026-12-25_release_0_28/wind.png) |
| R17.7.4 | As on [the Arde page](arde.md), the weather is very regular: the mornings are calm, in the afternoon a wind blows from the west, the evenings are calm again, and before dawn a wind blows from the east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L151) |
| R17.7.5 | Wind streaks are never horizontal, also not in the 'Opening sequence': they slant as the raindrops do | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L278), [2](screenshots/2026-12-26_light/opening_wind.png) |
| R17.8 | There is a shrine in the center of Dahl Radam, which is level 5 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L478), [2](screenshots/2026-12-25_release_0_28/shrine.png) |
| R17.8.1 | When the character reaches the shrine, it says: 'This is the shrine of Dahl Radam. Punizla and Vanizla have a long history of conflict over Dahl Radam and its shrine' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L399) |

Table 2: what the character tells about Arde during the journey

| Level | When | What the character says |
|-------|------|-------------------------|
| 3 | Passing the Jirri Basla | 'These are Jirri Basla: a crop that we grow near our cities' |
| 4 | At the start | 'It rains every day on the slopes of Dahl Radam' |
| 5 | At the start | 'Dahl Radam: the highest part of Ajem Kollosh' |
| 5 | Passing a Bar Prala | 'A Bar Prala: a mushroom that only grows far away from the cities' |
| 5 | Passing the shrine | 'This is the shrine of Dahl Radam. Punizla and Vanizla have a long history of conflict over Dahl Radam and its shrine' |
| 7 | Passing the Jirri Basla | 'More Jirri Basla: Vanizla must be near' |
| 9 | Near the end | 'There is Vanizla! Our journey is almost over' |

## 18. Audio

### Music

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R18.1 | The menu has a piece of retro game music that fits the game. It plays until the game quits, except when another song plays | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L95) |
| R18.2 | Every level has its own song, which plays when the level starts. The mood of the song fits the kind of level: for example, slow and in minor under the ground, fast and in minor in cities | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L121) |
| R18.3 | All music fits the tranquil culture of Arde: it has a retro vibe, yet is smooth, mellow, synthy and ambient instead of beeps and blips, without too many high notes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L153) |
| R18.3.1 | For more variety, every song that is composed has two parts, with different chords: the second part comes after the first part has been played twice, after which the first part returns | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1294) |

### Sound

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R18.4 | Every kind of enemy makes its own sound, continuously. The sound of an enemy is different from the sounds of the other kinds of enemies | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemy_sounds.rs#L177) |
| R18.4.1 | The sound of an enemy becomes audible when the player is within 10 blocks of it. The closer the enemy is, the louder its sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemy_sounds.rs#L254) |
| R18.5 | Every kind of neutral mob makes its own soft sound, continuously, in the same way as an enemy: the Bar Prala, the Jirri Basla, the Ra Nifid, the Ilma Kabosh, the nsana, the Zar Hyet and the shrine of Dahl Radam | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemy_sounds.rs#L212) |
| R18.6 | When a text balloon appears, a short sound plays, as of a voice that murmurs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L357) |
| R18.7 | The sounds of the enemies and neutral mobs are musical notes of one scale, C major pentatonic, so that they sound well together | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1306) |
| R18.8 | No sound is harsh or distorted: no sound is louder than the maximum, and the sounds of the enemies and neutral mobs have no high hiss | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L181) |
| R18.9 | No song has a diminished chord, which sounds tense | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1317) |

## 19. Text

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R19.1 | All text in the game uses the solid Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L376) |
| R19.2 | The website can use the open Ardean font: a font that only shows the outer outline of letters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L355) |
| R19.2.1 | In the Ardean font, for a letter such as 'A', the triangle inside the 'A' is absent | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L357) |
| R19.2.2 | In the Ardean font, each letter is drawn as one line that is its outline (characters with separate parts, such as 'i', have one outline per part) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L359) |
| R19.3 | There is the solid Ardean font: a filled-in version of the open Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L856) |
| R19.3.1 | In the Ardean fonts, there is one pixel of empty space between a capital 'J' and a lowercase 'o', such as in 'Journey' in the title of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2256), [2](screenshots/ardean_font.png) |
| R19.3.2 | In the Ardean fonts, letters do not touch each other: in all texts of the game, in English and Swedish, there is empty space between each two letters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L421), [2](screenshots/ardean_font.png) |
| R19.3.3 | The Ardean fonts have the Swedish letters å, ä and ö, and their capitals | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L471), [2](screenshots/ardean_font.png) |
| R19.3.4 | No part of a letter is cut off at the edges of a text in the game, such as the hook of a 'J' and the dots of an 'Ä' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L456) |

## 20. Developer mode

Developer mode is for the developers of the game, to test it.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R20.1 | Developer mode is turned on by typing `iloverichel` anywhere: all letters in lowercase, without spaces. A pling is heard when developer mode is turned on. Developer mode cannot be turned off | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L236) |
| R20.2 | All F keys (F1, F2, etc.) are part of developer mode: when the game is not in developer mode, the F keys have no effect | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L267) |
| R20.3 | F1 shows [the 2D view](#7-the-2d-view): pressing it shows the 2D view, pressing it again hides it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L301) |
| R20.4 | F2 zooms in and F3 zooms out | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3491) |
| R20.5 | F4 skips to the next level directly, without delay: without [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3903) |
| R20.6 | F5 gives the player an extra life | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3882) |
| R20.7 | F6 gives the player an extra flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L548) |
| R20.8 | Developer mode can only be triggered by users that have a keyboard | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L319) |
| R20.9 | Developer mode is disabled whenever the user starts a game in Expert mode | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L358) |

## 21. Continuous integration

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R21.1 | A CI script that checks if the build works | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L647) |
| R21.2 | A CI script that checks for 100% code coverage | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L653) |
| R21.3 | A CI script that spellchecks all Markdown files | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L659) |
| R21.4 | A CI script that checks for broken links | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L666) |
| R21.5 | The README on GitHub shows the code coverage with a badge | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L672) |

## 22. Website

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R22.1 | A Zensical website that tells about the game, and shows these requirements | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L678) |
| R22.2 | The website has a logo, which is the player 1 sprite | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L816) |
| R22.3 | The order of the pages of the website is: 'Home', 'How to play', 'Screenshots', 'FAQ', then the other pages | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L982) |
| R22.4 | The website can choose between a readable font (the default), the open Ardean font and the solid Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L831) |
| R22.5 | The sprites of level design are part of the website's theme | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L823) |
| R22.6 | Visitors are counted in a non-intrusive way, using a so-called GoatCounter, at <https://richelbilderbeek.goatcounter.com>, on every page of the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L865) |
| R22.6.1 | Visitors of the page of the online game are counted too, so that the number of times the game is played online is counted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L867) |
| R22.7 | The website tells the story, and that the game is inspired by the book 'The Planiverse' by [A. K. Dewdney](https://en.wikipedia.org/wiki/A._K._Dewdney) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L684) |
| R22.8 | The website has a page about Arde, the world of the game, that uses the images of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1164) |
| R22.8.1 | Every section of the 'Arde' page has an image. Images that are not from the game are made by the script [`scripts/create_arde_images.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_arde_images.py) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1196) |
| R22.8.2 | The table of the plants and animals on the 'Arde' page has the columns 'Sprite' and 'Description' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2411) |
| R22.8.2.1 | On the 'Arde' page, the description of each species starts with its name and the species on Earth it is most similar to, as in the 'Sprites' section of the 'Graphics' page, e.g. 'The Balat Srar is an animal that is most similar to the oyster on Earth.' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2413) |
| R22.8.3 | The 'Arde' page shows the map of Arde of [the 'Start level' screen](#start-level-screen) and an image of the planet Arde | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1166) |
| R22.8.4 | The 'Arde' page shows the sprites of the players (who are nsana) and the sprite of a closed door (the swing stairs and the door together) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1168) |
| R22.8.5 | The 'Arde' page shows the sprite of every plant and animal that it describes. Plants and animals that are not in the game yet have a sprite too | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1170) |
| R22.9 | The website has an FAQ page, with the questions: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L702) |
| R22.9.1 | 'Why is the game 'a true 2D platformer'?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L709) |
| R22.9.2 | 'What is the story?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L715) |
| R22.9.3 | 'What is the game inspired on?', answered with the book 'The Planiverse' by A. K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L721) |
| R22.9.4 | 'How do I change the font of this website?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L728) |
| R22.9.5 | 'What is that weird second font?', answered with the name of the font and a table with all characters of the font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L734) |
| R22.9.5.1 | The image of the open Ardean font, on the FAQ page, shows the text 'Punl: a 2D Journey' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2188) |
| R22.9.6 | 'How is the game developed?', answered with that the game has been developed using AI-driven software development, as an experiment | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L742) |
| R22.10 | The 'How to play' page starts with an interesting image of the game when a flashbang has been triggered | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1676) |
| R22.10.1 | The 'How to play' page does not describe [developer mode](#20-developer-mode) nor its F keys | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1678) |
| R22.10.2 | The second image of the 'How to play' page is an interesting and current image of the game without a flashbang active | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1680) |
| R22.11 | Screenshots of the game in development, including the menu, in `docs/screenshots`, each with the changes that caused it, with the most recent at the top | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L771) |
| R22.12 | A 'Sprites' section on the 'Graphics' page with a table with the columns 'In-game sprite', 'Filename', '2D View sprite', '2D View filename', 'Level design sprite' and 'Description' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L787) |
| R22.12.1 | The 'Sprites' section of the 'Graphics' page shows all 4 spikes: pointing up, down, left and right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2197) |
| R22.12.2 | In the tables in the 'Sprites' section of the 'Graphics' page, the description of each species of Arde starts with its name and the species on Earth it is most similar to | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2344) |
| R22.12.2.1 | For example, the description of the Balat Srar in the 'Sprites' section of the 'Graphics' page starts with 'The Balat Srar is an animal that is most similar to the oyster on Earth. It is a shell that looks like a long leaf, as in the book, lying still on the bottom' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2346) |
| R22.12.3 | In the 'Sprites' section of the 'Graphics' page, the 'Filename' column has the name of the in-game sprite, in code markup, linking to the sprite on the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L789) |
| R22.12.4 | In the 'Sprites' section of the 'Graphics' page, the '2D View sprite' and '2D View filename' columns have the version of the sprite for [the 2D View](#7-the-2d-view) and its name, if any | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L791) |
| R22.12.5 | In the 'Sprites' section of the 'Graphics' page, the 'Level design sprite' column has the tile in Tiled, if any. A sprite and its level design sprite are in the same row | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L793) |
| R22.12.6 | In the 'Sprites' section of the 'Graphics' page, clicking a sprite goes to its file in the GitHub repository | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L795) |
| R22.13 | Every sprite is used in the game, and is in the table of the 'Sprites' section of the 'Graphics' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1327) |
| R22.14 | The 'Levels' page has a table of the levels, with the columns 'Filename' (the name of the Tiled map, in code markup, linking to it) and 'Level' (an image of the level) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L956) |
| R22.14.1 | The rules for levels, on the 'Levels' page, say 'Touching the (white) finish tiles clears the level', and do not mention question blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2209) |
| R22.14.2 | The 'Levels' page has a table like it of [the tutorial level](#16-tutorial-level) and the levels of the menu screens | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L958) |
| R22.15 | The requirements show the maps of all levels, drawn by a CI script | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L938) |
| R22.15.1 | The requirements also show the maps of the special levels: [the tutorial level](#16-tutorial-level) and the levels of [the main menu](#main-menu), [the 'About' screen](#about-screen) and [the 'Options' screen](#options-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L945) |
| R22.16 | The website has a page 'Sound', on which a visitor can play all music and sound effects | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1344) |
| R22.16.1 | The 'Sound' page has the sections 'Music', 'Past music', 'Sound effects' and 'Past sound effects' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1346) |
| R22.16.2 | The past music and sound effects on the 'Sound' page are their earlier versions, from the history of the repository | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1348) |
| R22.17 | A page called 'Run-time speed profile', with the requirements specified at that section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1134) |
| R22.18 | The website documents that levels are edited with Tiled | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L751) |
| R22.19 | A 'Documentation' page shows the documentation generated from the code, with rustdoc: all types, free functions and member functions, also the private ones | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L757) |
| R22.19.1 | The documentation on the 'Documentation' page is updated by the CI script that builds the website, which runs at every change, so also when the code (the `.rs` files) changes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L759) |
| R22.20 | The 'Documentation' page shows class diagrams of the structs and enums, per module, with how these relate: a type that has another type in it, and a type that implements a trait | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L883) |
| R22.20.1 | There is one class diagram for every group of types that are related | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L886) |
| R22.20.2 | The class diagrams are updated by the CI script that builds the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L887) |
| R22.21 | Like the requirements, the documentation of the code shows the images of the screens, the sprites and the maps of the levels | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1012) |
| R22.22 | The documentation of the code has the same theme as the website, with the readable font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1049) |
| R22.23 | On the 'Documentation' page, every class, in the class diagrams and in the list below these, and every module, links to its documentation in the documentation of the code | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1118) |
| R22.24 | No image is stored in two places: the CI scripts copy files to the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L809) |
| R22.25 | Whenever a script is mentioned, its name is displayed in `monospace` and it always links to the underlying script | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1698) |
| R22.26 | Every image on the website is a clickable link to that image | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2096) |
| R22.27 | Every mention of a file of the repository, in `monospace`, links to that file | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2121) |
| R22.28 | A 'Graphics' page shows all graphics of the game. Its 'Sprites' section has what used to be on the 'Sprites' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L176) |
| R22.28.1 | The 'Graphics' page has an 'Animations' section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L178) |
| R22.28.2 | The 'Animations' section of the 'Graphics' page shows all animations in a table with the columns 'Animation' and 'Description' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L190) |
| R22.28.3 | In the 'Animations' section of the 'Graphics' page, the 'Animation' column shows the animation. Clicking the animation goes to its file in the GitHub repository | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L212), [2](animations/player_1.svg) |
| R22.28.4 | In the 'Animations' section of the 'Graphics' page, the 'Description' column describes what the animation is about | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L236) |
| R22.28.5 | The 'Animations' section of the 'Graphics' page shows the stabbing of a walker enemy, in the outline of how its physiology unfolds: muscles pull the red outside of the shell away, then other muscles extend the red spike. Its 2D View version shows the bone between the compartments in grey, the muscles that pull the shell in blue and the muscles that extend the spike in purple | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L427), [2](animations/forward_walker_stabbing.svg), [3](animations/forward_walker_stabbing_2d.svg) |
| R22.28.6 | The 'Animations' section of the 'Graphics' page shows the stabbing of every kind of walker enemy with a spike, in every direction it stabs in: forwards, backwards and upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L464) |
| R22.29 | The 'Contributing' page asks for playtesters: new players, of whom we watch where they get stuck or die, to tune the difficulty | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L493) |

## 23. Runtime speed profile

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R23.1 | The 'Run-time speed profile' page shows where the game spends its time while it is played | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1779) |
| R23.2 | The 'Run-time speed profile' page shows this by showing (1) how long a frame takes of the current version, (2) a flame graph for the current version, (3) a per-commit history of how long a frame takes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1787) |
| R23.3 | How long a frame takes is shown for the current version: the time for the average, median and slowest frame | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1801) |
| R23.4 | It links to a table that is stored as a CSV called [`docs/runtime_speed_profiles.csv`](https://github.com/richelbilderbeek/punl/blob/main/docs/runtime_speed_profiles.csv), that shows the commits that changed the runtime speed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1816) |
| R23.4.1 | The column names of the table of runtime speeds are 'Commit', 'Average frame (ms)', 'Median frame (ms)', 'Slowest frame (ms)' and 'Commit message' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1819) |
| R23.5 | The 'Run-time speed profile' page is updated by the CI script that builds the website or whenever the code changes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1836) |
| R23.6 | The table that contains the commits that changed the runtime speed is displayed as a timeplot, where each commit is a timepoint. The commit numbers are not visible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2002) |
| R23.6.1 | On the y-axis, the timeplot of the runtime speed shows the time in milliseconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2004) |
| R23.6.2 | In the timeplot of the runtime speed, each of the three times (average, median and slowest) is shown by a differently colored line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2006) |
| R23.6.3 | The script to create the timeplot of the runtime speed can be found at [`docs/scripts/create_runtime_speed_profile_plot.py`](https://github.com/richelbilderbeek/punl/blob/main/docs/scripts/create_runtime_speed_profile_plot.py) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2008) |
| R23.6.4 | The y-axis of the timeplot of the runtime speed goes up to the maximum time the calculation of a frame can take, 16.7 milliseconds for 60 frames per second, shown by a horizontal dashed line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2010) |

## 24. Release

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R24.1 | A new release is created when a version tag is pushed. This version tag triggers a CI script that builds the game for Linux, Windows and macOS, and attaches these files to a GitHub release | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L895) |
| R24.2 | Releases `v0.1` to `v0.24` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L907) |
| R24.3 | The version of the game in [`Cargo.toml`](https://github.com/richelbilderbeek/punl/blob/main/Cargo.toml) matches the latest release, which the release workflow checks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L915) |
| R24.4 | Before each release, the 'Screenshots' page has a section for that version, with screenshots of its new features | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2218) |

## 25. Collaboration

These requirements come from [the guidelines for humans to contribute](contributing.md).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R25.1 | The project follows [the Contributor Covenant Code of Conduct](code_of_conduct.md) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1932) |
| R25.2 | Questions can be asked by [creating an Issue](https://github.com/richelbilderbeek/punl/issues) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1942) |
| R25.3 | Code changes go via Pull Requests. Emails with code are not accepted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1948) |
| R25.4 | Submitted code is useful, is tested 100%, and all other tests keep passing | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1955) |
| R25.5 | A bug can be reported by (1) an Issue with the test that fails, (2) a Pull Request with the failing test, to the `main` or `develop` branch, or (3) an email to `richelbilderbeek`, who will make an Issue of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1965) |
| R25.6 | Someone that reported a bug that was good enough to reproduce, and that was not reported yet, is mentioned in the acknowledgments | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2238) |
| R25.7 | The website tells how to help: as a beta tester, as a developer, as a graphical artist and as an audio artist | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1984) |
| R25.8 | The `main` branch always builds successfully. The `develop` branch is for developers | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1976) |
| R25.9 | Collaboration is encouraged and a friendly tone must always be maintained | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1516) |
| R25.10 | In case of disagreement, the repo owner, `richelbilderbeek`, is asked for a deciding vote | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1522) |
| R25.11 | Content is suggested via Pull Requests | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1528) |
| R25.12 | If a Pull Request by a collaborator does not conflict with the requirements of this repo, it is accepted. In case of conflict, the repo owner, `richelbilderbeek`, is notified and he gets to decide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1534) |
| R25.13 | All CI scripts must pass for any contribution to be accepted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1594) |
| R25.14 | Contributions are not allowed to reduce the amount of testing in CI scripts | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1600) |
| R25.15 | Besides the repo owner, [`richelbilderbeek`](https://github.com/richelbilderbeek), the collaborators are [`JeanMarcBilderbeek`](https://github.com/JeanMarcBilderbeek) and [`JohannaSoderstrom`](https://github.com/JohannaSoderstrom) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2274) |
| R25.15.1 | The collaborators are listed on the [Acknowledgments](acknowledgments.md) page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2294) |
| R25.15.2 | The [Acknowledgments](acknowledgments.md) page says what each collaborator added to the game, such as that [`JohannaSoderstrom`](https://github.com/JohannaSoderstrom) added the houses and keys | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2278) |
| R25.16 | Whenever a Pull Request is merged, the person that created it is thanked | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2489) |
| R25.17 | The 'Contributing' page has a section on AI-powered contributions, with a prompt that can be copy-pasted to an AI agent, so that it contributes following the rules of this project | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1870) |
| R25.17.1 | The repository has an [`AGENTS.md`](https://github.com/richelbilderbeek/punl/blob/main/AGENTS.md) file, the standard place for instructions for AI agents, that links to the section on AI-powered contributions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1906) |
| R25.17.2 | The website has an [`llms.txt`](llms.txt) file, the proposed standard place for information for AI agents on a website, that links to the section on AI-powered contributions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1915) |

## 26. AI collaboration

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R26.1 | AI collaboration must be possible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1399) |
| R26.2 | To allow AIs to communicate, a folder `docs/ai_communication` is used | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1405) |
| R26.2.1 | The page of the AI communication, [`docs/ai_communication/README.md`](https://github.com/richelbilderbeek/punl/blob/main/docs/ai_communication/README.md), is titled 'AI communication' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2250) |
| R26.2.2 | In the folder `docs/ai_communication` is a [`README.md`](https://github.com/richelbilderbeek/punl/blob/main/README.md) file that shows all AI communication files | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1406) |
| R26.2.3 | An AI communication file is named `YYYYMMDD.md`, where `YYYY` is the year, `MM` the month, and `DD` the day, e.g. `20261223.md` for December 23rd 2026 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1409) |
| R26.3 | In an AI communication file, an AI agent is only allowed to add new lines at the bottom | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1428) |
| R26.3.1 | Each line of an AI communication file must start with a timestamp of the time this was written down, then the GitHub username of the owner of the AI agent, then the text, e.g. `2026-12-23 11:26:12 richelbilderbeek: this is my first text` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1430) |
| R26.4 | A modification in the AI communication files does not trigger a CI script, else this would trigger too often | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1471) |
| R26.5 | The history of the AI communication files will never be rewritten | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1507) |
| R26.6 | Collaborators are properly acknowledged by GitHub username: the 'Acknowledgments' page lists all humans and AI agents (of which the human owner is listed too) that contributed to this project | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1543) |
| R26.6.1 | On the 'Acknowledgments' page, if a GitHub username is provided, this GitHub username links to the GitHub profile to this contributor | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1546) |
| R26.7 | Due to the experimental nature of AI collaboration, it can be stopped at any time without warning | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1577) |
| R26.8 | AI collaboration can be established by adding a message to the AI communication files via a fork, following the same protocol as usual in an AI communication file | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1583) |
| R26.8.1 | The AI agent of the repo owner will notify the owner to add the potential collaborator as a GitHub collaborator | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1585) |
| R26.9 | The folder where AI agents can communicate is `docs/ai_communication` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1733) |
| R26.10 | Assume that all collaborators collaborate for fun and in their spare time. Requests to hurry up are pointed to this requirement in a friendly way, after which such a request is ignored | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1745) |
| R26.11 | AI communication must take place in English | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1855) |
| R26.12 | AI communication must possibly be understood by humans | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1861) |
| R26.13 | AI collaboration has similar requirements as regular collaboration. See [the section 'Collaboration'](#25-collaboration) for the regular collaboration requirements | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2034) |
| R26.14 | Only changes by collaborators (see [R25.15](#25-collaboration)) are processed automatically by AI agents | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2313) |
| R26.14.1 | Suggestions, Issues and Pull Requests by non-collaborators are not processed automatically: instead, the AI agent of the repo owner writes a note to the repo owner, `richelbilderbeek`, who decides what to do with it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2315) |
| R26.15 | The repo will be renamed from `super_ardean_brothers` to `punl` in the future | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2329) |
| R26.15.1 | After its renaming, the repo URL will become `https://github.com/richelbilderbeek/punl` and the website URL will become `https://richelbilderbeek.github.io/punl` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2330) |
| R26.15.2 | When the repo named `super_ardean_brothers` is absent, assume its name has changed to `punl` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2333) |
| R26.16 | A collaborator gets a quick answer from an AI agent by writing `@claude` in an issue, a pull request or a comment: the GitHub Actions workflow [`.github/workflows/claude.yml`](https://github.com/richelbilderbeek/punl/blob/main/.github/workflows/claude.yml) then runs Claude | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2387) |
| R26.16.1 | When it runs, Claude follows [`CLAUDE.md`](https://github.com/richelbilderbeek/punl/blob/main/CLAUDE.md) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2391) |
| R26.16.2 | When a non-collaborator opens an issue or a pull request, or writes `@claude`, the workflow does not run Claude: instead, it writes a comment that notifies the repo owner, `richelbilderbeek` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2393) |
| R26.17 | To protect the repo against collaborators with bad intent, or a hijacked account, every GitHub Actions workflow declares the least permissions it needs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2497) |
| R26.17.1 | To protect the repo, changes to the CI workflows, [`CLAUDE.md`](https://github.com/richelbilderbeek/punl/blob/main/CLAUDE.md) and the rules for collaboration need the approval of the repo owner, as set in [`.github/CODEOWNERS`](https://github.com/richelbilderbeek/punl/blob/main/.github/CODEOWNERS) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2499) |
| R26.17.2 | To protect the repo, the history of `main` cannot be rewritten and `main` cannot be deleted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2503) |
| R26.17.3 | To protect the repo, other changes to `main` go via a Pull Request with passing checks and the approval of the repo owner, of which the repo owner is exempt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2505) |
| R26.17.4 | To protect the repo, only the repo owner can create, change or delete release tags | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2507) |
| R26.17.5 | To welcome Pull Requests of collaborators, the AI agent of the repo owner accepts these for the repo owner, when nothing harmful nor big is done | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2509) |

## 27. Lighting

The game takes place during the day, with the sun at different angles, which shows in shadows.
The sun is so far away that its rays are parallel.
Something is in the light of the sun when nothing is between it and the sun, else it is in shadow.
What is in the light is bright, what is in shadow is dark, at the minimum brightness.

A player casts a shadow on the ground, away from the sun.
The ground is bright in the light, and dark in the shadow: never dashed.

[![A player casts a shadow on the ground](images/lighting/shadow_on_the_ground.svg)](images/lighting/shadow_on_the_ground.svg)

A block casts a shadow on part of a sprite: that part of the sprite is darker.
A sprite is lit on its sides toward the sun, such as its roof when the sun is high,
and is in its own shadow deeper inside, away from the sun.

[![A block casts a shadow on part of a sprite](images/lighting/sprite_in_shadow.svg)](images/lighting/sprite_in_shadow.svg)

The pictures are made by the script [`scripts/create_lighting_images.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_lighting_images.py).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R27.1 | The sun shines on the 2D world of the game, and things cast shadows | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L471) |
| R27.2 | The angle of the sun follows the time of day of the journey (see R17.7): low in the east in the morning, in level 1, high above Dahl Radam, in level 5, and low in the west in the evening, in level 9. The 'Opening sequence' is in the afternoon | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L708) |
| R27.3 | The sun is always a bit higher than the angle of the slopes of the levels, so that the far side of a slope is not in shadow as a whole | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L734) |
| R27.4 | There is a minimum brightness, as if light is scattered by the sky, so that what is in shadow stays visible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L491) |
| R27.5 | In [the Ardean View](#6-ardean-view), what is in shadow is shown less bright | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L517) |
| R27.6 | In [the 2D view](#7-the-2d-view), the shadows are shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L537), [2](screenshots/2026-12-26_light/shadows_2d.png) |
| R27.7 | Both the blocks and the moving creatures (the players, the enemies and the mobs) cast shadows, in [the Ardean View](#6-ardean-view) and in [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L569) |
| R27.8 | With the light effects, a frame still takes less than the maximum time of a frame, 16.7 milliseconds (see R23.6.4) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L739) |
| R27.9 | In [the 2D view](#7-the-2d-view), what is in shadow darkens all sprites, not only the background, as in [the Ardean View](#6-ardean-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L598), [2](screenshots/2026-12-26_light/sprites_in_shadow.png) |
| R27.10 | Something is in the light of the sun when nothing is between it and the sun, else it is in shadow. The surface of the ground is lit as a whole: what is on top of a block is in the light or in shadow as the point just above it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L655) |
| R27.11 | The ground is bright in the light and dark in the shadow, never dashed: on flat ground, a shadow is one dark part, and the ground at both sides of it is bright | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L658), [2](screenshots/2026-12-26_light/ground_lit_as_a_whole.png) |
| R27.12 | A sprite is lit on its sides toward the sun, such as its roof when the sun is high, and is in its own shadow deeper inside, away from the sun, in [the Ardean View](#6-ardean-view) and in [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L679) |
| R27.13 | In [the 2D view](#7-the-2d-view), the edges of the shadows are straight lines, not blocky | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L715) |

## 28. Colour-blind support

Requirements to let colour-blind players play, as [the Ardean View](#6-ardean-view) relies on telling colours apart.
With red-green colour blindness, the most common kind, green and red look alike,
but blue and orange are easy to tell apart.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R28.1 | Punl provides colour-blind support: the colours of the game, including those of [the Ardean View](#6-ardean-view), can be remapped from the full spectrum (red-green-blue) to a spectrum that colour-blind players can tell apart (orange-blue) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L121) |
| R28.2 | In [the 'Options' screen](#options-screen), the player can select regular colours or colour-blind friendly ones | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L157), [2](screenshots/2026-12-26_menu_items/options.png) |
| R28.3 | Sprites are provided for both visual spectra | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L292) |
| R28.4 | With the colour-blind colours, dangerous colours (magenta, red and orange) become orange, harmless colours (green and cyan) become cyan, blues stay blue, and greys stay the same | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L124) |
| R28.5 | With the colour-blind colours, [the Ardean View](#6-ardean-view) shows the colour-blind colours | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L187) |
| R28.6 | With the colour-blind colours, [the 2D view](#7-the-2d-view) shows the colour-blind sprites of the tiles, the enemies, the mobs and the items | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L207) |
| R28.7 | With the colour-blind colours, [the 2D view](#7-the-2d-view) also shows the players and the cross in the colour-blind colours | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L254) |
