# Screenshots

Screenshots of the game in development, with the most recent at the top.
Each section describes the changes that caused the new screenshots.

The screenshots are taken with [`scripts/take_screenshots.sh`](https://github.com/richelbilderbeek/punl/blob/main/scripts/take_screenshots.sh).

## 2026-12-26: version 0.34: colour-blind support, better lighting, and straight stairs into the houses

Changes:

- Colour-blind support: an option for colour-blind colours, with colour-blind versions of all sprites
- The lighting is better: shadows have straight edges, the ground is lit as a whole, sprites in shadow are darker, and a sprite is in its own shadow deeper inside, away from the sun
- The requirements have a 'Lighting' section, with pictures that show how it works
- Wind streaks slant as the raindrops do, also in the opening sequence
- A stab takes 0.2 seconds
- Players can walk into the houses, down one straight flight of stairs, thanks to [`JohannaSoderstrom`](https://github.com/JohannaSoderstrom)
- Gentler sounds and music, thanks to [`JohannaSoderstrom`](https://github.com/JohannaSoderstrom)

[![Straight shadows in level 1](screenshots/2026-12-26_release_0_34/shadows.png)](screenshots/2026-12-26_release_0_34/shadows.png)
[![The colour-blind colours in level 6](screenshots/2026-12-26_release_0_34/colour_blind.png)](screenshots/2026-12-26_release_0_34/colour_blind.png)
[![Straight stairs into the houses](screenshots/2026-12-26_release_0_34/houses.png)](screenshots/2026-12-26_release_0_34/houses.png)
[![Slanting wind streaks in the opening](screenshots/2026-12-26_release_0_34/opening_wind.png)](screenshots/2026-12-26_release_0_34/opening_wind.png)

## 2026-12-26: version 0.33: light and shadows, new colors, and a Graphics page

Changes:

- The sun shines on the 2D world, and things cast shadows: the Ardean View shows what is in shadow less bright, the 2D view shows the shadows in a faint sunlight
- The outlines have new colors: dangerous parts of enemies are bright red or magenta, harmless parts bright green, neutral mobs less bright, each in its own color, and the nsana bright blue
- The menu items fit within the circle of the Ardean View
- A 'Graphics' page with the sprites and the animations, among which the stabbing of a walker enemy
- The 'Contributing' page asks for playtesters

[![The Ardean View and the 2D view with light and shadows](screenshots/2026-12-26_release_0_33/ardean_view_light.png)](screenshots/2026-12-26_release_0_33/ardean_view_light.png)
[![The shadows in the 2D view](screenshots/2026-12-26_release_0_33/shadows_2d.png)](screenshots/2026-12-26_release_0_33/shadows_2d.png)
[![The main menu, of which the items fit within the circle](screenshots/2026-12-26_release_0_33/menu.png)](screenshots/2026-12-26_release_0_33/menu.png)

## 2026-12-26: version 0.32: a walking Ra Nifid, the sun and an opening with a balloon

Changes:

- The Ra Nifid walks and jumps, twice as fast as a player
- The Ardean View shows the sun
- Mobs, nsana and the Zar Hyet make sounds; text balloons murmur
- The opening sequence: a player holding a balloon floats over the sea, with more words and an Escape symbol
- The insides of the main character only show with a flashbang or in the 2D view
- Rain never goes horizontally nor up
- All graphics, sound effects and music are placeholders
- An `AGENTS.md` and `llms.txt` point AI agents to the contributing guide

[![The opening sequence](screenshots/2026-12-26_release_0_32/opening.png)](screenshots/2026-12-26_release_0_32/opening.png)
[![A flashbang shows the insides](screenshots/2026-12-26_release_0_32/flashbang.png)](screenshots/2026-12-26_release_0_32/flashbang.png)
[![The Ardean View shows the sun](screenshots/2026-12-26_release_0_32/sun.png)](screenshots/2026-12-26_release_0_32/sun.png)

## 2026-12-26: version 0.31: the 2D view shows insides, gamepads, and a Mil Dwili in sight

Changes:

- The 2D view shows the sprites with their insides
- The Ardean View sees things at their real size, so it sees a Mil Dwili from land
- The game can be played with a gamepad
- Players and enemies walk on top of a Jirri Basla
- The menu screens have an infinite amount of flashbangs
- The times after clearing a level are readable again
- The plot of the run-time speed goes up to the maximum time of a frame

[![The 2D view, with the insides of the sprites](screenshots/2026-12-26_release_0_31/sprites_2d.png)](screenshots/2026-12-26_release_0_31/sprites_2d.png)
[![The Ardean View sees the Mil Dwili, at the right, in purple](screenshots/2026-12-26_release_0_31/mil_dwili_seen.png)](screenshots/2026-12-26_release_0_31/mil_dwili_seen.png)

## 2026-12-25: version 0.30: Ra Nifid, Zar Hyet, and a crate called punl

Changes:

- The Ra Nifid, a neutral mob of two blocks high, in the levels outside of the cities
- The Zar Hyet, a tiny worm, crawls the ground in the levels with rain, mostly near the fields of Jirri Basla
- In the opening sequence, Yendred holds a balloon with one arm, only 1 block above the sea, and tells about the journey. An Escape symbol at the bottom-left closes it. Holding Space triggers a flashbang, as an easter egg
- In the opening sequence, the Kobor Hoot and Ara Hoot are 0.25 blocks big, an Ilma Kabosh is 0.5 by 0.25 blocks, and a Hadmsh Hab is one block big
- Players and enemies cannot walk through the shrine of Dahl Radam
- The Rust crate of the game is called `punl`
- The times shown after clearing a level are readable again
- Each sprite has a version for the 2D view, which also shows its insides: the 2D view shows these

[![A Ra Nifid in level 1](screenshots/2026-12-25_release_0_30/ra_nifid.png)](screenshots/2026-12-25_release_0_30/ra_nifid.png)
[![The opening sequence, with the 2D view](screenshots/2026-12-25_release_0_30/opening_2d.png)](screenshots/2026-12-25_release_0_30/opening_2d.png)
[![The times after clearing level 2](screenshots/2026-12-25_release_0_30/level_cleared_times.png)](screenshots/2026-12-25_release_0_30/level_cleared_times.png)

## 2026-12-25: version 0.28: an opening sequence, a shrine, rain and wind

Changes:

- The game starts with an opening sequence: Yendred hangs on a balloon over the sea, carried east by the afternoon wind. It stops at the escape key, or after 15 seconds, then fades out to the main menu
- The shrine of Dahl Radam, in the center of level 5
- It rains in levels 3, 4, 6 and 7, and wind from the west blows in level 4
- Quicksand pits replace the lava pits, flush with the ground, with a wobbly top line

[![The opening sequence, in the Ardean View](screenshots/2026-12-25_release_0_28/opening.png)](screenshots/2026-12-25_release_0_28/opening.png)
[![The opening sequence, with the 2D view: the sea with its animals and plants](screenshots/2026-12-25_release_0_28/opening_2d.png)](screenshots/2026-12-25_release_0_28/opening_2d.png)
[![The shrine in level 5](screenshots/2026-12-25_release_0_28/shrine.png)](screenshots/2026-12-25_release_0_28/shrine.png)
[![Rain and wind in level 4](screenshots/2026-12-25_release_0_28/wind.png)](screenshots/2026-12-25_release_0_28/wind.png)
[![Quicksand](screenshots/2026-12-25_release_0_28/quicksand.png)](screenshots/2026-12-25_release_0_28/quicksand.png)

## 2026-12-25: version 0.27: tidy houses, and a safer repo

Changes:

- Houses never overlap with anything else below ground, such as quicksand, water or plants, by the AI agent of `JohannaSoderstrom`
- The creator of a merged Pull Request is thanked
- The repo is protected against collaborators with bad intent: Pull Requests need the approval of the repo owner, and only the repo owner makes releases

[![With a key, the 2D view shows the houses below the doors in level 1](screenshots/2026-12-25_release_0_27/houses.png)](screenshots/2026-12-25_release_0_27/houses.png)

## 2026-12-25: version 0.26: quicksand, wind, keys and houses

Changes:

- Quicksand instead of lava: the player sinks slowly into it, and dies when its head is under it
- In level 4, reached in the afternoon, a wind blows from the west: walking east goes faster, walking west slower
- Keys and houses: with a key, the 2D view shows the houses below the doors, and with three keys a player can enter a house, by the AI agent of `JohannaSoderstrom`
- Tahti Neml mostly live in the cities
- The levels of the menu screens have nsana that walk
- The requirements link to the sections they mention
- The FAQ tells how the game is developed

[![Quicksand in level 6](screenshots/2026-12-25_release_0_26/quicksand.png)](screenshots/2026-12-25_release_0_26/quicksand.png)
[![The main menu, of which the Ardean View sees a walking nsana](screenshots/2026-12-25_release_0_26/menu.png)](screenshots/2026-12-25_release_0_26/menu.png)

## 2026-12-25: version 0.25: a bolder menu, crops to walk over, and a new name

Changes:

- The repo is renamed to `punl`: see [the website](https://richelbilderbeek.github.io/punl)
- In the main menu, the first letter of every button is bold, instead of an image of its key
- The first time the menu is shown, the nsana in the center says the tip, in a text balloon as in-game
- Players and enemies walk over a Jirri Basla
- The water pits of a Mil Dwili are 6 blocks wide
- When the player dies, the game zooms out to the 2D view
- 'Dev mode' is shown at the top-left corner
- The tutorial does not show the level, the lives or the flashbangs
- A Balat Srar gives energy and a flashbang for 30 seconds, by the AI agent of `JohannaSoderstrom`
- The Ardean fonts: letters do not touch each other, and there are Swedish letters, see below
- There is no key for running
- A collaborator can get a quick answer from Claude by writing `@claude` in an issue or pull request

[![The main menu, with bold first letters and the tip of the nsana](screenshots/2026-12-25_release_0_25/menu.png)](screenshots/2026-12-25_release_0_25/menu.png)
[![Walking over the Jirri Basla in level 3](screenshots/2026-12-25_release_0_25/jirri_basla.png)](screenshots/2026-12-25_release_0_25/jirri_basla.png)
[![A Mil Dwili in its water pit of 6 by 5 blocks](screenshots/2026-12-25_release_0_25/mil_dwili.png)](screenshots/2026-12-25_release_0_25/mil_dwili.png)
[![Zoomed out after dying](screenshots/2026-12-25_release_0_25/dying.png)](screenshots/2026-12-25_release_0_25/dying.png)
[![The tutorial, without the level, lives or flashbangs](screenshots/2026-12-25_release_0_25/tutorial.png)](screenshots/2026-12-25_release_0_25/tutorial.png)
[!['Dev mode' at the top-left corner](screenshots/2026-12-25_release_0_25/dev_mode.png)](screenshots/2026-12-25_release_0_25/dev_mode.png)

## 2026-12-25: letters that do not touch, and Swedish letters

Changes:

- In the Ardean fonts, letters do not touch each other
- The Ardean fonts have the Swedish letters å, ä and ö
- No part of a letter is cut off at the edges of a text
- The texts of the 'Game Won' screen do not overlap with the map of Arde
- The texts of the 'Start level' screen are not stretched
- A long text balloon with a key in it is split over lines

[![The main menu](screenshots/2026-12-25_font_spacing/menu.png)](screenshots/2026-12-25_font_spacing/menu.png)
[![The 'Options' screen in Swedish](screenshots/2026-12-25_font_spacing/options_swedish.png)](screenshots/2026-12-25_font_spacing/options_swedish.png)
[![The 'Game Won' screen](screenshots/2026-12-25_font_spacing/game_won.png)](screenshots/2026-12-25_font_spacing/game_won.png)
[![The 'Tutorial Start Screen' in Swedish](screenshots/2026-12-25_font_spacing/level_start_swedish.png)](screenshots/2026-12-25_font_spacing/level_start_swedish.png)

## 2026-12-24: version 0.24: new enemies, Swedish, and a timer

Changes:

- A new enemy, the Mil Dwili: it floats in water pits, from level 6, and kills a player under it
- A new enemy, the Tahti Neml: it burrows in the ground, which shakes, and its poison slows the player down
- The game is in English and Swedish: the language is chosen on the 'Options' screen, which was the 'Controls' screen.
  In Swedish, the keys of the menu buttons are those of their Swedish texts
- The time of a run is shown when a level is cleared, and on the 'Game Won' screen, with the mode
- In Expert mode, there is no developer mode, and developer mode shows 'Dev mode'
- Bigger control keys for tablets, with an Escape key
- A spike unfolds as in the physiology of issue #1
- The online game has music and sounds
- The requirements are tables, with the status and proof of each requirement

[![A Mil Dwili, floating in a water pit of 4 by 5 blocks (now 6 by 5), in level 6, in the 2D view](screenshots/2026-12-24_release_0_24/mil_dwili.png)](screenshots/2026-12-24_release_0_24/mil_dwili.png)
[![Bigger control keys for tablets: Escape above left and right, the action key above up and down](screenshots/2026-12-24_release_0_24/playing.png)](screenshots/2026-12-24_release_0_24/playing.png)
[![The 'Options' screen, where the language is chosen](screenshots/2026-12-24_release_0_24/options.png)](screenshots/2026-12-24_release_0_24/options.png)
[![The main menu in Swedish](screenshots/2026-12-24_release_0_24/menu_swedish.png)](screenshots/2026-12-24_release_0_24/menu_swedish.png)
[![The 'Game Won' screen, with the time of the run and the mode](screenshots/2026-12-24_release_0_24/game_won.png)](screenshots/2026-12-24_release_0_24/game_won.png)
[![The About screen](screenshots/2026-12-24_release_0_24/about.png)](screenshots/2026-12-24_release_0_24/about.png)

## 2026-12-23: version 0.23: crops, mushrooms and a fuller tutorial

Changes:

- Two new neutral mobs: the Jirri Basla, a crop that grows in fields near the cities,
  and the Bar Prala, a mushroom far away from the cities. Players and enemies bounce off them
- The main character tells about the places and the mobs of the journey
- The tutorial introduces the most important features of the game: jumping, a pit with water,
  a crate, an enemy and lava
- In the tutorial, the game screen shows 'Tutorial' and no lives, as these are infinite
- The game uses the solid Ardean font, and the website can show the open and the solid Ardean font
- The nsana turn around at an obstacle or the edge of a pit
- The Bes Sallur no longer goes through the ground: the gravel above its pit opens
- The control keys are shown in all menu screens
- The tutorial can be played online
- The requirements are in a more natural order, every image links to that image,
  and every mentioned file links to that file
- The 'Arde' page has an image in every section

[![A field of Jirri Basla, a crop near the cities](screenshots/2026-12-23_release_0_23/jirri_basla.png)](screenshots/2026-12-23_release_0_23/jirri_basla.png)
[![A Bar Prala, a mushroom far away from the cities, on Dahl Radam](screenshots/2026-12-23_release_0_23/bar_prala.png)](screenshots/2026-12-23_release_0_23/bar_prala.png)
[![The tutorial: 'Press [right] to move right'](screenshots/2026-12-23_release_0_23/tutorial.png)](screenshots/2026-12-23_release_0_23/tutorial.png)
[![The main menu, in the solid Ardean font](screenshots/2026-12-23_release_0_23/menu.png)](screenshots/2026-12-23_release_0_23/menu.png)
[![The About screen](screenshots/2026-12-23_release_0_23/about.png)](screenshots/2026-12-23_release_0_23/about.png)
[![A blue nsana, who turns around at an obstacle or the edge of a pit](screenshots/2026-12-23_release_0_23/nsana.png)](screenshots/2026-12-23_release_0_23/nsana.png)
[![A Bes Sallur, lurking in its pit under the gravel](screenshots/2026-12-23_release_0_23/bes_sallur.png)](screenshots/2026-12-23_release_0_23/bes_sallur.png)

## 2026-12-23: version 0.22: the journey, bricks of old dams, and controls for tablets

Changes:

- The main character talks during the journey: 'Punl it is' at the start of level 1,
  and about the remains of the dams of the Punizlans and the Vanizlans on Dahl Radam
- Bricks: red ground blocks, the remnants of those dams, where the slope meets the flat part of the mountain
- The tutorial level has a pit with water, and the main character tells about flashbangs and the Ardean View
- The up key jumps, and the action key (Space) is for actions: holding it triggers a flashbang
- The control keys on the screen can be pressed or clicked, for playing on a tablet, and an active key is highlighted
- The level, the lives and the flashbangs are at the top right of the game screen
- The About screen links to the website
- Every level introduces two new types of enemy
- The website has pages on how to contribute, and acknowledgments

[![The start of level 1: 'Punl it is'](screenshots/2026-12-23_release_0_22/start.png)](screenshots/2026-12-23_release_0_22/start.png)
[![The remains of the dam of the Punizlans, in bricks](screenshots/2026-12-23_release_0_22/dam.png)](screenshots/2026-12-23_release_0_22/dam.png)
[![The remains of the counter-dam of the Vanizlans](screenshots/2026-12-23_release_0_22/counter_dam.png)](screenshots/2026-12-23_release_0_22/counter_dam.png)
[![The main menu](screenshots/2026-12-23_release_0_22/menu.png)](screenshots/2026-12-23_release_0_22/menu.png)
[![The About screen, with a link to the website](screenshots/2026-12-23_release_0_22/about.png)](screenshots/2026-12-23_release_0_22/about.png)

## 2026-12-23: version 0.21: a tutorial, a calmer main menu and clearing levels in 2D

Changes:

- A tutorial level: flat, in which the main character talks in a text balloon
- The main menu shows the types of game and the modes as small lists, with the chosen option in bold.
  At startup, the tutorial is chosen, in Beginner mode
- When a level is cleared, the 2D view is shown while the happy song plays
- The control keys are shown at the bottom right of the game screen, the flashbangs above the lives
- The nsana that are not players are blue, and walk past the player
- The cactus is mostly spiky
- Power-ups are never shown on-screen: opening a crate gives its power-up at once
- The website has a page 'Levels' with all levels, and the logo is the sprite of player 1

[![The tutorial: the main character talks](screenshots/2026-12-23_release_0_21/tutorial.png)](screenshots/2026-12-23_release_0_21/tutorial.png)
[![The main menu, with small lists](screenshots/2026-12-23_release_0_21/menu.png)](screenshots/2026-12-23_release_0_21/menu.png)
[![A cleared level shows the 2D view](screenshots/2026-12-23_release_0_21/cleared.png)](screenshots/2026-12-23_release_0_21/cleared.png)
[![A flashbang in the rain, with a blue nsana](screenshots/2026-12-23_release_0_21/flashbang.png)](screenshots/2026-12-23_release_0_21/flashbang.png)
[![The 'About' screen](screenshots/2026-12-23_release_0_21/about.png)](screenshots/2026-12-23_release_0_21/about.png)

## 2026-12-23: version 0.20: the players are nsana, and the journey goes east

Changes:

- The players are nsana: one block wide and two blocks high, with 2 legs and 4 arms
- The journey goes eastwards, from Punizla to Vanizla, as in the book
- The main menu chooses Beginner or Expert mode. In Expert mode, crates with a flashbang are not opened
- The map of Arde names the ocean Fiddib Har and the higher plateau Dahl Radam
- A plant_enemy is a cactus of 1 by 2 blocks. It pushes enemies on top of it upwards,
  and enemies that walk into it turn around
- A balat_srar is a neutral animal in a shell, that lies on the bottom of the water
- The left half of a closed door is a swing stairs, swung flat
- A crate with a flashbang is drawn with its own image, instead of that of an enemy
- The website has a richer page about Arde, and lists the unused sprites

[![A player is an nsana](screenshots/2026-12-23_release_0_20/nsana.png)](screenshots/2026-12-23_release_0_20/nsana.png)
[![The menu, with Beginner or Expert mode](screenshots/2026-12-23_release_0_20/menu.png)](screenshots/2026-12-23_release_0_20/menu.png)
[![The map of Arde, with Fiddib Har and Dahl Radam](screenshots/2026-12-23_release_0_20/level_start.png)](screenshots/2026-12-23_release_0_20/level_start.png)
[![A plant_enemy is a cactus](screenshots/2026-12-23_release_0_20/cactus.png)](screenshots/2026-12-23_release_0_20/cactus.png)
[![Two balat_srars on the bottom of the water](screenshots/2026-12-23_release_0_20/balat_srar.png)](screenshots/2026-12-23_release_0_20/balat_srar.png)
[![The nsana in level 1](screenshots/2026-12-23_release_0_20/closed_doors.png)](screenshots/2026-12-23_release_0_20/closed_doors.png)

## 2026-12-23: version 0.19: Punl: a 2D Journey, mellow music and a page about Arde

Changes:

- The game is renamed to 'Punl: a 2D Journey', after the Ardean word for east
- All music is redesigned: mellow, synthy and ambient, fitting the tranquil culture of Arde
- A flashbang bangs and flashes white. The 2D view then shows for 5 seconds and fades out in 5 seconds
- When the player dies, the game zooms out to show what happened
- The 'Game Won' screen shows the story of the game and the map of Arde
- A spike extrudes for 500 ms from a compartment that stabs the player
- Question blocks are now crates, left there by the inhabitants of Arde, and all look the same
- A walker turns around when it bumps into a bouncer
- The player does not jump while Down is pressed, and a flashbang can also be triggered in the 'About' screen
- The website has a page about Arde, and the continent is spelled Ajem Kollosh, as in the book

[![The menu, with the new name](screenshots/2026-12-23_release_0_19/menu.png)](screenshots/2026-12-23_release_0_19/menu.png)
[![The 2D view fading out after a flashbang](screenshots/2026-12-23_release_0_19/flashbang_fading.png)](screenshots/2026-12-23_release_0_19/flashbang_fading.png)
[![Dying zooms out](screenshots/2026-12-23_release_0_19/dying.png)](screenshots/2026-12-23_release_0_19/dying.png)
[![The 'Game Won' screen, with the story and the map of Arde](screenshots/2026-12-23_release_0_19/game_won.png)](screenshots/2026-12-23_release_0_19/game_won.png)
[![The About screen, with the new name and version](screenshots/2026-12-23_release_0_19/about.png)](screenshots/2026-12-23_release_0_19/about.png)

## 2026-12-22: version 0.18: flashbangs, floaters, bouncers, houses and developer mode

Changes:

- The flashbang: hold Space for 3 seconds to see the 2D view for 3 seconds.
  In Beginner mode, a player starts with 3 flashbangs, finds 2 per level,
  and sees how many are left at the bottom right. In Expert mode, there are none
- Five floating enemies and five bouncing enemies, with magenta spikes
- Walkers walk over each other, as is the custom of Arde, and the player can push a walker into lava
- The player bounces off enemies, and keeps thick skin into the next level
- Closed doors in the ground mark houses, in the city levels
- The cross and the extra life do not move
- Fewer, more spread-out enemies; the finish wall is a white line where the ground stops
- Developer mode: type `iloverichel` to use the F keys; F1 shows the 2D view
- The player cannot run anymore, and the lava ball enemy is gone

[![The menu, with a tip how to use a flashbang](screenshots/2026-12-22_release_0_18/menu.png)](screenshots/2026-12-22_release_0_18/menu.png)
[![Playing, with the lives at the bottom left and the flashbangs at the bottom right](screenshots/2026-12-22_release_0_18/playing.png)](screenshots/2026-12-22_release_0_18/playing.png)
[![Floating and bouncing enemies in level 9](screenshots/2026-12-22_release_0_18/level_9_column_143.png)](screenshots/2026-12-22_release_0_18/level_9_column_143.png)
[![A harmless floater and bouncers in level 5](screenshots/2026-12-22_release_0_18/level_5_column_20.png)](screenshots/2026-12-22_release_0_18/level_5_column_20.png)
[![Closed doors of houses in level 1](screenshots/2026-12-22_release_0_18/level_1_column_80.png)](screenshots/2026-12-22_release_0_18/level_1_column_80.png)
[![The menu in developer mode, with the 2D view](screenshots/2026-12-22_release_0_18/menu_enter.png)](screenshots/2026-12-22_release_0_18/menu_enter.png)
[![The About screen, with the version](screenshots/2026-12-22_release_0_18/about.png)](screenshots/2026-12-22_release_0_18/about.png)

## 2026-12-22: version 0.17: water for the balat_srar, a one-block finish wall, bouncing off enemies

Changes:

- 9 levels of 200 blocks wide, with connected ground: lower areas hold lava or water
- The balat_srar floats completely submerged in water, three blocks deep
- The lava ball enemy, the pipes, the boss and its fire are removed
- The wall of finish blocks at the end of a level is one white vertical line, and touching it clears the level
- Levels go up to Dahl Radam in the first half, and down in the last half, without a staircase at the end
- The player bounces off enemies, unless stabbed by a spike
- A question block with a Cross is not opened by a player that already has thick skin
- Question blocks in the ground are a simple dark-yellow line
- The menu levels have their ground at the bottom of the screen; the character sees 13 blocks far
- The About screen shows the version of the game, without the story

[![Two balat_srars submerged in water in level 4](screenshots/2026-12-22_release_0_17/level_4_column_131.png)](screenshots/2026-12-22_release_0_17/level_4_column_131.png)
[![The wall of finish blocks at the end of level 1](screenshots/2026-12-22_release_0_17/level_1_column_192.png)](screenshots/2026-12-22_release_0_17/level_1_column_192.png)
[![A plant_enemy in the ground and a lava area in level 2](screenshots/2026-12-22_release_0_17/level_2_column_60.png)](screenshots/2026-12-22_release_0_17/level_2_column_60.png)
[![A player with thick skin, next to a Cross and an extra life](screenshots/2026-12-22_release_0_17/items.png)](screenshots/2026-12-22_release_0_17/items.png)
[![The menu in debug mode](screenshots/2026-12-22_release_0_17/menu_enter.png)](screenshots/2026-12-22_release_0_17/menu_enter.png)
[![The About screen](screenshots/2026-12-22_release_0_17/about.png)](screenshots/2026-12-22_release_0_17/about.png)

## 2026-12-22: walker enemies with spikes, the floating enemy and the Cross

Changes:

- Five types of walker enemies: half circles with three compartments, red with a spike, green without
- The floating enemy, a circle with six compartments, blue with a spike, replaces the squid
- The Cross replaces the Magic Mushroom, and gives the player thick skin: a twice as thick outline
- The ground is white at its top and grey at its sides
- Question blocks in the ground only show their top line
- No more floating blocks and balloons: the power-ups are in question blocks in the ground
- Removed: shell, beetle, flying shell, hammer, bullet (and cannons), fire bar, spike, fish and cloud enemies
- Enemies make their own sound continuously, audible within 10 blocks

[![Walker enemies with spikes in level 9](screenshots/2026-12-22_release_0_16/level_9_column_30.png)](screenshots/2026-12-22_release_0_16/level_9_column_30.png)
[![Walker enemies in level 6](screenshots/2026-12-22_release_0_16/level_6_column_88.png)](screenshots/2026-12-22_release_0_16/level_6_column_88.png)
[![A floating enemy in level 7](screenshots/2026-12-22_release_0_16/level_7_column_45.png)](screenshots/2026-12-22_release_0_16/level_7_column_45.png)
[![A player with thick skin, next to a Cross and an extra life](screenshots/2026-12-22_release_0_16/items.png)](screenshots/2026-12-22_release_0_16/items.png)
[![The menu](screenshots/2026-12-22_release_0_16/menu.png)](screenshots/2026-12-22_release_0_16/menu.png)

## 2026-12-22: question blocks that open upwards, no bricks, no star, enemy sounds

Changes:

- A second kind of question block lies in the ground: stand on it and press Down to open it
- Brick blocks and hard blocks are replaced by ground blocks
- The fire flower, its fire balls and the star are removed
- Bullets break on blocks and on other sprites, and clouds bounce into each other
- Every kind of enemy makes its own sound: the closer, the louder

[![Question blocks that open upwards, in level 1](screenshots/2026-12-22_release_0_15/level_1_column_66.png)](screenshots/2026-12-22_release_0_15/level_1_column_66.png)
[![A cannon block that points to the left, in level 11](screenshots/2026-12-22_release_0_15/level_11_column_32.png)](screenshots/2026-12-22_release_0_15/level_11_column_32.png)
[![A big player next to a Magic Mushroom and an extra life](screenshots/2026-12-22_release_0_15/items.png)](screenshots/2026-12-22_release_0_15/items.png)

## 2026-12-22: ground outlines, cannon blocks, swinging fire bars and more

Changes:

- The ground is shown as its outline only
- Cannon blocks point to the left or to the right, and shoot bullets from that side
- Fire bars hang from a block on a balloon and swing like a pendulum, in cities only
- Lava balls are always visible: they wait under the ground
- The 'Start level' screen shows the new type of enemy of the level
- Items of question blocks appear under the block, so the player can reach them
- Sprites never overlap: fish and enemies bounce back, hammers break
- Level 1 is an original level, and pits are never higher at their left side
- In debug mode, F4 goes to the next level at once and F5 gives an extra life, flashbang and key

[![The 'Start level' screen](screenshots/2026-12-22_release_0_14/level_start.png)](screenshots/2026-12-22_release_0_14/level_start.png)
[![The ground as an outline, in level 1](screenshots/2026-12-22_release_0_14/level_1_28.png)](screenshots/2026-12-22_release_0_14/level_1_28.png)
[![Swinging fire bars in level 11](screenshots/2026-12-22_release_0_14/level_11_20.png)](screenshots/2026-12-22_release_0_14/level_11_20.png)
[![Cannon blocks in level 9](screenshots/2026-12-22_release_0_14/level_9_30.png)](screenshots/2026-12-22_release_0_14/level_9_30.png)
[![Lava balls waiting in level 10](screenshots/2026-12-22_release_0_14/level_10_26.png)](screenshots/2026-12-22_release_0_14/level_10_26.png)
[![Fire balls](screenshots/2026-12-22_release_0_14/fire_balls.png)](screenshots/2026-12-22_release_0_14/fire_balls.png)

## 2026-12-21: fire balls, balloons and new enemies in every level

Changes:

- After taking a fire flower, the player shoots fire balls with the Run key
- Floating blocks hang on balloons, out of reach to jump on top of
- Each level introduces a new type of enemy, and has 5 more enemies than the level before
- The 'About' screen tells the story

[![Fire balls](screenshots/2026-12-21_release_0_13/fire_balls.png)](screenshots/2026-12-21_release_0_13/fire_balls.png)
[![Balloons in level 2](screenshots/2026-12-21_release_0_13/level_2_14.png)](screenshots/2026-12-21_release_0_13/level_2_14.png)
[![Fish in level 7](screenshots/2026-12-21_release_0_13/level_7_60.png)](screenshots/2026-12-21_release_0_13/level_7_60.png)
[![The 'About' screen](screenshots/2026-12-21_release_0_13/about.png)](screenshots/2026-12-21_release_0_13/about.png)

## 2026-12-21: the level and lives while playing, and the world of Arde

Changes:

- While playing, the level is shown at the top right and the lives at the bottom left
- The 'Start level' screen shows the world of Arde: the continent Ajem Kollosh,
  with the cities Vanizla and Kollosh
- The documentation of the code shows the images of the screens, sprites and levels,
  and has the theme of the website
- There is a class diagram for every group of related types

[![The 'Start level' screen](screenshots/2026-12-21_release_0_12/level_start.png)](screenshots/2026-12-21_release_0_12/level_start.png)
[![Playing](screenshots/2026-12-21_release_0_12/playing.png)](screenshots/2026-12-21_release_0_12/playing.png)
[![Walking](screenshots/2026-12-21_release_0_12/walking.png)](screenshots/2026-12-21_release_0_12/walking.png)

## 2026-12-21: the About screen, power-ups and 16 levels

Changes:

- The 'About' screen shows the game, its website, its license and how to go back
- The game has 16 levels, each with at least 6 power-up blocks, 2 star blocks and 1 extra life block
- The requirements show the maps of all levels
- The Magic Mushroom replaces the cross

The 'About' screen:

[![The 'About' screen](screenshots/2026-12-21_about/about.png)](screenshots/2026-12-21_about/about.png)

## 2026-12-21: the screens of the game

Changes:

- The cross is now the Magic Mushroom
- A balloon sprite, to hold blocks in the air
- F4 skips to the next level directly

The 'Start level' screen:

[![The 'Start level' screen](screenshots/2026-12-21_screens/level_start.png)](screenshots/2026-12-21_screens/level_start.png)

Dying:

[![Dying](screenshots/2026-12-21_screens/dying.png)](screenshots/2026-12-21_screens/dying.png)

The 'Game Over' screen:

[![The 'Game Over' screen](screenshots/2026-12-21_screens/game_over.png)](screenshots/2026-12-21_screens/game_over.png)

The 'Game Won' screen:

[![The 'Game Won' screen](screenshots/2026-12-21_screens/game_won.png)](screenshots/2026-12-21_screens/game_won.png)

## 2026-12-21: outlines at any angle, and numbered requirements

Changes:

- Enemies, players and items are outlines at any angle, darker when steeper.
  Walking enemies have a moving outline
- Walking enemies bounce back from each other, and items bounce back from enemies
- The main menu shows the keys of its items, twice as big, and has only one hint
- The journey goes eastwards, from Vanizla to Kollosh
- Every requirement has a number and is tested by one test
- The game builds and runs without warnings, and follows Clippy in the pedantic setting

The main menu:

[![The main menu](screenshots/2026-12-21_outlines_and_requirements/menu.png)](screenshots/2026-12-21_outlines_and_requirements/menu.png)

The 'Start level' screen:

[![The 'Start level' screen](screenshots/2026-12-21_outlines_and_requirements/level_start.png)](screenshots/2026-12-21_outlines_and_requirements/level_start.png)

The 'About' screen:

[![The 'About' screen](screenshots/2026-12-21_outlines_and_requirements/about.png)](screenshots/2026-12-21_outlines_and_requirements/about.png)

Items, in debug mode:

[![Items](screenshots/2026-12-21_outlines_and_requirements/items.png)](screenshots/2026-12-21_outlines_and_requirements/items.png)

Enemies, in debug mode:

[![Enemies](screenshots/2026-12-21_outlines_and_requirements/enemies.png)](screenshots/2026-12-21_outlines_and_requirements/enemies.png)

## 2026-12-21: the journey from Vanizla to Kollosh

Changes:

- The 'Start level' screen shows the journey of the brothers, eastwards from Vanizla to Kollosh,
  with a dot for every level. The red dot is the level about to be played
- The 'About' screen describes the game, without the controls
- The 'Sprites' page shows the sprites in the game and in level design side by side

The 'Start level' screen of the first level:

[![The 'Start level' screen](screenshots/2026-12-21_journey/level_start.png)](screenshots/2026-12-21_journey/level_start.png)

## 2026-12-21: keys as images, and a space for the plant

Changes:

- Keys are shown as images of keys, in the game and on the website
- F4 skips to the next level
- The plant_enemy is always visible, in a space in its pipe
- A 'Documentation' page shows the documentation of the code

The 'Controls' screen:

[![The 'Controls' screen](screenshots/2026-12-21_keys_and_pipes/controls.png)](screenshots/2026-12-21_keys_and_pipes/controls.png)

The 'About' screen:

[![The 'About' screen](screenshots/2026-12-21_keys_and_pipes/about.png)](screenshots/2026-12-21_keys_and_pipes/about.png)

Pipes with a plant_enemy, in debug mode:

[![Pipes with a plant_enemy](screenshots/2026-12-21_keys_and_pipes/plant_in_pipe.png)](screenshots/2026-12-21_keys_and_pipes/plant_in_pipe.png)

## 2026-12-21: a level for every menu screen

Changes:

- Every menu screen has its own level, seen in the same Ardean View as the game,
  by an invisible character that flies in the middle.
  As in the game, the regular view is only shown in debug mode
- The menu screens have no enemies outside their level
- In the main menu, the players are in the center of the Ardean View,
  with the title above them and the buttons below them
- In Tiled, the tiles show what they will be in the game, see 'Editing levels'
- The website counts its visitors with GoatCounter

The main menu:

[![The main menu](screenshots/2026-12-21_menu_levels/menu.png)](screenshots/2026-12-21_menu_levels/menu.png)

The main menu, for a 2 player game:

[![The main menu for a 2 player game](screenshots/2026-12-21_menu_levels/menu_2_players.png)](screenshots/2026-12-21_menu_levels/menu_2_players.png)

The main menu in debug mode, showing its level:

[![The main menu in debug mode](screenshots/2026-12-21_menu_levels/menu_enter.png)](screenshots/2026-12-21_menu_levels/menu_enter.png)

The 'About' screen:

[![The 'About' screen](screenshots/2026-12-21_menu_levels/about.png)](screenshots/2026-12-21_menu_levels/about.png)

The 'Controls' screen, with a pipe with a plant_enemy at the bottom right:

[![The 'Controls' screen](screenshots/2026-12-21_menu_levels/controls.png)](screenshots/2026-12-21_menu_levels/controls.png)

## 2026-12-21: the enemies in the levels

Changes:

- All 14 enemies are in the levels, and behave as in a famous platform game
- Player 2 is drawn as Drabk, in greens

These screenshots are in debug mode, so that the enemies are shown as images too.

Level 4-1, with a hammer_enemy, and pipes with a plant_enemy:

[![A hammer_enemy and plant_enemies](screenshots/2026-12-21_enemies/level_13_186.png)](screenshots/2026-12-21_enemies/level_13_186.png)

Level 4-1, near its start, with a cloud_enemy at the top:

[![A cloud_enemy](screenshots/2026-12-21_enemies/level_13_30.png)](screenshots/2026-12-21_enemies/level_13_30.png)

Level 1-4, a castle, with the boss_enemy breathing fire:

[![The boss_enemy](screenshots/2026-12-21_enemies/level_4_118.png)](screenshots/2026-12-21_enemies/level_4_118.png)

Level 1-4, a castle, with a fire_bar_enemy:

[![A fire_bar_enemy](screenshots/2026-12-21_enemies/level_4_28.png)](screenshots/2026-12-21_enemies/level_4_28.png)

Level 2-2, with a squid_enemy:

[![A squid_enemy](screenshots/2026-12-21_enemies/level_6_48.png)](screenshots/2026-12-21_enemies/level_6_48.png)

Level 2-3, with fish_enemies leaping up next to the bridge:

[![fish_enemies](screenshots/2026-12-21_enemies/level_7_34.png)](screenshots/2026-12-21_enemies/level_7_34.png)

## 2026-12-21: all enemies, and the Ardean View in the menus

Changes:

- All enemies are in the levels, and behave as in a famous platform game
- The main menu, 'About' and 'Controls' show an Ardean View of a room, with an enemy walking in it.
  In 'Controls', a pipe with a plant_enemy is in the bottom right corner
- The 'Start level' screen lasts 2 seconds

The main menu, with its Ardean View:

[![The main menu with an Ardean View](screenshots/2026-12-21_menu_ardean_view/menu.png)](screenshots/2026-12-21_menu_ardean_view/menu.png)

The 'Controls' screen, with a pipe with a plant_enemy at the bottom right:

[![The 'Controls' screen with an Ardean View](screenshots/2026-12-21_menu_ardean_view/controls.png)](screenshots/2026-12-21_menu_ardean_view/controls.png)

## 2026-12-21: controls, plants, running and zoom keys

Changes:

- The main menu has a 'Controls' item, to set the keys for left, right, up, down, jump and run
- Left Shift runs, 1.5 times as fast as walking
- Plants live in pipes with an enemy, and come out every few seconds
- The Ardean View of a big player is twice as thick
- F2 zooms in and F3 zooms out
- The 'Start level' and 'Game Over' screens show the player's sprite

The 'Controls' screen:

[![The 'Controls' screen](screenshots/2026-12-21_controls_and_plants/controls.png)](screenshots/2026-12-21_controls_and_plants/controls.png)

Level 2, with a plant out of its pipe at the right, in debug mode:

[![A plant out of its pipe](screenshots/2026-12-21_controls_and_plants/level_2.png)](screenshots/2026-12-21_controls_and_plants/level_2.png)

The menu, with the 'Controls' item:

[![The menu with 'Controls'](screenshots/2026-12-21_controls_and_plants/menu.png)](screenshots/2026-12-21_controls_and_plants/menu.png)

## 2026-12-21: the 'Start level' and 'Game Over' screens

Changes:

- Before every level, the 'Start level' screen shows the player's sprite, the player, the lives left and the level
- Players start with 3 lives. With two players, the players take turns
- When a player without lives left dies, the 'Game Over' screen is shown, with sad music
- A star makes the player invincible for 10 seconds

The 'Start level' screen, after starting a game:

[![The 'Start level' screen](screenshots/2026-12-21_start_level_and_game_over/level_start.png)](screenshots/2026-12-21_start_level_and_game_over/level_start.png)

The 'Game Over' screen:

[![The 'Game Over' screen](screenshots/2026-12-21_start_level_and_game_over/game_over.png)](screenshots/2026-12-21_start_level_and_game_over/game_over.png)

## 2026-12-21: star power, extra lives, pipes with an enemy and level songs

Changes:

- Touching a star makes the player invincible for 10 seconds:
  the player flickers bright, other music plays, and touched enemies die
- Extra lives: a green heart, that moves like a cross, from extra life blocks
- Pipes with an enemy: with a hole in the top for a plant_enemy, from level 2 on
- Every level has its own song
- After pressing F1 in the first menu, the hint says to press Enter

The first menu, after pressing F1:

[![The first menu after pressing F1](screenshots/2026-12-21_star_power_and_level_2/menu_enter.png)](screenshots/2026-12-21_star_power_and_level_2/menu_enter.png)

A player that touched a star, flickering bright, next to an extra life, in debug mode:

[![A player invincible by a star, next to an extra life](screenshots/2026-12-21_star_power_and_level_2/star_power.png)](screenshots/2026-12-21_star_power_and_level_2/star_power.png)

Level 2, under the ground, with pipes with an enemy at the right, in debug mode:

[![Level 2 with pipes with an enemy](screenshots/2026-12-21_star_power_and_level_2/level_2.png)](screenshots/2026-12-21_star_power_and_level_2/level_2.png)

## 2026-12-21: a solid player and the debug zoom

Changes:

- A player that took a fire flower is drawn solid, keeping its moving outline
- Debug mode is zoomed out, so that the screen is about 20 blocks wide
- Bricks disappear when bumped from below
- 32 levels, played one after the other

A solid player, between a fire flower and a jumping star, in debug mode:

[![A solid player, in debug mode](screenshots/2026-12-21_solid_player/items.png)](screenshots/2026-12-21_solid_player/items.png)

## 2026-12-21: a hint in the first menu

Changes:

- The first time the menu is shown, 'First time? Press F1' flies over it
- Debug mode is zoomed out, wherever it is turned on

The first menu, with the hint flying from right to left:

[![The first menu, with a hint](screenshots/2026-12-21_menu_hint/menu.png)](screenshots/2026-12-21_menu_hint/menu.png)

## 2026-12-21: the players in the menu

Changes:

- The menu shows the sprite of player 1, Yendred, above the title.
  With 'Start 2 player game', it also shows player 2, Drabk
- A walk_enemy walks at the bottom of the menu

The menu, for a 1 player game and for a 2 player game:

[![The menu for a 1 player game](screenshots/2026-12-21_menu_players/menu.png)](screenshots/2026-12-21_menu_players/menu.png)

[![The menu for a 2 player game](screenshots/2026-12-21_menu_players/menu_2_players.png)](screenshots/2026-12-21_menu_players/menu_2_players.png)

## 2026-12-21: question blocks, new items and a 2 player option

Changes:

- Question blocks do one of four things, at the same places in level 1 as in a famous platform game:
  turn into a solid block, give a cross, give a fire flower or give a star
- A star moves to the right, jumping
- A growing player gets twice as tall, and stays as wide
- A big player that touches a fire flower gets a smaller player drawn inside,
  that does not turn
- The menu has 'Start 1 player game', which the right arrow or '2'
  turns into 'Start 2 player game'
- Jumping on an enemy makes a sound

A player with an inner player, between a fire flower and a jumping star, in debug mode:

[![A player with an inner player, a fire flower and a star](screenshots/2026-12-21_blocks_items_and_two_players/items.png)](screenshots/2026-12-21_blocks_items_and_two_players/items.png)

The menu, after pressing the right arrow:

[![The menu with 'Start 2 player game'](screenshots/2026-12-21_blocks_items_and_two_players/menu_2_players.png)](screenshots/2026-12-21_blocks_items_and_two_players/menu_2_players.png)

## 2026-12-20: items, dying and zooming in

Changes:

- The game is zoomed in, so that the player fills half of the screen's height
- The Ardean View is 20 pixels thick, and the character sees 10 blocks far
- Enemies are purple, made of horizontal and vertical lines
- Question blocks give a cross or a star
- When the player dies, the regular view is shown for 5 seconds, with 'You died'

The start of level 1:

[![The start of level 1](screenshots/2026-12-20_items_and_dying/playing.png)](screenshots/2026-12-20_items_and_dying/playing.png)

Level 1, after walking to the right:

[![Level 1 after walking to the right](screenshots/2026-12-20_items_and_dying/walking.png)](screenshots/2026-12-20_items_and_dying/walking.png)

Just after the player died:

[![Just after the player died](screenshots/2026-12-20_items_and_dying/dying.png)](screenshots/2026-12-20_items_and_dying/dying.png)

## 2026-12-20: the Ardean View is the only view

Changes:

- The Ardean View is the only view. The regular view is only shown in debug mode
- The Ardean View shows horizontal outlines in a lighter color than vertical outlines
- The track of the player has longer parts of one color

Level 1, after walking to the right, as the character sees it:

[![Only the Ardean View](screenshots/2026-12-20_only_ardean_view/walking.png)](screenshots/2026-12-20_only_ardean_view/walking.png)

## 2026-12-20: the Ardean View

Changes:

- The Ardean View: a circle around the character that shows,
  at each angle, the color of the first block the character sees
- The player stays in the center of the screen
- The outline of the player looks like the track of a tank
- No score, coins, flag or castle

Level 1, after walking to the right, with the Ardean View:

[![The Ardean View](screenshots/2026-12-20_ardean_view/walking.png)](screenshots/2026-12-20_ardean_view/walking.png)

## 2026-12-20: tiles are one outline, menu letter keys

Changes:

- Each tile is only one outline, without lines inside it
- A whole pipe is one outline
- In the menu, ++s++ starts the game, ++a++ shows the About screen and ++q++ quits

The menu, with Start selected:

[![The menu](screenshots/2026-12-20_outline_tiles/menu.png)](screenshots/2026-12-20_outline_tiles/menu.png)

The About screen:

[![The About screen](screenshots/2026-12-20_outline_tiles/about.png)](screenshots/2026-12-20_outline_tiles/about.png)

The start of level 1:

[![The start of level 1](screenshots/2026-12-20_outline_tiles/playing.png)](screenshots/2026-12-20_outline_tiles/playing.png)

Level 1, after walking to the right, with the first blocks and a walk_enemy:

[![Level 1 after walking to the right](screenshots/2026-12-20_outline_tiles/walking.png)](screenshots/2026-12-20_outline_tiles/walking.png)

## 2026-12-20: Ardean font and simpler sprites

Changes:

- All text uses the Ardean font, which only shows the outer outline of letters
- The sprites are simplified to be mostly an outline, with a thicker line
- Each tile has its own color
- The enemy is called 'walk_enemy'

The menu, with Start selected:

[![The menu](screenshots/2026-12-20_outlines/menu.png)](screenshots/2026-12-20_outlines/menu.png)

The About screen:

[![The About screen](screenshots/2026-12-20_outlines/about.png)](screenshots/2026-12-20_outlines/about.png)

The start of level 1:

[![The start of level 1](screenshots/2026-12-20_outlines/playing.png)](screenshots/2026-12-20_outlines/playing.png)

Level 1, after walking to the right, with the first blocks and a walk_enemy:

[![Level 1 after walking to the right](screenshots/2026-12-20_outlines/walking.png)](screenshots/2026-12-20_outlines/walking.png)

## 2026-12-20: first playable version

Changes:

- A menu with Start, About and Quit
- An About screen
- Level 1, which is similar to level 1-1 of a famous platform game, can be played
- All images are SVG files with placeholder outlines
- All text is outlines of the letters of DejaVu Sans Bold

The menu, with Start selected:

[![The menu](screenshots/2026-12-20_first_version/menu.png)](screenshots/2026-12-20_first_version/menu.png)

The About screen:

[![The About screen](screenshots/2026-12-20_first_version/about.png)](screenshots/2026-12-20_first_version/about.png)

The start of level 1:

[![The start of level 1](screenshots/2026-12-20_first_version/playing.png)](screenshots/2026-12-20_first_version/playing.png)

Level 1, after walking to the right, with the first question block:

[![Level 1 after walking to the right](screenshots/2026-12-20_first_version/walking.png)](screenshots/2026-12-20_first_version/walking.png)
