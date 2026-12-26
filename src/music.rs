//! The music of the game: retro game songs.
//! The menu song is created by `scripts/create_music.py`,
//! the song of every level by `scripts/create_level_music.py`

use crate::app_state::AppState;
use crate::game::LevelNumber;
use bevy::prelude::*;

/// The path of the song, in the assets folder
pub const MUSIC_PATH: &str = "music/theme.ogg";

/// The path of the song of a level, in the assets folder
#[must_use]
pub fn level_music_path(number: usize) -> String {
    format!("music/level_{number}.ogg")
}

/// Marks the music
#[derive(Component)]
pub struct Music;

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), play_level_song)
            .add_systems(OnEnter(AppState::Menu), play_menu_song)
            // The opening sequence plays the theme of the game, which goes on in the menu
            .add_systems(OnEnter(AppState::Opening), play_menu_song);
    }
}

/// Play a song over and over again, instead of the song that played
fn play_song(
    commands: &mut Commands,
    asset_server: &AssetServer,
    music: &Query<Entity, With<Music>>,
    path: String,
) {
    for entity in music {
        commands.entity(entity).try_despawn();
    }
    commands.spawn((
        Music,
        AudioPlayer::<AudioSource>::new(asset_server.load(path)),
        PlaybackSettings::LOOP,
    ));
}

/// When a level starts, its own song plays
fn play_level_song(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    level_number: Res<LevelNumber>,
    music: Query<Entity, With<Music>>,
) {
    play_song(
        &mut commands,
        &asset_server,
        &music,
        level_music_path(level_number.0),
    );
}

/// In the menu, the menu song plays, also when the game starts.
/// The music stops when the game quits
fn play_menu_song(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    music: Query<Entity, With<Music>>,
    players: Query<&AudioPlayer<AudioSource>, With<Music>>,
) {
    let menu_song_plays = players.iter().any(|player| {
        player
            .0
            .path()
            .is_some_and(|path| path.to_string() == MUSIC_PATH)
    });
    if !menu_song_plays {
        play_song(&mut commands, &asset_server, &music, MUSIC_PATH.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    #[test]
    fn music_starts_when_the_game_starts() {
        let mut app = test_app();
        assert_eq!(count::<Music>(&mut app), 1);
    }

    /// Tests R18.1: The menu has a piece of retro game music that fits the game
    #[test]
    fn music_plays_over_and_over() {
        let mut app = test_app();
        let mut query = app
            .world_mut()
            .query_filtered::<&PlaybackSettings, With<Music>>();
        let mode = query.single(app.world()).unwrap().mode;
        assert!(matches!(mode, bevy::audio::PlaybackMode::Loop));
    }

    #[test]
    fn music_file_exists() {
        assert!(std::path::Path::new("assets").join(MUSIC_PATH).exists());
    }

    /// The path of the song that the music plays
    fn music_path(app: &mut App) -> String {
        let mut query = app
            .world_mut()
            .query_filtered::<&AudioPlayer<AudioSource>, With<Music>>();
        let players: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(players.len(), 1);
        players[0].0.path().unwrap().to_string()
    }

    /// Tests R18.2: Every level has its own song, which plays when the level starts
    #[test]
    fn every_level_has_its_own_song() {
        let mut app = test_app();
        assert_eq!(music_path(&mut app), MUSIC_PATH);
        app.world_mut().insert_resource(crate::game::LevelNumber(5));
        let path = temp_level_path("music");
        crate::level::Level::new(10, 15).save(&path).unwrap();
        app.insert_resource(crate::game::LevelPath(path));
        go_to(&mut app, crate::app_state::AppState::Playing);
        app.update();
        assert_eq!(music_path(&mut app), level_music_path(5));
        // Back in the menu, the menu song plays
        go_to(&mut app, crate::app_state::AppState::Menu);
        app.update();
        assert_eq!(music_path(&mut app), MUSIC_PATH);
    }

    /// The brightness of a song: the frequency, in Hz, of the sine wave
    /// whose loudness changes as quickly as the song's. High notes, noise
    /// and the sharp edges of beeps make a song bright
    fn brightness(path: &std::path::Path) -> f64 {
        let file = std::fs::File::open(path).unwrap();
        let decoder = rodio::Decoder::try_from(file).unwrap();
        let sample_rate = f64::from(rodio::Source::sample_rate(&decoder).get());
        let channels = usize::from(rodio::Source::channels(&decoder).get());
        let samples: Vec<f64> = decoder.step_by(channels).map(f64::from).collect();
        let power: f64 = samples.iter().map(|x| x * x).sum();
        let change: f64 = samples.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
        (change / power).sqrt() * sample_rate / (2.0 * std::f64::consts::PI)
    }

    /// Tests R18.3: All music fits the tranquil culture of Arde: it has a retro vibe,
    /// yet is smooth, mellow, synthy and ambient instead of beeps and blips,
    /// without too many high notes
    #[test]
    fn all_music_is_mellow() {
        for entry in std::fs::read_dir("assets/music").unwrap() {
            let path = entry.unwrap().path();
            let brightness = brightness(&path);
            assert!(
                brightness < 500.0,
                "{} is too bright: {brightness} Hz",
                path.display()
            );
        }
    }

    /// Helps to test R18.2: Every level has its own song, which plays when the level starts
    #[test]
    fn the_songs_of_the_levels_exist_and_differ() {
        let mut songs = std::collections::HashSet::new();
        for number in 1..=crate::level::LEVEL_COUNT {
            let path = std::path::Path::new("assets").join(level_music_path(number));
            songs.insert(std::fs::read(&path).unwrap());
        }
        songs.insert(std::fs::read(std::path::Path::new("assets").join(MUSIC_PATH)).unwrap());
        assert_eq!(songs.len(), crate::level::LEVEL_COUNT + 1);
    }

    /// Tests R18.8: No sound is harsh or distorted: no sound is louder than the maximum,
    /// and the sounds of the enemies and neutral mobs have no high hiss
    #[test]
    fn no_sound_is_harsh_or_distorted() {
        for entry in std::fs::read_dir("assets/sounds").unwrap() {
            let path = entry.unwrap().path();
            let file = std::fs::File::open(&path).unwrap();
            let decoder = rodio::Decoder::try_from(file).unwrap();
            let peak = decoder.map(f32::abs).fold(0.0, f32::max);
            assert!(peak < 0.99, "{}: {peak}", path.display());
        }
        let creatures = crate::enemy_sounds::enemy_sound_names()
            .into_iter()
            .chain(crate::enemy_sounds::mob_sound_names());
        for name in creatures {
            let path = format!("assets/{}", crate::enemy_sounds::enemy_sound_path(name));
            let found = brightness(std::path::Path::new(&path));
            assert!(found < 1500.0, "{name}: {found} Hz");
        }
    }
}
