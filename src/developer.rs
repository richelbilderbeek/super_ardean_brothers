//! Developer mode, for the developers of the game, to test it.
//! Developer mode is turned on by typing `iloverichel` anywhere, and cannot be turned off.
//! All F keys are part of developer mode: F1 shows and hides the 2D view.

use crate::svg::outlined_text;
use bevy::prelude::*;

/// The key that shows and hides the 2D view, in developer mode
pub const TWO_D_VIEW_KEY: KeyCode = KeyCode::F1;

/// The text shown in developer mode
#[must_use]
pub fn developer_text(language: crate::locale::Language) -> String {
    crate::locale::tr(language, "dev-mode")
}

/// The height of the developer text
pub const DEVELOPER_TEXT_SIZE: f32 = 20.0;

/// What to type, anywhere, to turn on developer mode: all letters in lowercase, without spaces
pub const DEVELOPER_CODE: &str = "iloverichel";

/// Is the game in developer mode? Once on, it cannot be turned off
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct DeveloperMode(pub bool);

/// Is the 2D view shown, in developer mode?
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct TwoDView(pub bool);

/// The last keys typed, as letters, to see if the developer code is typed
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Typed(pub String);

/// Marks the text shown in developer mode
#[derive(Component)]
pub struct DeveloperText;

/// Marks the pling heard when developer mode is turned on
#[derive(Component)]
pub struct PlingSound;

pub struct DeveloperPlugin;

impl Plugin for DeveloperPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DeveloperMode>()
            .add_systems(
                OnEnter(crate::app_state::AppState::LevelStart),
                no_developer_mode_in_expert_mode,
            )
            .add_systems(
                OnEnter(crate::app_state::AppState::Playing),
                no_developer_mode_in_expert_mode,
            )
            .init_resource::<TwoDView>()
            .init_resource::<Typed>()
            .add_systems(Startup, spawn_developer_text)
            .add_systems(
                Update,
                (
                    type_developer_code,
                    toggle_two_d_view.run_if(in_developer_mode),
                    show_developer_text.run_if(resource_changed::<DeveloperMode>),
                    translate_developer_text
                        .run_if(resource_exists_and_changed::<crate::locale::Language>),
                )
                    .chain(),
            );
    }
}

/// Is the game in developer mode?
#[must_use]
pub fn in_developer_mode(developer_mode: Option<Res<DeveloperMode>>) -> bool {
    developer_mode.is_some_and(|mode| mode.0)
}

/// The developer text, at the top-left of the screen, above the level and everything else
fn spawn_developer_text(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Option<Res<crate::locale::Language>>,
) {
    let language = language.as_deref().copied().unwrap_or_default();
    commands.spawn((
        DeveloperText,
        outlined_text(&mut images, &developer_text(language), DEVELOPER_TEXT_SIZE),
        Node {
            position_type: PositionType::Absolute,
            left: px(8),
            top: px(4),
            ..default()
        },
        GlobalZIndex(i32::MAX),
        Visibility::Hidden,
    ));
}

/// The character typed by pressing a key: a letter, in uppercase when Shift is held,
/// or '#' for any other key
#[must_use]
pub fn typed_character(key: KeyCode, shift: bool) -> char {
    let letter = format!("{key:?}")
        .strip_prefix("Key")
        .filter(|rest| rest.len() == 1)
        .and_then(|rest| rest.chars().next());
    match letter {
        Some(letter) if shift => letter.to_ascii_uppercase(),
        Some(letter) => letter.to_ascii_lowercase(),
        None => '#',
    }
}

/// A game in Expert mode is played without developer mode
fn no_developer_mode_in_expert_mode(
    mode: Res<crate::flashbang::GameMode>,
    mut developer_mode: ResMut<DeveloperMode>,
) {
    if *mode == crate::flashbang::GameMode::Expert && developer_mode.0 {
        developer_mode.0 = false;
    }
}

/// Typing the developer code turns on developer mode, with a pling
fn type_developer_code(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    asset_server: Option<Res<AssetServer>>,
    mut typed: ResMut<Typed>,
    mut developer_mode: ResMut<DeveloperMode>,
) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    for key in keys.get_just_pressed() {
        if matches!(key, KeyCode::ShiftLeft | KeyCode::ShiftRight) {
            continue;
        }
        typed.0.push(typed_character(*key, shift));
        let length = DEVELOPER_CODE.len();
        if typed.0.len() > length {
            typed.0.remove(0);
        }
        if typed.0 == DEVELOPER_CODE && !developer_mode.0 {
            developer_mode.0 = true;
            if let Some(asset_server) = &asset_server {
                commands.spawn((
                    PlingSound,
                    AudioPlayer::<AudioSource>::new(asset_server.load("sounds/pling.ogg")),
                    PlaybackSettings::DESPAWN,
                ));
            }
        }
    }
}

fn toggle_two_d_view(keys: Res<ButtonInput<KeyCode>>, mut two_d_view: ResMut<TwoDView>) {
    if keys.just_pressed(TWO_D_VIEW_KEY) {
        two_d_view.0 = !two_d_view.0;
    }
}

/// The developer text is in the chosen language
fn translate_developer_text(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    language: Res<crate::locale::Language>,
    texts: Query<Entity, With<DeveloperText>>,
) {
    for entity in &texts {
        commands.entity(entity).insert(outlined_text(
            &mut images,
            &developer_text(*language),
            DEVELOPER_TEXT_SIZE,
        ));
    }
}

fn show_developer_text(
    developer_mode: Res<DeveloperMode>,
    mut texts: Query<&mut Visibility, With<DeveloperText>>,
) {
    for mut visibility in &mut texts {
        *visibility = if developer_mode.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::svg::OutlinedText;
    use crate::test_utils::*;

    fn developer_text_visibility(app: &mut App) -> Visibility {
        let mut query = app
            .world_mut()
            .query_filtered::<&Visibility, With<DeveloperText>>();
        *query.single(app.world()).unwrap()
    }

    /// Type a text, key by key
    fn type_text(app: &mut App, text: &str) {
        for character in text.chars() {
            let key = match character {
                ' ' => KeyCode::Space,
                letter => {
                    let name = format!("Key{}", letter.to_ascii_uppercase());
                    [
                        KeyCode::KeyA,
                        KeyCode::KeyC,
                        KeyCode::KeyE,
                        KeyCode::KeyH,
                        KeyCode::KeyI,
                        KeyCode::KeyL,
                        KeyCode::KeyO,
                        KeyCode::KeyR,
                        KeyCode::KeyV,
                    ]
                    .into_iter()
                    .find(|key| format!("{key:?}") == name)
                    .unwrap()
                }
            };
            press(app, key);
        }
    }

    fn developer_mode(app: &App) -> bool {
        app.world().resource::<DeveloperMode>().0
    }

    /// Tests R20.1: Developer mode is turned on by typing `iloverichel` anywhere:
    /// all letters in lowercase, without spaces. A pling is heard when developer mode is turned on.
    /// Developer mode cannot be turned off
    #[test]
    fn typing_iloverichel_turns_on_developer_mode() {
        let mut app = test_app_without_developer_mode();
        assert!(!developer_mode(&app));
        assert_eq!(developer_text_visibility(&mut app), Visibility::Hidden);
        // With a space, nothing happens
        type_text(&mut app, "ilove richel");
        assert!(!developer_mode(&app));
        // In uppercase, nothing happens
        hold(&mut app, KeyCode::ShiftLeft);
        type_text(&mut app, "iloverichel");
        release(&mut app, KeyCode::ShiftLeft);
        assert!(!developer_mode(&app));
        type_text(&mut app, "iloverichel");
        assert!(developer_mode(&app));
        assert_eq!(count::<PlingSound>(&mut app), 1);
        assert_eq!(developer_text_visibility(&mut app), Visibility::Inherited);
        // It cannot be turned off: not by typing it again, nor by pressing F1
        type_text(&mut app, "iloverichel");
        press(&mut app, KeyCode::F1);
        assert!(developer_mode(&app));
        // Also while playing
        let mut app = test_app_without_developer_mode();
        go_to(&mut app, AppState::Playing);
        type_text(&mut app, "iloverichel");
        assert!(developer_mode(&app));
    }

    /// Tests R20.2: All F keys (F1, F2, etc.) are part of developer mode:
    /// when the game is not in developer mode, the F keys have no effect
    #[test]
    fn f_keys_have_no_effect_outside_of_developer_mode() {
        let mut app = test_app_without_developer_mode();
        go_to(&mut app, AppState::Playing);
        app.update();
        let lives = app.world().resource::<crate::players::Players>().lives();
        let zoom = main_camera_zoom(&mut app);
        for key in [
            KeyCode::F1,
            KeyCode::F2,
            KeyCode::F3,
            KeyCode::F4,
            KeyCode::F5,
        ] {
            press(&mut app, key);
        }
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(false));
        assert_eq!(
            app.world().resource::<crate::players::Players>().lives(),
            lives
        );
        assert!((main_camera_zoom(&mut app) - zoom).abs() < 0.0001);
        assert_eq!(
            app.world().resource::<crate::game::LevelNumber>().0,
            1,
            "F4 does not skip a level"
        );
        assert_eq!(typed_character(KeyCode::KeyA, false), 'a');
        assert_eq!(typed_character(KeyCode::KeyA, true), 'A');
        assert_eq!(typed_character(KeyCode::Digit1, false), '#');
    }

    /// Tests R20.3: F1 shows the 2D view: pressing it shows the 2D view, pressing it again hides it
    #[test]
    fn f1_shows_and_hides_the_two_d_view() {
        let mut app = test_app();
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(true));
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(false));
    }

    #[test]
    fn the_two_d_view_works_while_playing() {
        let mut app = test_app();
        go_to(&mut app, AppState::Playing);
        press(&mut app, KeyCode::F1);
        assert_eq!(*app.world().resource::<TwoDView>(), TwoDView(true));
    }

    /// Tests R20.7: Developer mode can only be triggered by users that have a keyboard
    #[test]
    fn developer_mode_needs_a_keyboard() {
        // The keys that can be pressed on the screen are the control keys, of which none is a letter
        let bindings = crate::controls::KeyBindings::default();
        for action in crate::controls::Action::ALL {
            let key = bindings.key(action);
            assert!(!format!("{key:?}").starts_with("Key"), "{key:?}");
        }
        assert!(
            DEVELOPER_CODE
                .chars()
                .all(|letter| letter.is_ascii_lowercase())
        );
    }

    /// Tests R13.16: Whenever the game is in developer mode, this is displayed by showing the text
    /// 'Dev mode' at the top-left corner of the screen
    #[test]
    fn developer_mode_shows_dev_mode_at_the_top_left() {
        let mut app = test_app_without_developer_mode();
        assert_eq!(developer_text_visibility(&mut app), Visibility::Hidden);
        type_text(&mut app, "iloverichel");
        assert_eq!(developer_text_visibility(&mut app), Visibility::Inherited);
        let (text, node) = app
            .world_mut()
            .query_filtered::<(&OutlinedText, &Node), With<DeveloperText>>()
            .single(app.world())
            .map(|(text, node)| (text.0.clone(), node.clone()))
            .unwrap();
        assert_eq!(text, "Dev mode");
        assert_ne!(node.left, Val::Auto);
        assert_eq!(node.right, Val::Auto);
        // Above the level, that is at the top-left too
        assert!(
            matches!(node.top, Val::Px(top) if top + DEVELOPER_TEXT_SIZE <= crate::game::HUD_TOP)
        );
    }

    /// Tests R20.8: Developer mode is disabled whenever the user starts a game in Expert mode
    #[test]
    fn developer_mode_is_disabled_in_expert_mode() {
        let mut app = test_app();
        // In Beginner mode, developer mode stays
        go_to(&mut app, AppState::LevelStart);
        assert!(app.world().resource::<DeveloperMode>().0);
        go_to(&mut app, AppState::Menu);
        app.insert_resource(crate::flashbang::GameMode::Expert);
        go_to(&mut app, AppState::LevelStart);
        assert!(!app.world().resource::<DeveloperMode>().0);
    }
}
