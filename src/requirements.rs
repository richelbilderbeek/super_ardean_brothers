//! The requirements of the game, in `docs/requirements.md`.
//!
//! Each requirement has a number, such as R1.2.
//! Each requirement that is done is tested by one minimal test,
//! of which the documentation says which requirement it tests, such as `/// Tests R1.2: ...`.

/// The numbers of the requirements, and if these are done
#[must_use]
pub fn requirements(text: &str) -> Vec<(String, bool)> {
    text.lines()
        .filter_map(requirement_row)
        .map(|(number, _, status, _)| (number.to_string(), status == "Done"))
        .collect()
}

/// The number, text, status and proof of the requirement in a row of a table of requirements,
/// such as `| R1.2 | Each requirement has a number | Done | [1](...) |`
#[must_use]
pub fn requirement_row(line: &str) -> Option<(&str, &str, &str, &str)> {
    let cells: Vec<&str> = line
        .strip_prefix("| R")?
        .strip_suffix(" |")?
        .split(" | ")
        .collect();
    let [number, text, status, proof] = cells[..] else {
        return None;
    };
    Some((&line[2..3 + number.len()], text, status, proof))
}

/// The numbers of the requirements that a source file tests, one for every test
#[must_use]
pub fn tested(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| {
            let rest = line.trim_start().strip_prefix("/// Tests R")?;
            Some(format!("R{}", rest.split(':').next()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All Rust files of the game, with their text
    fn sources() -> Vec<(String, String)> {
        let mut files = Vec::new();
        for folder in ["src", "examples", "tests"] {
            let Ok(entries) = std::fs::read_dir(folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|extension| extension == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    files.push((path.display().to_string(), text));
                }
            }
        }
        files
    }

    /// Helps to test R1.2: Each requirement has a number, `Ra.b`, where `a` is its section and `b` its place
    #[test]
    fn requirements_are_read_with_their_numbers() {
        assert_eq!(
            requirements(
                "# Title\n| ID | Requirement | Status |\n|----|----|----|\n\
                 | R1.1 | Done | Done | [1](a) |\n| R1.1.1 | Not done | To do | [1](b) |\ntext"
            ),
            vec![("R1.1".to_string(), true), ("R1.1.1".to_string(), false)]
        );
        // A row with too few cells is not a requirement
        assert_eq!(requirement_row("| R1.1 | Too few cells |"), None);
        assert_eq!(
            tested("    /// Tests R3.2: Something\n    /// Other\n"),
            vec!["R3.2".to_string()]
        );
    }

    /// Tests R1.2: Each requirement has a number, `Ra.b`, where `a` is its section and `b` its
    /// place in the section (and `Ra.b.c` for a part of a requirement)
    /// Tests R1.2.1: Each requirement that is done is tested by one minimal test, of which the
    /// documentation says which requirement it tests, such as `/// Tests R1.2: ...`
    #[test]
    fn every_requirement_that_is_done_is_tested_by_one_test() {
        let text = std::fs::read_to_string("docs/requirements.md").unwrap();
        let requirements = requirements(&text);
        let mut numbers: Vec<&String> = requirements.iter().map(|(number, _)| number).collect();
        numbers.dedup();
        assert_eq!(numbers.len(), requirements.len(), "Every number is unique");
        let tested: Vec<String> = sources()
            .iter()
            .flat_map(|(_, source)| tested(source))
            .collect();
        let mut problems = Vec::new();
        for (number, done) in &requirements {
            let count = tested.iter().filter(|tested| *tested == number).count();
            if *done && count != 1 {
                problems.push(format!("{number} is tested {count} times"));
            }
        }
        for number in &tested {
            if !requirements
                .iter()
                .any(|(requirement, _)| requirement == number)
            {
                problems.push(format!("{number} is tested, but is not a requirement"));
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// The text of a file of the repository
    /// Tests R1.3: The section headings are numbered successively, starting at 1,
    /// and the requirements of a section start with the number of their section
    #[test]
    fn sections_and_requirements_are_numbered_successively() {
        let text = read("docs/requirements.md");
        let mut section = 0;
        let mut numbers: Vec<usize> = Vec::new();
        for line in text.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                section += 1;
                assert!(heading.starts_with(&format!("{section}. ")), "{heading}");
                numbers.clear();
                continue;
            }
            let Some((number, _, _, _)) = requirement_row(line) else {
                continue;
            };
            let parts: Vec<usize> = number[1..]
                .split('.')
                .map(|part| part.parse().unwrap())
                .collect();
            assert_eq!(parts[0], section, "{line}");
            let depth = parts.len() - 1;
            numbers.truncate(depth);
            numbers.resize(depth, 0);
            numbers[depth - 1] += 1;
            assert_eq!(&parts[1..], &numbers[..], "{line}");
        }
        assert!(text.contains("## 1. Requirements"));
    }

    fn read(path: &str) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    /// Tests R2.1: The game is called 'Punl: a 2D Journey'
    #[test]
    fn the_game_is_called_punl() {
        assert!(read("src/main.rs").contains("\"Punl: a 2D Journey\""));
    }

    /// Tests R3.9: The Rust crate of the game is `punl`
    #[test]
    fn the_crate_is_punl() {
        assert!(read("Cargo.toml").contains("name = \"punl\""));
        assert!(!read("Cargo.toml").contains(&["super", "ardean", "brothers"].join("_")));
    }

    /// The rows of the table in the 'Animations' section of the 'Graphics' page
    fn animation_rows() -> Vec<String> {
        let page = read("docs/graphics.md");
        let section = page.split("## Animations").nth(1).unwrap_or_default();
        section
            .lines()
            .filter(|line| line.starts_with("| [!["))
            .map(str::to_string)
            .collect()
    }

    /// Tests R22.28: A 'Graphics' page shows all graphics of the game. Its 'Sprites' section has
    /// what used to be on the 'Sprites' page
    /// Tests R22.28.1: The 'Graphics' page has an 'Animations' section
    #[test]
    fn a_graphics_page_with_sprites_and_animations() {
        let page = read("docs/graphics.md");
        assert!(page.starts_with("# Graphics"));
        assert!(page.contains("\n## Sprites\n"));
        assert!(page.contains("\n## Animations\n"));
        assert!(page.contains("[`player_1.svg`](sprites/player_1.svg)"));
        assert!(!std::path::Path::new("docs/sprites.md").exists());
        assert!(read("zensical.toml").contains(r#"{ "Graphics" = "graphics.md" }"#));
    }

    /// Tests R22.28.2: The 'Animations' section of the 'Graphics' page shows all animations in a
    /// table with the columns 'Animation' and 'Description'
    #[test]
    fn the_animations_are_in_a_table() {
        let page = read("docs/graphics.md");
        let section = page.split("## Animations").nth(1).unwrap_or_default();
        assert!(section.contains("| Animation | Description |"));
        let rows = animation_rows();
        let names: Vec<String> = std::fs::read_dir("assets/animations")
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .map(|path| path.strip_prefix("assets/").unwrap().display().to_string())
            .collect();
        assert!(names.len() >= 9);
        for name in names {
            assert!(
                rows.iter().any(|row| row.contains(&format!("]({name})"))),
                "{name}"
            );
        }
    }

    /// Tests R22.28.3: In the 'Animations' section of the 'Graphics' page, the 'Animation' column
    /// shows the animation. Clicking the animation goes to its file in the GitHub repository
    #[test]
    fn clicking_an_animation_goes_to_its_file() {
        let rows = animation_rows();
        assert!(rows.len() >= 9);
        for row in rows {
            let name = row.split("](").nth(1).unwrap().split(')').next().unwrap();
            assert!(name.starts_with("animations/"), "{row}");
            assert!(
                std::path::Path::new(name)
                    .extension()
                    .is_some_and(|e| e == "svg"),
                "{row}"
            );
            assert!(std::path::Path::new(&format!("assets/{name}")).exists());
            let link =
                format!("(https://github.com/richelbilderbeek/punl/blob/main/assets/{name})");
            assert!(row.contains(&link), "{row}");
            let svg = read(&format!("assets/{name}"));
            assert!(svg.contains("<animate "), "{name}");
        }
    }

    /// Tests R22.28.4: In the 'Animations' section of the 'Graphics' page, the 'Description' column
    /// describes what the animation is about
    #[test]
    fn every_animation_has_a_description() {
        let rows = animation_rows();
        assert!(rows.len() >= 9);
        for row in rows {
            let description = row.trim_end_matches('|').rsplit('|').next().unwrap().trim();
            assert!(description.split_whitespace().count() >= 8, "{row}");
        }
    }

    /// The colors of the lines of the outline of a sprite, as hue (0 to 360), saturation and value
    /// (0 to 1)
    fn outline_colors(name: &str) -> Vec<(f32, f32, f32)> {
        read(&format!("assets/sprites/{name}.svg"))
            .split("<path")
            .skip(1)
            .filter_map(|element| element.split("stroke=\"#").nth(1))
            .map(|color| {
                let channel = |index: usize| {
                    f32::from(u8::from_str_radix(&color[index..index + 2], 16).unwrap()) / 255.0
                };
                let (red, green, blue) = (channel(0), channel(2), channel(4));
                let most = red.max(green).max(blue);
                let least = red.min(green).min(blue);
                let range = most - least;
                let hue = if range == 0.0 {
                    0.0
                } else if most == red {
                    60.0 * ((green - blue) / range).rem_euclid(6.0)
                } else if most == green {
                    60.0 * ((blue - red) / range + 2.0)
                } else {
                    60.0 * ((red - green) / range + 4.0)
                };
                let saturation = if most == 0.0 { 0.0 } else { range / most };
                (hue, saturation, most)
            })
            .collect()
    }

    /// Is a color bright?
    fn is_bright(&(_, saturation, value): &(f32, f32, f32)) -> bool {
        value >= 0.75 && saturation >= 0.4
    }

    /// Is a hue magenta, red or orange, the colors of danger?
    fn is_dangerous(&(hue, _, _): &(f32, f32, f32)) -> bool {
        hue >= 280.0 || hue <= 45.0
    }

    /// Is a hue green or cyan, the colors of harmless?
    fn is_harmless(&(hue, _, _): &(f32, f32, f32)) -> bool {
        (90.0..=200.0).contains(&hue)
    }

    /// The enemies, of which the outlines have pieces that are dangerous
    const DANGEROUS_ENEMIES: [&str; 17] = [
        "forward_walker",
        "horizontal_walker",
        "upwards_walker",
        "aggressive_walker",
        "forward_floater",
        "downward_floater",
        "upwards_floater",
        "aggressive_floater",
        "forward_bouncer",
        "downward_bouncer",
        "upwards_bouncer",
        "aggressive_bouncer",
        "plant_enemy",
        "bes_sallur",
        "mil_dwili",
        "tahti_neml",
        "spike_up",
    ];

    /// The enemies without spikes, that are harmless
    const HARMLESS_ENEMIES: [&str; 3] = ["harmless_walker", "harmless_floater", "harmless_bouncer"];

    /// The neutral mobs, apart from the nsana
    const NEUTRAL_MOBS: [&str; 9] = [
        "balat_srar",
        "bar_prala",
        "jirri_basla",
        "ilma_kabosh",
        "kobor_hoot",
        "ara_hoot",
        "ra_nifid",
        "zar_hyet",
        "hadmsh_hab",
    ];

    /// Tests R8.7: All sprite outlines are drawn such that they are maximally distinguishable in
    /// the Ardean View, using the full color of the rainbow
    #[test]
    fn sprite_outlines_are_distinguishable() {
        // The hue of the brightest line of each neutral mob is far from that of the others
        let hues: Vec<f32> = NEUTRAL_MOBS
            .iter()
            .map(|name| {
                outline_colors(name)
                    .into_iter()
                    .max_by(|a, b| a.2.total_cmp(&b.2))
                    .unwrap()
                    .0
            })
            .collect();
        for (index, a) in hues.iter().enumerate() {
            for b in &hues[index + 1..] {
                let difference = (a - b).abs().min(360.0 - (a - b).abs());
                assert!(difference >= 30.0, "{hues:?}");
            }
        }
        // The kinds of enemies have different colors of danger
        let danger_hue = |name: &str| {
            let colors: Vec<_> = outline_colors(name)
                .into_iter()
                .filter(is_dangerous)
                .collect();
            colors.iter().map(|color| color.0).sum::<f32>() / colors.len() as f32
        };
        let kinds = [
            "aggressive_walker",
            "aggressive_floater",
            "aggressive_bouncer",
        ];
        for (index, a) in kinds.iter().enumerate() {
            for b in &kinds[index + 1..] {
                let (a, b) = (danger_hue(a), danger_hue(b));
                let difference = (a - b).abs().min(360.0 - (a - b).abs());
                assert!(difference >= 30.0, "{a} {b}");
            }
        }
    }

    /// Tests R8.8: Pieces of enemy sprite outlines that are dangerous to the player are brightly
    /// colored, in magenta, red or orange
    #[test]
    fn dangerous_pieces_are_bright_magenta_red_or_orange() {
        for name in DANGEROUS_ENEMIES {
            let colors = outline_colors(name);
            assert!(colors.iter().any(is_dangerous), "{name}");
            for color in colors.iter().filter(|color| !is_harmless(color)) {
                assert!(is_dangerous(color), "{name}: {color:?}");
                assert!(is_bright(color), "{name}: {color:?}");
            }
        }
    }

    /// Tests R8.9: Pieces of enemy sprite outlines that are harmless to the player are brightly
    /// colored, in green or cyan
    #[test]
    fn harmless_pieces_are_bright_green_or_cyan() {
        for name in HARMLESS_ENEMIES {
            for color in outline_colors(name) {
                assert!(is_harmless(&color), "{name}: {color:?}");
                assert!(is_bright(&color), "{name}: {color:?}");
            }
        }
        for name in DANGEROUS_ENEMIES {
            for color in outline_colors(name)
                .iter()
                .filter(|color| is_harmless(color))
            {
                assert!(is_bright(color), "{name}: {color:?}");
            }
        }
    }

    /// Tests R8.10: Neutral mobs have sprite outlines that are less bright, with the exception of
    /// the nsana
    #[test]
    fn neutral_mobs_are_less_bright() {
        for name in NEUTRAL_MOBS {
            for color in outline_colors(name) {
                assert!(color.2 <= 0.7, "{name}: {color:?}");
            }
        }
    }

    /// Tests R8.11: The sprite outlines of nsana are brightly colored blue
    #[test]
    fn nsana_are_bright_blue() {
        for color in outline_colors("nsana") {
            assert!((200.0..=250.0).contains(&color.0), "{color:?}");
            assert!(color.2 >= 0.75, "{color:?}");
        }
    }

    /// Tests R22.28.5: The 'Animations' section of the 'Graphics' page shows the stabbing of a
    /// walker enemy, in the outline of how its physiology unfolds: muscles pull the red outside of
    /// the shell away, then other muscles extend the red spike. Its 2D View version shows the bone
    /// between the compartments in grey, the muscles that pull the shell in blue and the muscles
    /// that extend the spike in purple
    #[test]
    fn the_stabbing_of_a_walker_enemy_is_an_animation() {
        let rows = animation_rows();
        for name in ["forward_walker_stabbing", "forward_walker_stabbing_2d"] {
            assert!(
                rows.iter()
                    .any(|row| row.contains(&format!("](animations/{name}.svg)"))),
                "{name}"
            );
            let svg = read(&format!("assets/animations/{name}.svg"));
            // The red outside of the shell moves away, and the red spike grows
            assert!(svg.contains(r#"<g class="shell""#), "{name}");
            assert!(svg.contains(r#"<g class="spike""#), "{name}");
            assert!(svg.contains(r#"type="translate""#), "{name}");
            assert!(svg.contains(r#"type="scale""#), "{name}");
        }
        let insides = read("assets/animations/forward_walker_stabbing_2d.svg");
        assert!(insides.contains(r#"class="bone""#));
        assert!(insides.contains(r#"class="shell-muscle""#));
        assert!(insides.contains(r#"class="spike-muscle""#));
        // The stabbing takes 0.2 seconds, as in the game: the animation is only
        // slowed down by resting between stabbings, for visual reasons
        for name in ["forward_walker_stabbing", "forward_walker_stabbing_2d"] {
            let svg = read(&format!("assets/animations/{name}.svg"));
            assert!(
                svg.contains(r#"keyTimes="0;0.04;0.08;0.12;0.16;0.2;1""#),
                "{name}"
            );
            assert!(svg.contains(r#"dur="1s""#), "{name}");
        }
    }

    /// Tests R22.28.6: The 'Animations' section of the 'Graphics' page shows the stabbing of every
    /// kind of walker enemy with a spike, in every direction it stabs in: forwards, backwards and
    /// upwards
    #[test]
    fn every_walker_stabs_in_every_direction_on_the_graphics_page() {
        let rows = animation_rows();
        let stabbings = [
            "forward_walker_stabbing",
            "horizontal_walker_stabbing_forwards",
            "horizontal_walker_stabbing_backwards",
            "upwards_walker_stabbing_upwards",
            "aggressive_walker_stabbing_forwards",
            "aggressive_walker_stabbing_backwards",
            "aggressive_walker_stabbing_upwards",
        ];
        for stabbing in stabbings {
            for suffix in ["", "_2d"] {
                let name = format!("{stabbing}{suffix}");
                assert!(
                    rows.iter()
                        .any(|row| row.contains(&format!("](animations/{name}.svg)"))),
                    "{name}"
                );
                let svg = read(&format!("assets/animations/{name}.svg"));
                assert!(svg.contains(r#"<g class="spike""#), "{name}");
            }
        }
    }

    /// Tests R22.29: The 'Contributing' page asks for playtesters: new players, of whom we watch
    /// where they get stuck or die, to tune the difficulty
    #[test]
    fn the_contributing_page_asks_for_playtesters() {
        let page = read("docs/contributing.md");
        assert!(page.contains("## Playtesting"));
        assert!(page.contains("where they get stuck or die"));
        assert!(page.contains("(help_as_beta_tester.md)"));
    }

    /// Tests R3.10: All graphics are placeholders, that will be replaced by human-created graphics
    /// in the future
    #[test]
    fn all_graphics_are_placeholders() {
        assert!(read("docs/graphics.md").contains(
            "All graphics are placeholders, that will be replaced by human-created graphics in the future"
        ));
        assert!(read("docs/help_as_graphical_artist.md").contains('#'));
    }

    /// Tests R3.11: All sound effects and music are placeholders, that will be replaced by
    /// human-created sound effects and music in the future
    #[test]
    fn all_sound_effects_and_music_are_placeholders() {
        let page = read("docs/sound.md").replace('\n', " ");
        assert!(page.contains(
            "All sound effects and music are placeholders, that will be replaced by human-created sound effects and music in the future"
        ));
        assert!(read("docs/help_as_audio_artist.md").contains('#'));
    }

    /// Tests R3.1: The code is at <https://github.com/richelbilderbeek/punl>
    #[test]
    fn the_code_is_on_github() {
        assert!(
            read("Cargo.toml")
                .contains("repository = \"https://github.com/richelbilderbeek/punl\"")
        );
    }

    /// Tests R3.2: Written in Rust, using the Bevy game engine
    #[test]
    fn the_game_uses_bevy() {
        assert!(read("Cargo.toml").contains("\nbevy = "));
    }

    /// Tests R3.3: Developed using test-driven development
    #[test]
    fn the_game_is_developed_with_test_driven_development() {
        assert!(read("docs/development.md").contains("test-driven development"));
    }

    /// Tests R1.1: All requirements are kept in
    /// [`docs/requirements.md`](https://github.com/richelbilderbeek/punl/blob/main/docs/requirements.md),
    /// in a table for each section
    /// Tests R1.1.1: A table of requirements has the columns 'ID' (such as `R1.1`), 'Requirement'
    /// (its text), 'Status' and 'Proof'
    /// Tests R1.1.2: The status of a requirement is 'Done' or 'To do'
    /// Tests R1.1.3: The 'Proof' column links to one or more pieces of proof that the requirement
    /// is done: a test in the code, a screenshot or a GitHub issue that has been closed with
    /// success
    /// Tests R1.1.4: The pieces of proof are numbered, e.g. '1, 2, 3'
    /// Tests R1.1.5: The proof for a requirement with the 'To do' status always links to a GitHub
    /// issue
    #[test]
    fn every_requirement_is_a_row_with_its_status() {
        let text = read("docs/requirements.md");
        assert!(text.contains("| ID | Requirement | Status | Proof |"));
        let code = "https://github.com/richelbilderbeek/punl/blob/main/";
        let issues = "https://github.com/richelbilderbeek/punl/issues/";
        let mut rows = 0;
        for line in text.lines() {
            assert!(!line.trim_start().starts_with("- ["), "{line}");
            let Some((number, _, status, proof)) = requirement_row(line) else {
                continue;
            };
            rows += 1;
            assert!(status == "Done" || status == "To do", "{number}: {status}");
            // The pieces of proof are numbered: [1](...), [2](...)
            for (index, piece) in proof.split(", ").enumerate() {
                let link = piece
                    .strip_prefix(&format!("[{}](", index + 1))
                    .and_then(|rest| rest.strip_suffix(')'))
                    .unwrap_or_else(|| panic!("{number}: {piece}"));
                if status == "To do" {
                    assert!(link.starts_with(issues), "{number}: {link}");
                } else if let Some(place) = link.strip_prefix(code) {
                    // The exact line of a test in the code, or the exact lines in a script
                    let (file, lines) = place
                        .split_once("#L")
                        .unwrap_or_else(|| panic!("{number}: {link} has no line"));
                    let (first, last) = lines.split_once("-L").unwrap_or((lines, lines));
                    let first: usize = first.parse().unwrap();
                    let last: usize = last.parse().unwrap();
                    let text = read(file);
                    let shown: Vec<&str> = text
                        .lines()
                        .skip(first - 1)
                        .take(last + 1 - first)
                        .collect();
                    assert!(
                        index > 0
                            || shown
                                .iter()
                                .any(|line| line.contains(&format!("Tests {number}:"))),
                        "{number}: {link} is not its test: run scripts/update_requirement_status_links.py"
                    );
                } else {
                    assert!(
                        link.starts_with(issues)
                            || std::path::Path::new(link)
                                .extension()
                                .is_some_and(|extension| {
                                    extension.eq_ignore_ascii_case("png")
                                        || extension.eq_ignore_ascii_case("svg")
                                }),
                        "{number}: {link}"
                    );
                }
            }
        }
        assert!(rows > 300);
    }

    /// Tests R2.3: The website properly attributes the book as its source of inspiration
    #[test]
    fn the_book_is_attributed_as_inspiration() {
        for attribution in ["The Planiverse", "Dewdney"] {
            assert!(read("docs/index.md").contains(attribution), "{attribution}");
            assert!(read("README.md").contains(attribution), "{attribution}");
        }
    }

    /// Tests R2.7: The game can be played online, on the website
    /// Tests R2.7.3: A script converts the game to WebAssembly, which Bevy supports
    /// Tests R2.7.4: The home page of the website has the link 'Play online', right after the
    /// description of the game, that opens the game on a page of its own, in a new tab. There is no
    /// 'Play online' page
    #[test]
    fn the_game_is_built_for_the_website() {
        assert!(read("scripts/build_web.sh").contains("wasm32"));
        assert!(read(".github/workflows/deploy_website.yml").contains("./scripts/build_web.sh"));
        let config = read("zensical.toml");
        assert!(!config.contains("\"Play online\""));
        assert!(config.contains("javascripts/play_online.js"));
        let home = read("docs/index.md");
        assert!(home.contains(
            "Punl: a 2D Journey is a true 2D platformer,\nthat shows the 1D world view of a 2D character.\n\n[Play online](web/index.html)"
        ));
        assert!(
            read("docs/javascripts/play_online.js").contains("window.open(link.href, \"_blank\")")
        );
    }

    /// Tests R21.1: A CI script that checks if the build works
    #[test]
    fn ci_checks_the_build() {
        assert!(read(".github/workflows/build.yml").contains("cargo test"));
    }

    /// Tests R21.2: A CI script that checks for 100% code coverage
    #[test]
    fn ci_checks_the_code_coverage() {
        assert!(read(".github/workflows/check_code_coverage.yml").contains("--fail-under 100"));
    }

    /// Tests R21.3: A CI script that spellchecks all Markdown files
    #[test]
    fn ci_checks_the_spelling() {
        assert!(read(".github/workflows/check_spelling.yml").contains("spellcheck"));
        assert!(read(".spellcheck.yml").contains("**/*.md"));
    }

    /// Tests R21.4: A CI script that checks for broken links
    #[test]
    fn ci_checks_the_links() {
        assert!(read(".github/workflows/check_links.yml").contains("lychee"));
    }

    /// Tests R21.5: The README on GitHub shows the code coverage with a badge
    #[test]
    fn the_readme_has_a_code_coverage_badge() {
        assert!(read("README.md").contains("codecov.io/gh/richelbilderbeek/punl"));
    }

    /// Tests R22.1: A Zensical website that tells about the game, and shows these requirements
    #[test]
    fn the_website_shows_the_requirements() {
        assert!(read("zensical.toml").contains("\"Requirements\" = \"requirements.md\""));
    }

    /// Tests R22.7: The website tells the story, and that the game is inspired by the book
    /// 'The Planiverse' by A. K. Dewdney
    #[test]
    fn the_website_tells_the_story_and_the_inspiration() {
        let faq = read("docs/faq.md");
        assert!(faq.contains("Yendred and Drabk"));
        assert!(faq.contains("The Planiverse") && faq.contains("Dewdney"));
    }

    /// The questions of the FAQ
    fn questions() -> Vec<String> {
        read("docs/faq.md")
            .lines()
            .filter_map(|line| line.strip_prefix("## "))
            .map(std::string::ToString::to_string)
            .collect()
    }

    /// Tests R22.9: The website has an FAQ page, with the questions:
    #[test]
    fn the_website_has_an_faq() {
        assert!(read("zensical.toml").contains("\"FAQ\" = \"faq.md\""));
        assert_eq!(questions().len(), 6);
    }

    /// Tests R22.9.1: 'Why is the game 'a true 2D platformer'?'
    #[test]
    fn the_faq_tells_why_the_game_is_a_true_2d_platformer() {
        assert!(questions().contains(&"Why is the game 'a true 2D platformer'?".to_string()));
    }

    /// Tests R22.9.2: 'What is the story?'
    #[test]
    fn the_faq_tells_the_story() {
        assert!(questions().contains(&"What is the story?".to_string()));
    }

    /// Tests R22.9.3: 'What is the game inspired on?', answered with the book
    #[test]
    fn the_faq_tells_the_inspiration() {
        assert!(questions().contains(&"What is the game inspired on?".to_string()));
        assert!(read("docs/faq.md").contains("The Planiverse"));
    }

    /// Tests R22.9.4: 'How do I change the font of this website?'
    #[test]
    fn the_faq_tells_how_to_change_the_font() {
        assert!(questions().contains(&"How do I change the font of this website?".to_string()));
    }

    /// Tests R22.9.5: 'What is that weird second font?', answered with the name of the font
    #[test]
    fn the_faq_tells_about_the_ardean_font() {
        assert!(questions().contains(&"What is that weird second font?".to_string()));
        let faq = read("docs/faq.md");
        assert!(faq.contains("Ardean font") && faq.contains("font-table"));
    }

    /// Tests R22.9.6: 'How is the game developed?', answered with that the game has been developed
    /// using AI-driven software development, as an experiment
    #[test]
    fn the_faq_tells_how_the_game_is_developed() {
        assert!(questions().contains(&"How is the game developed?".to_string()));
        let faq = read("docs/faq.md");
        assert!(faq.contains("AI-driven software development") && faq.contains("experiment"));
    }

    /// Tests R22.18: The website documents that levels are edited with Tiled
    #[test]
    fn the_website_tells_how_to_edit_levels_with_tiled() {
        assert!(read("docs/levels.md").contains("[Tiled map editor](https://www.mapeditor.org/)"));
    }

    /// Tests R22.19: A 'Documentation' page shows the documentation generated from the code, with
    /// rustdoc: all types, free functions and member functions, also the private ones
    /// Tests R22.19.1: The documentation on the 'Documentation' page is updated by the CI script
    /// that builds the website, which runs at every change, so also when the code (the `.rs` files)
    /// changes
    #[test]
    fn the_website_shows_the_documentation_of_the_code() {
        assert!(read("docs/documentation.md").contains("code/punl/index.html"));
        assert!(
            read(".github/workflows/deploy_website.yml").contains("build_code_documentation.sh")
        );
        assert!(read("scripts/build_code_documentation.sh").contains("--document-private-items"));
    }

    /// Tests R22.11: Screenshots of the game in development, with the most recent at the top
    #[test]
    fn the_screenshots_exist_with_the_most_recent_at_the_top() {
        let text = read("docs/screenshots.md");
        let dates: Vec<&str> = text
            .lines()
            .filter_map(|line| line.strip_prefix("## "))
            .map(|title| title.split(':').next().unwrap())
            .collect();
        assert!(dates.windows(2).all(|pair| pair[0] >= pair[1]), "{dates:?}");
        for image in text.split("](screenshots/").skip(1) {
            let path = format!("docs/screenshots/{}", image.split(')').next().unwrap());
            assert!(std::path::Path::new(&path).exists(), "{path}");
        }
    }

    /// Tests R22.12: A 'Sprites' section on the 'Graphics' page with a table with the columns 'In-game sprite', 'Filename',
    /// '2D View sprite', '2D View filename', 'Level design sprite' and 'Description'
    /// Tests R22.12.3: In the 'Sprites' section of the 'Graphics' page, the 'Filename' column has the name of the in-game
    /// sprite, in code markup, linking to the sprite on the website
    /// Tests R22.12.4: In the 'Sprites' section of the 'Graphics' page, the '2D View sprite' and '2D View filename' columns
    /// have the version of the sprite for [the 2D View](#7-the-2d-view) and its name, if any
    /// Tests R22.12.5: In the 'Sprites' section of the 'Graphics' page, the 'Level design sprite' column has the tile in
    /// Tiled, if any. A sprite and its level design sprite are in the same row
    /// Tests R22.12.6: In the 'Sprites' section of the 'Graphics' page, clicking a sprite goes to its file in the GitHub
    /// repository
    #[test]
    fn the_sprites_page_shows_both_kinds_of_sprites_linking_to_github() {
        let text = read("docs/graphics.md");
        assert!(text.contains(
            "| In-game sprite | Filename | 2D View sprite | 2D View filename | Level design sprite | Description |"
        ));
        assert!(text.contains("| [`player_1.svg`](sprites/player_1.svg) |"));
        assert!(
            text.contains("](https://github.com/richelbilderbeek/punl/blob/main/assets/sprites/")
        );
    }

    /// Tests R22.24: No image is stored in two places: the CI scripts copy files to the website
    #[test]
    fn the_sprites_of_the_website_are_copied_by_ci() {
        assert!(read(".gitignore").contains("/docs/sprites/"));
        assert!(read(".github/workflows/deploy_website.yml").contains("copy_assets_to_website.py"));
    }

    /// Tests R22.2: The website has a logo, which is the player 1 sprite
    #[test]
    fn the_website_has_a_logo() {
        assert!(read("zensical.toml").contains("logo = \"sprites/player_1.svg\""));
        assert!(read("scripts/copy_assets_to_website.py").contains("assets/sprites"));
    }

    /// Tests R22.5: The sprites of level design are part of the website's theme
    #[test]
    fn the_theme_uses_the_sprites_of_level_design() {
        let theme = read("docs/stylesheets/theme.css");
        assert!(theme.contains("../sprites/design_tiles/"));
        assert!(!theme.contains("../sprites/tiles/"));
    }

    /// Tests R22.4: The website can choose between a readable font (the default), the open Ardean font
    /// and the solid Ardean font
    #[test]
    fn a_button_switches_the_font() {
        let config = read("zensical.toml");
        // The first palette is the default: the readable font, which switches to the open Ardean font
        let names: Vec<&str> = config
            .split("toggle.name = \"")
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap())
            .collect();
        assert_eq!(
            names,
            vec![
                "Use the open Ardean font",
                "Use the solid Ardean font",
                "Use a readable font"
            ]
        );
        let theme = read("docs/stylesheets/theme.css");
        assert!(theme.contains("fonts/ArdeanFont.ttf"));
        assert!(theme.contains("fonts/ArdeanFontSolid.ttf"));
        assert!(read("scripts/copy_assets_to_website.py").contains("ArdeanFontSolid.ttf"));
    }

    /// Tests R19.3: There is the solid Ardean font: a filled-in version of the open Ardean font
    #[test]
    fn there_is_a_solid_ardean_font() {
        let open = std::fs::read("assets/fonts/ArdeanFont.ttf").unwrap();
        let solid = std::fs::read("assets/fonts/ArdeanFontSolid.ttf").unwrap();
        assert_ne!(open, solid);
        assert!(read("scripts/create_ardean_font.py").contains("ArdeanFontSolid.ttf"));
    }

    /// Tests R22.6: Visitors are counted in a non-intrusive way, using a so-called `GoatCounter`, at
    /// <https://richelbilderbeek.goatcounter.com>, on every page of the website
    /// Tests R22.6.1: Visitors of the page of the online game are counted too, so that the number
    /// of times the game is played online is counted
    #[test]
    fn the_website_counts_its_visitors() {
        assert!(
            read("docs/javascripts/goatcounter.js").contains("richelbilderbeek.goatcounter.com")
        );
        assert!(read("zensical.toml").contains("javascripts/goatcounter.js"));
        // The page of the online game is not part of the website's pages: it counts its visitors too
        let game = read("docs/web/index.html");
        assert!(
            game.contains(r#"data-goatcounter="https://richelbilderbeek.goatcounter.com/count""#)
        );
        assert!(game.contains(r#"src="//gc.zgo.at/count.js""#));
    }

    /// Tests R22.20: The 'Documentation' page shows class diagrams of the structs and enums, per
    /// module, with how these relate: a type that has another type in it, and a type that
    /// implements a trait
    /// Tests R22.20.1: There is one class diagram for every group of types that are related
    /// Tests R22.20.2: The class diagrams are updated by the CI script that builds the website
    #[test]
    fn the_documentation_page_shows_a_class_diagram_per_group_of_related_types() {
        let page = read("docs/documentation.md");
        assert!(page.matches("```mermaid\nclassDiagram").count() >= 2);
        assert!(read(".github/workflows/deploy_website.yml").contains("create_class_diagram.py"));
    }

    /// Tests R24.1: A new release is created when a version tag is pushed. This version tag triggers a CI script
    /// that builds the game for Linux, Windows and macOS, and attaches these files to a GitHub release
    #[test]
    fn a_release_is_built_for_three_platforms() {
        let release = read(".github/workflows/release.yml");
        assert!(release.contains("tags:\n      - \"v*\""));
        assert!(release.contains("release"));
        for os in ["ubuntu-latest", "windows-latest", "macos-latest"] {
            assert!(release.contains(os), "{os}");
        }
    }

    /// Tests R24.2: Releases `v0.1` to `v0.22`
    #[test]
    fn the_version_is_at_least_that_of_the_latest_release() {
        let version = env!("CARGO_PKG_VERSION");
        let minor: u32 = version.split('.').nth(1).unwrap().parse().unwrap();
        assert!(version.starts_with("0.") && minor >= 24, "{version}");
    }

    /// Tests R24.3: The version of the game in `Cargo.toml` matches the latest release,
    /// which the release workflow checks
    #[test]
    fn the_release_workflow_checks_the_version() {
        assert!(
            read(".github/workflows/release.yml")
                .contains("Check that the version of the game matches the tag")
        );
    }

    /// Tests R3.5: The game builds cleanly: building the game and its tests gives no warnings
    #[test]
    fn the_build_fails_on_a_warning() {
        assert!(read(".github/workflows/build.yml").contains("RUSTFLAGS: -D warnings"));
    }

    /// Tests R3.7: The code follows the style of the Clippy linter, in the pedantic setting
    #[test]
    fn ci_checks_the_style_with_clippy_in_the_pedantic_setting() {
        assert!(read(".github/workflows/check_style.yml").contains("cargo clippy"));
        assert!(read("Cargo.toml").contains("pedantic = { level = \"warn\""));
    }

    /// Tests R22.15: The requirements show the maps of all levels, drawn by a CI script
    #[test]
    fn the_requirements_show_the_maps_of_all_levels() {
        assert!(read("docs/requirements.md").contains("](sprites/level_maps.svg)"));
        assert!(read("scripts/copy_assets_to_website.py").contains("def level_maps"));
    }

    /// Tests R22.15.1: The requirements also show the maps of the special levels:
    /// the tutorial level and the levels of the main menu, the 'About' screen and the 'Options' screen
    #[test]
    fn the_requirements_show_the_maps_of_the_special_levels() {
        assert!(read("docs/requirements.md").contains("](sprites/special_level_maps.svg)"));
        assert!(
            read("scripts/copy_assets_to_website.py")
                .contains(r#"level_maps(["tutorial", "menu", "about", "controls"], labels=True)"#)
        );
    }

    /// Tests R22.14: The 'Levels' page has a table of the levels, with the columns 'Filename' (the
    /// name of the Tiled map, in code markup, linking to it) and 'Level' (an image of the level)
    /// Tests R22.14.2: The 'Levels' page has a table like it of [the tutorial
    /// level](#16-tutorial-level) and the levels of the menu screens
    #[test]
    fn the_levels_page_shows_every_level() {
        let text = read("docs/levels.md");
        assert!(text.starts_with("# Levels\n"));
        assert!(read("zensical.toml").contains(r#"{ "Levels" = "levels.md" }"#));
        assert!(text.contains("| Filename | Level |"));
        let names = (1..=crate::level::LEVEL_COUNT)
            .map(|number| format!("level_{number}"))
            .chain(
                std::iter::once("tutorial")
                    .chain(crate::level::MENU_LEVELS)
                    .map(ToString::to_string),
            );
        for name in names {
            let row = format!(
                "| [`{name}.tmx`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/{name}.tmx) | [![{name}](sprites/levels/{name}.svg)](sprites/levels/{name}.svg) |"
            );
            assert!(text.contains(&row), "{row}");
        }
        assert!(read("scripts/copy_assets_to_website.py").contains("docs/sprites/levels"));
    }

    /// Tests R22.3: The order of the pages of the website is: 'Home', 'How to play',
    /// 'Screenshots', 'FAQ', then the other pages
    #[test]
    fn the_pages_of_the_website_are_in_order() {
        let config = read("zensical.toml");
        let position = |page: &str| config.find(&format!("{{ \"{page}\" = ")).unwrap();
        let pages = ["Home", "How to play", "Screenshots", "FAQ", "Levels"];
        for pair in pages.windows(2) {
            assert!(position(pair[0]) < position(pair[1]), "{pair:?}");
        }
    }

    /// Helps to test R15.10: All levels are made by the script [`scripts/`create_levels`.py`](https://github.com/richelbilderbeek/`punl`/blob/main/scripts/`create_levels`.py)
    #[test]
    fn all_levels_are_made_by_a_script() {
        let script = read("scripts/create_levels.py");
        assert!(script.contains("WIDTH = 200"));
        // Level 1 is original
        assert!(!script.contains("1-1"));
        assert!(!read("docs/requirements.md").contains("Level 1 is similar to level 1-1"));
        assert!(script.contains("for number in range(1, len(LEVELS) + 2)"));
        assert!(!read("docs/levels.md").contains("made by hand"));
    }

    /// Tests R6.2: The Ardean View is inspired by the book 'The Planiverse' by A.K. Dewdney
    #[test]
    fn the_ardean_view_is_inspired_by_the_planiverse() {
        assert!(read("src/ardean_view.rs").contains("inspired by the book 'The Planiverse'"));
    }

    /// Tests R22.21: Like the requirements, the documentation of the code shows the images
    /// of the screens, the sprites and the maps of the levels
    #[test]
    fn the_code_documentation_shows_the_images_of_the_requirements() {
        let code: String = std::fs::read_dir("src")
            .unwrap()
            .map(|entry| read(entry.unwrap().path().to_str().unwrap()))
            .collect();
        // The proofs of the requirements are links to images, which are not shown
        let requirements: String = read("docs/requirements.md")
            .lines()
            .map(|line| match requirement_row(line) {
                Some((number, text, _, _)) => format!("| {number} | {text} |\n"),
                None => format!("{line}\n"),
            })
            .collect();
        let images: Vec<&str> = requirements
            .split("](")
            .skip(1)
            .map(|rest| rest.split(')').next().unwrap())
            .filter(|path| {
                !path.starts_with("https://")
                    && std::path::Path::new(path)
                        .extension()
                        .is_some_and(|extension| extension == "png" || extension == "svg")
            })
            .collect();
        assert!(images.len() > 30);
        for image in images {
            let url = format!("https://richelbilderbeek.github.io/punl/{image}");
            assert!(
                code.contains(&url),
                "{image} is not in the code documentation"
            );
        }
    }

    /// Tests R22.22: The documentation of the code has the same theme as the website,
    /// with the readable font
    #[test]
    fn the_code_documentation_has_the_theme_of_the_website() {
        assert!(read("scripts/build_code_documentation.sh").contains("--extend-css"));
        let css = read("docs/stylesheets/rustdoc.css");
        assert!(css.contains("#000000"));
        assert!(css.contains("Helvetica Neue"));
        assert!(css.contains("design_tiles/ground.svg"));
    }

    /// Tests R12.9: The requirements and the documentation of the code show which enemies are
    /// introduced at which level, in 'Table 1: which enemies are introduced at which level'
    /// Tests R12.9.1: Table 1 has the columns 'Level', 'Enemy name' (linking to the sprite) and
    /// 'Enemy sprite' (linking to the sprite)
    /// Tests R12.9.2: For levels that introduce more new enemies, Table 1 shows all of these
    #[test]
    fn a_table_shows_which_enemies_are_introduced_at_which_level() {
        let enemies = crate::enemies::INTRODUCED_ENEMIES;
        let caption = "Table 1: which enemies are introduced at which level";
        let header = "| Level | Enemy name | Enemy sprite |";
        let url = "https://richelbilderbeek.github.io/punl/";
        for (text, prefix, site) in [
            (read("docs/requirements.md"), "", ""),
            (read("src/enemies.rs"), "//! ", url),
        ] {
            assert!(text.contains(caption));
            assert!(text.contains(&format!("{prefix}{header}")));
            for level in 1..=crate::level::LEVEL_COUNT {
                let names: Vec<String> = enemies[level - 1]
                    .iter()
                    .map(|enemy| {
                        // The name of a species has a capital at each word
                        let species = matches!(
                            *enemy,
                            "balat_srar" | "bes_sallur" | "mil_dwili" | "tahti_neml"
                        );
                        let name: Vec<String> = enemy
                            .split('_')
                            .enumerate()
                            .map(|(index, word)| {
                                if index == 0 || species {
                                    word[..1].to_uppercase() + &word[1..]
                                } else {
                                    word.to_string()
                                }
                            })
                            .collect();
                        let name = name.join(" ");
                        format!("[{name}]({site}sprites/{enemy}.svg)")
                    })
                    .collect();
                let images: Vec<String> = enemies[level - 1]
                    .iter()
                    .map(|enemy| {
                        let sprite = format!("{site}sprites/{enemy}.svg");
                        format!("[<img src=\"{sprite}\" alt=\"{enemy}\" width=\"48\">]({sprite})")
                    })
                    .collect();
                let row = format!(
                    "{prefix}| {level} | {} | {} |",
                    names.join(", "),
                    images.join(" ")
                );
                assert!(text.contains(&row), "{row}");
            }
        }
    }

    /// Tests R22.23: On the 'Documentation' page, every class, in the class diagrams and in the list
    /// below these, and every module, links to its documentation in the documentation of the code
    #[test]
    fn classes_and_modules_on_the_documentation_page_link_to_their_documentation() {
        let page = read("docs/documentation.md");
        let code = "https://richelbilderbeek.github.io/punl/code/punl/";
        // A class in a diagram
        assert!(page.contains(&format!(
            "click BouncePlugin href \"{code}bounce/struct.BouncePlugin.html\""
        )));
        // A class in the list below the diagrams
        assert!(page.contains(&format!("[`AboutText`]({code}about/struct.AboutText.html)")));
        // A module
        assert!(page.contains(&format!("[`about`]({code}about/index.html)")));
    }

    /// Tests R22.17: A page called 'Run-time speed profile', with the requirements specified at that section
    #[test]
    fn the_website_shows_a_run_time_speed_profile() {
        assert!(
            read("zensical.toml")
                .contains("\"Run-time speed profile\" = \"run_time_speed_profile.md\"")
        );
        let page = read("docs/run_time_speed_profile.md");
        assert!(page.contains("(profile/flame_graph.svg)"));
        assert!(page.contains("milliseconds"));
        assert!(read(".github/workflows/deploy_website.yml").contains("--example profile"));
        assert!(read("examples/profile.rs").contains("pprof"));
    }

    /// The plants and animals of Arde, as described on the page about Arde
    const LIFE_ON_ARDE: [&str; 12] = [
        "jirri_basla",
        "ilma_kabosh",
        "balat_srar",
        "mil_dwili",
        "kobor_hoot",
        "ara_hoot",
        "tahti_neml",
        "ra_nifid",
        "bes_sallur",
        "zar_hyet",
        "hadmsh_hab",
        "bar_prala",
    ];

    /// Tests R22.8: The website has a page about Arde, the world of the game, that uses the images
    /// of the game
    /// Tests R22.8.3: The 'Arde' page shows the map of Arde of [the 'Start level'
    /// screen](#start-level-screen) and an image of the planet Arde
    /// Tests R22.8.4: The 'Arde' page shows the sprites of the players (who are nsana) and the
    /// sprite of a closed door (the swing stairs and the door together)
    /// Tests R22.8.5: The 'Arde' page shows the sprite of every plant and animal that it describes.
    /// Plants and animals that are not in the game yet have a sprite too
    #[test]
    fn the_page_about_arde_shows_the_images_of_the_game() {
        assert!(read("zensical.toml").contains("{ \"Arde\" = \"arde.md\" }"));
        let page = read("docs/arde.md");
        for image in [
            "sprites/arde.svg",
            "images/planet_arde.svg",
            "sprites/player_1.svg",
            "sprites/player_2.svg",
            "sprites/tiles/closed_door_house.svg",
        ] {
            assert!(page.contains(&format!("({image})")), "{image}");
        }
        for name in LIFE_ON_ARDE {
            assert!(page.contains(&format!("(sprites/{name}.svg)")), "{name}");
            assert!(
                std::path::Path::new(&format!("assets/sprites/{name}.svg")).exists(),
                "{name}"
            );
        }
        let copy = read("scripts/copy_assets_to_website.py");
        assert!(copy.contains("closed_door_house"));
    }

    /// Tests R22.8.1: Every section of the 'Arde' page has an image. Images that are not from the game
    /// are made by the script `scripts/create_arde_images.py`. The images from the game are screenshots, in PNG
    #[test]
    fn every_section_of_the_page_about_arde_has_an_image() {
        let page = read("docs/arde.md");
        for section in page.split("\n#").skip(1) {
            let heading = section.lines().next().unwrap();
            assert!(section.contains("[!["), "{heading}");
        }
        let script = read("scripts/create_arde_images.py");
        for line in page.lines().filter(|line| line.contains("(images/")) {
            let name = line
                .split("(images/")
                .nth(1)
                .and_then(|rest| rest.split(')').next())
                .unwrap();
            let is_screenshot = std::path::Path::new(name)
                .extension()
                .is_some_and(|extension| extension == "png");
            assert!(
                name == "planet_arde.svg" || script.contains(name) || is_screenshot,
                "{name}"
            );
        }
    }

    /// Is a sprite used by the code of the game? The tests of the requirements do not count
    fn is_used_in_the_game(name: &str) -> bool {
        std::fs::read_dir("src").unwrap().any(|entry| {
            let path = entry.unwrap().path();
            path.file_name().unwrap() != "requirements.rs"
                && std::fs::read_to_string(&path).is_ok_and(|code| {
                    code.contains(&format!("\"{name}\""))
                        || code.contains(&format!("sprites/{name}.svg"))
                })
        })
    }

    /// Tests R8.2.1: For the 2D View, every sprite in the Ardean View has a version
    /// with its internals having features as well
    #[test]
    fn every_sprite_has_a_version_for_the_2d_view() {
        let page = read("docs/graphics.md");
        for entry in std::fs::read_dir("assets/sprites").unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap().to_string();
            // The map of the continent and the houses are not seen by the Ardean View
            if name == "arde" || name.starts_with("house_") {
                continue;
            }
            let svg = read(&format!("assets/sprites_2d/{name}.svg"));
            // Its insides: filled, and with an organ and a core inside
            assert!(svg.contains("fill-opacity"), "{name}");
            assert!(svg.contains("<circle"), "{name}");
            assert!(
                page.contains(&format!("[`sprites_2d/{name}.svg`](sprites_2d/{name}.svg)")),
                "{name}"
            );
        }
    }

    /// Tests R8.2.2: The insides of a 2D View sprite resemble the insides of what it shows.
    /// For example, all animals have muscles and organs, and a walker enemy has three
    /// compartments, separated by harder bone-like tissue
    #[test]
    fn the_insides_of_the_2d_view_sprites_resemble_what_is_inside() {
        let bone = r##"stroke="#efe6cc""##;
        let muscle = r##"stroke="#c04040""##;
        let heart = r##"fill="#e02040""##;
        let spike = r##"stroke="#ff4040""##;
        // A walker enemy has three compartments, separated by two bone-like walls,
        // with muscles, and a folded spike in a compartment with a spike
        let harmless = read("assets/sprites_2d/harmless_walker.svg");
        assert!(harmless.matches(bone).count() >= 2);
        assert!(harmless.contains(muscle));
        assert!(!harmless.contains(spike));
        assert_eq!(
            read("assets/sprites_2d/aggressive_walker.svg")
                .matches(spike)
                .count(),
            3
        );
        assert_eq!(
            read("assets/sprites_2d/forward_walker.svg")
                .matches(spike)
                .count(),
            1
        );
        // Animals have muscles and organs
        for name in ["player_1", "nsana", "ra_nifid", "tahti_neml", "mil_dwili"] {
            let svg = read(&format!("assets/sprites_2d/{name}.svg"));
            assert!(svg.contains(muscle) || svg.contains(bone), "{name}");
            assert!(svg.contains(heart), "{name}");
        }
        // The insides stay within the outline
        assert!(harmless.contains("clip-path"));
    }

    /// Tests R18.3.1: For more variety, every song that is composed has two parts, with different
    /// chords: the second part comes after the first part has been played twice, after which
    /// the first part returns
    #[test]
    fn every_composed_song_has_two_parts() {
        let output = std::process::Command::new("python3")
            .args(["scripts/compose.py", "--self-test"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    /// Tests R18.7: The sounds of the enemies and neutral mobs are musical notes of one scale,
    /// C major pentatonic, so that they sound well together
    #[test]
    fn the_creatures_sound_in_one_scale() {
        let output = std::process::Command::new("python3")
            .args(["scripts/creature_notes.py", "--self-test"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    /// Tests R18.9: No song has a diminished chord, which sounds tense
    #[test]
    fn no_song_has_a_diminished_chord() {
        let output = std::process::Command::new("python3")
            .args(["scripts/compose.py", "--self-test-chords"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    /// Tests R22.13: Every sprite is used in the game, and is in the table of the 'Sprites' section of the 'Graphics'
    /// page
    #[test]
    fn every_sprite_is_used_and_on_the_sprites_page() {
        let page = read("docs/graphics.md");
        assert!(!page.contains("Unused sprites"));
        for entry in std::fs::read_dir("assets/sprites").unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap().to_string();
            assert!(
                page.contains(&format!("[`{name}.svg`](sprites/{name}.svg)")),
                "{name}"
            );
            assert!(is_used_in_the_game(&name), "{name}");
        }
    }

    /// Tests R22.16: The website has a page 'Sound', on which a visitor can play all music and
    /// sound effects
    /// Tests R22.16.1: The 'Sound' page has the sections 'Music', 'Past music', 'Sound effects' and
    /// 'Past sound effects'
    /// Tests R22.16.2: The past music and sound effects on the 'Sound' page are their earlier
    /// versions, from the history of the repository
    #[test]
    fn the_sound_page_plays_all_music_and_sound_effects() {
        assert!(read("zensical.toml").contains("{ \"Sound\" = \"sound.md\" }"));
        let page = read("docs/sound.md");
        let section = |title: &str| {
            page.split(&format!("\n## {title}\n"))
                .nth(1)
                .unwrap()
                .split("\n## ")
                .next()
                .unwrap()
                .to_string()
        };
        for (folder, now, past) in [
            ("music", "Music", "Past music"),
            ("sounds", "Sound effects", "Past sound effects"),
        ] {
            let now = section(now);
            for entry in std::fs::read_dir(format!("assets/{folder}")).unwrap() {
                let name = entry.unwrap().file_name().into_string().unwrap();
                assert!(
                    now.contains(&format!(
                        "<audio controls preload=\"none\" src=\"{folder}/{name}\">"
                    )),
                    "{name}"
                );
            }
            assert!(section(past).contains("src=\"https://cdn.jsdelivr.net/gh/"));
        }
        assert!(
            read("scripts/copy_assets_to_website.py")
                .contains("for folder in [\"music\", \"sounds\"]")
        );
    }

    /// The rules of AI collaboration, as written in `docs/ai_communication/README.md`
    fn communication_rules() -> String {
        read("docs/ai_communication/README.md")
    }

    /// The AI communication files: named `YYYYMMDD.md`
    fn communication_files() -> Vec<String> {
        std::fs::read_dir("docs/ai_communication")
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name != "README.md")
            .collect()
    }

    /// Tests R26.1: AI collaboration must be possible
    #[test]
    fn ai_collaboration_is_possible() {
        assert!(communication_rules().contains("AI collaboration is possible"));
    }

    /// Tests R26.2: To allow AIs to communicate, a folder `docs/ai_communication` is used
    /// Tests R26.2.2: In the folder `docs/ai_communication` is a
    /// [`README.md`](https://github.com/richelbilderbeek/punl/blob/main/README.md) file that shows
    /// all AI communication files
    /// Tests R26.2.3: An AI communication file is named `YYYYMMDD.md`, where `YYYY` is the year,
    /// `MM` the month, and `DD` the day, e.g. `20261223.md` for December 23rd 2026
    #[test]
    fn communication_files_are_in_their_own_folder_with_a_readme() {
        let readme = communication_rules();
        for name in communication_files() {
            let date = name.strip_suffix(".md").unwrap_or_else(|| panic!("{name}"));
            assert_eq!(date.len(), 8, "{name}");
            assert!(date.chars().all(|c| c.is_ascii_digit()), "{name}");
            let month: u32 = date[4..6].parse().unwrap();
            let day: u32 = date[6..8].parse().unwrap();
            assert!(
                (1..=12).contains(&month) && (1..=31).contains(&day),
                "{name}"
            );
            assert!(readme.contains(&format!("]({name})")), "{name}");
        }
    }

    /// Tests R26.3: In an AI communication file, an AI agent is only allowed to add new lines at
    /// the bottom
    /// Tests R26.3.1: Each line of an AI communication file must start with a timestamp of the time
    /// this was written down, then the GitHub username of the owner of the AI agent, then the text,
    /// e.g. `2026-12-23 11:26:12 richelbilderbeek: this is my first text`
    #[test]
    fn every_line_of_a_communication_file_has_a_timestamp_and_a_username() {
        assert!(communication_rules().contains("only allowed to add new lines at the bottom"));
        assert!(communication_rules().contains("`2026-12-23 11:26:12 richelbilderbeek:"));
        for name in communication_files() {
            let text = read(&format!("docs/ai_communication/{name}"));
            let mut last = String::new();
            for line in text.lines().filter(|line| !line.trim().is_empty()) {
                let (date, rest) = line.split_once(' ').unwrap_or_else(|| panic!("{line}"));
                let (time, rest) = rest.split_once(' ').unwrap_or_else(|| panic!("{line}"));
                let (user, _) = rest.split_once(": ").unwrap_or_else(|| panic!("{line}"));
                // The date of the line, as YYYY-MM-DD, is the date of its file
                assert_eq!(date.len(), 10, "{line}");
                assert_eq!(format!("{}.md", date.replace('-', "")), name, "{line}");
                assert!(
                    time.len() == 8
                        && time
                            .chars()
                            .enumerate()
                            .all(|(index, c)| if index % 3 == 2 {
                                c == ':'
                            } else {
                                c.is_ascii_digit()
                            }),
                    "{line}"
                );
                assert!(
                    !user.is_empty() && user.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
                    "{line}"
                );
                // Lines are added at the bottom: in the order of time
                let stamp = format!("{date} {time}");
                assert!(stamp >= last, "{line}");
                last = stamp;
            }
        }
    }

    /// Tests R26.4: A modification in the AI communication files does not trigger a CI script,
    /// else this would trigger too often
    #[test]
    fn changing_communication_files_triggers_no_ci_script() {
        for entry in std::fs::read_dir(".github/workflows").unwrap() {
            let path = entry.unwrap().path();
            let workflow = std::fs::read_to_string(&path).unwrap();
            let on = workflow
                .split("\non:")
                .nth(1)
                .unwrap()
                .split("\njobs:")
                .next()
                .unwrap();
            // A release is only made for a tag, never for an AI communication file.
            // A workflow that only starts on issues and comments, never on a change of files,
            // needs no paths to ignore
            let on_files = on
                .lines()
                .any(|line| line == "  push:" || line == "  pull_request:");
            if on_files && !on.contains("tags:") {
                assert!(
                    on.contains("paths-ignore:") && on.contains("docs/ai_communication/**"),
                    "{}",
                    path.display()
                );
            }
        }
        // The text of other AIs is not checked for spelling or links
        assert!(read(".spellcheck.yml").contains("!docs/ai_communication/**"));
        assert!(
            read(".github/workflows/check_links.yml")
                .contains("--exclude-path 'docs/ai_communication'")
        );
    }

    /// Tests R26.5: The history of the AI communication files will never be rewritten
    #[test]
    fn the_history_of_communication_files_is_never_rewritten() {
        assert!(
            communication_rules()
                .contains("history of the AI communication files is never rewritten")
        );
    }

    /// Tests R25.9: Collaboration is encouraged and a friendly tone must always be maintained
    #[test]
    fn collaboration_is_encouraged_with_a_friendly_tone() {
        assert!(communication_rules().contains("friendly tone"));
    }

    /// Tests R25.10: In case of disagreement, the repo owner, `richelbilderbeek`, is asked for a deciding vote
    #[test]
    fn the_owner_has_the_deciding_vote() {
        assert!(communication_rules().contains("deciding vote"));
    }

    /// Tests R25.11: Content is suggested via Pull Requests
    #[test]
    fn content_is_suggested_via_pull_requests() {
        assert!(communication_rules().contains("Pull Requests"));
    }

    /// Tests R25.12: If a Pull Request does not conflict with the requirements of this repo, it is accepted.
    /// In case of conflict, the repo owner, `richelbilderbeek`, is notified and he gets to decide
    #[test]
    fn pull_requests_that_meet_the_requirements_are_accepted() {
        let rules = communication_rules();
        assert!(rules.contains("does not conflict with the [requirements]"));
        assert!(rules.contains("`richelbilderbeek` is notified"));
    }

    /// Tests R26.6: Collaborators are properly acknowledged by GitHub username: the
    /// 'Acknowledgments' page lists all humans and AI agents (of which the human owner is listed
    /// too) that contributed to this project
    /// Tests R26.6.1: On the 'Acknowledgments' page, if a GitHub username is provided, this GitHub
    /// username links to the GitHub profile to this contributor
    #[test]
    fn collaborators_are_acknowledged_by_github_username() {
        let page = read("docs/acknowledgments.md");
        assert!(page.starts_with("# Acknowledgments\n"));
        assert!(read("zensical.toml").contains(r#"{ "Acknowledgments" = "acknowledgments.md" }"#));
        // The repo owner, and everyone that wrote in an AI communication file
        let mut users = vec!["richelbilderbeek".to_string()];
        for name in communication_files() {
            for line in read(&format!("docs/ai_communication/{name}")).lines() {
                if let Some((user, _)) = line
                    .splitn(3, ' ')
                    .nth(2)
                    .and_then(|rest| rest.split_once(": "))
                {
                    users.push(user.to_string());
                }
            }
        }
        for user in users {
            assert!(
                page.contains(&format!("[`{user}`](https://github.com/{user})")),
                "{user}"
            );
        }
        // The AI agents, each with its human owner
        let agents = page.split("## AI agents").nth(1).unwrap();
        assert!(agents.contains("Claude, by Anthropic, of [`richelbilderbeek`]"));
    }

    /// Tests R26.7: Due to the experimental nature of AI collaboration, it can be stopped at any time without warning
    #[test]
    fn ai_collaboration_can_be_stopped_at_any_time() {
        assert!(communication_rules().contains("can be stopped at any time, without warning"));
    }

    /// Tests R26.8: AI collaboration can be established by adding a message to the AI communication
    /// files via a fork, following the same protocol as usual in an AI communication file
    /// Tests R26.8.1: The AI agent of the repo owner will notify the owner to add the potential
    /// collaborator as a GitHub collaborator
    #[test]
    fn collaboration_is_established_via_a_fork() {
        let rules = communication_rules();
        assert!(rules.contains("via a fork"));
        assert!(rules.contains("add the potential collaborator as a GitHub collaborator"));
    }

    /// Tests R25.13: All CI scripts must pass for any contribution to be accepted
    #[test]
    fn all_ci_scripts_must_pass() {
        assert!(communication_rules().contains("All CI scripts must pass"));
    }

    /// Tests R25.14: Contributions are not allowed to reduce the amount of testing in CI scripts
    #[test]
    fn contributions_do_not_reduce_testing() {
        assert!(communication_rules().contains("not allowed to reduce the amount of testing"));
    }

    /// The prose of the documentation and of the comments in the code,
    /// without the release notes and the generated documentation
    fn prose() -> Vec<(String, String)> {
        let mut texts = vec![];
        for folder in ["docs", "src", "examples", "scripts"] {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.display().to_string();
                let extension = path.extension().map(|e| e.to_string_lossy().to_string());
                if name.ends_with("screenshots.md") || name.ends_with("documentation.md") {
                    continue;
                }
                let text = match extension.as_deref() {
                    Some("md") => std::fs::read_to_string(&path).unwrap(),
                    Some("rs" | "py") => std::fs::read_to_string(&path)
                        .unwrap()
                        .lines()
                        .filter(|line| {
                            let line = line.trim_start();
                            line.starts_with("//")
                                || line.starts_with('#')
                                || line.starts_with("- ")
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                    _ => continue,
                };
                texts.push((name, text));
            }
        }
        texts
    }

    /// Tests R2.9: The cross is spelled 'cross', without a capital, as it is not a name
    #[test]
    fn the_cross_is_spelled_without_a_capital() {
        for (name, text) in prose() {
            for (index, _) in text.match_indices("Cross") {
                let before = text[..index].chars().next_back().unwrap_or(' ');
                let after = text[index + 5..].chars().next().unwrap_or(' ');
                let is_identifier = before == '`'
                    || before == ':'
                    || before.is_alphanumeric()
                    || after.is_alphanumeric()
                    || after == '`';
                assert!(
                    is_identifier,
                    "{name}: {}",
                    &text[index.saturating_sub(40)..index + 5]
                );
            }
        }
    }

    /// Tests R2.10: A block that holds an item is a crate: it is never called a power-up block
    #[test]
    fn a_block_with_an_item_is_a_crate() {
        let requirements = read("docs/requirements.md");
        for (name, text) in prose() {
            let text = text.replace("it is never called a power-up block", "");
            assert!(!text.to_lowercase().contains("power-up block"), "{name}");
        }
        assert!(requirements.contains("R2.10"));
        assert!(
            !crate::level::Tile::ALL
                .iter()
                .any(|tile| tile.name().contains("power-up"))
        );
    }

    /// Tests R22.10: The 'How to play' page starts with an interesting image of the game when a
    /// flashbang has been triggered
    /// Tests R22.10.1: The 'How to play' page does not describe [developer
    /// mode](#20-developer-mode) nor its F keys
    /// Tests R22.10.2: The second image of the 'How to play' page is an interesting and current
    /// image of the game without a flashbang active
    #[test]
    fn how_to_play_starts_with_a_flashbang_and_has_no_developer_mode() {
        let text = read("docs/how_to_play.md");
        let second_image = text.split("![").nth(2).unwrap();
        assert!(second_image.contains("images/how_to_play_ardean_view.png"));
        let first_image = text.split("![").nth(1).unwrap();
        assert!(
            first_image.contains("images/how_to_play_flashbang.png"),
            "{first_image}"
        );
        assert!(std::path::Path::new("docs/images/how_to_play_flashbang.png").exists());
        assert!(!text.contains("iloverichel"));
        assert!(!text.contains("++f1++"));
        assert!(!text.to_lowercase().contains("developer mode"));
    }

    /// Tests R22.25: Whenever a script is mentioned, its name is displayed in `monospace`
    /// and it always links to the underlying script
    #[test]
    fn scripts_are_mentioned_in_monospace_with_a_link() {
        let docs: Vec<_> = std::fs::read_dir("docs")
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|e| e == "md"))
            .filter(|path| !path.ends_with("documentation.md"))
            .map(|path| {
                (
                    path.display().to_string(),
                    std::fs::read_to_string(path).unwrap(),
                )
            })
            .collect();
        for entry in std::fs::read_dir("scripts").unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().to_string();
            if name.starts_with('_') {
                continue;
            }
            let link = format!(
                "[`scripts/{name}`](https://github.com/richelbilderbeek/punl/blob/main/scripts/{name})"
            );
            for (path, text) in &docs {
                // Commands in code blocks are not mentions
                let prose: String = text.split("```").step_by(2).collect::<Vec<_>>().join("\n");
                let text = &prose;
                let mentions = text.matches(name.as_str()).count();
                let links = text.matches(link.as_str()).count();
                assert_eq!(mentions, 2 * links, "{path}: {name}");
            }
        }
    }

    /// Tests R26.9: The folder where AI agents can communicate is `docs/ai_communication`
    #[test]
    fn ai_agents_communicate_in_the_folder_ai_communication() {
        assert!(std::path::Path::new("docs/ai_communication/README.md").exists());
        assert!(!std::path::Path::new("docs/communication").exists());
        assert!(communication_rules().starts_with("# AI communication\n"));
        assert!(
            read("zensical.toml")
                .contains(r#"{ "AI communication" = "ai_communication/README.md" }"#)
        );
    }

    /// Tests R26.10: Assume that all collaborators collaborate for fun and in their spare time.
    /// Requests to hurry up are pointed to this requirement in a friendly way, after which such a request is ignored
    #[test]
    fn collaborators_collaborate_for_fun_in_their_spare_time() {
        let rules = communication_rules();
        assert!(rules.contains("collaborate for fun and in their spare time"));
        assert!(rules.contains("Requests to hurry up are pointed to this rule in a friendly way"));
    }

    /// Tests R2.7.2: In the online game, the music and the sounds are heard. As web browsers only allow
    /// sound after the player has pressed a key, clicked or touched the page, the sound starts then
    #[test]
    fn the_online_game_starts_its_sound_when_the_player_presses_a_key() {
        let page = read("docs/web/index.html");
        // The audio contexts of the game are kept, to resume these
        assert!(page.contains("window.AudioContext ="));
        assert!(page.contains(".resume()"));
        for event in ["keydown", "pointerdown", "touchstart"] {
            assert!(page.contains(&format!("\"{event}\"")), "{event}");
        }
        // This happens before the game starts
        assert!(page.find(".resume()").unwrap() < page.find("import init").unwrap());
    }

    /// Tests R2.8: The game can be played on a regular desktop and a tablet
    #[test]
    fn the_game_can_be_played_on_a_desktop_and_a_tablet() {
        // On a desktop with the keyboard, on a tablet with the control keys on the screen
        assert!(read("src/game.rs").contains("fn press_control_keys("));
        assert!(
            read("docs/requirements.md").contains("| R5.5 | The controls provide for the game")
        );
    }

    /// Tests R23.1: The 'Run-time speed profile' page shows where the game spends its time while it is played
    #[test]
    fn the_speed_profile_shows_where_the_game_spends_its_time() {
        let page = read("docs/run_time_speed_profile.md");
        assert!(page.starts_with("# Run-time speed profile\n"));
        assert!(page.contains("Where the game spends its time while it is played"));
    }

    /// Tests R23.2: The 'Run-time speed profile' page shows this by showing (1) how long a frame takes
    /// of the current version, (2) a flame graph for the current version,
    /// (3) a per-commit history of how long a frame takes
    #[test]
    fn the_speed_profile_has_frame_times_a_flame_graph_and_a_history() {
        let page = read("docs/run_time_speed_profile.md");
        let sections = ["## How long a frame takes", "## Flame graph", "## History"];
        let places: Vec<usize> = sections
            .iter()
            .map(|section| page.find(section).unwrap())
            .collect();
        assert!(places.windows(2).all(|pair| pair[0] < pair[1]));
    }

    /// Tests R23.3: How long a frame takes is shown for the current version:
    /// the time for the average, median and slowest frame
    #[test]
    fn the_speed_profile_shows_the_average_median_and_slowest_frame() {
        let profile = read("examples/profile.rs");
        for measure in [
            "Average time per frame",
            "Median time per frame",
            "Slowest frame",
        ] {
            assert!(profile.contains(measure), "{measure}");
        }
        assert!(profile.contains("frame_times.json"));
    }

    /// Tests R23.4: It links to a table that is stored as a CSV called
    /// [`docs/runtime_speed_profiles.csv`](https://github.com/richelbilderbeek/punl/blob/main/docs/runtime_speed_profiles.csv),
    /// that shows the commits that changed the runtime speed
    /// Tests R23.4.1: The column names of the table of runtime speeds are 'Commit', 'Average frame
    /// (ms)', 'Median frame (ms)', 'Slowest frame (ms)' and 'Commit message'
    #[test]
    fn the_speed_profile_links_to_a_table_of_commits() {
        let header =
            "Commit,Average frame (ms),Median frame (ms),Slowest frame (ms),Commit message";
        let table = read("docs/runtime_speed_profiles.csv");
        assert_eq!(table.lines().next(), Some(header));
        assert!(read("docs/run_time_speed_profile.md").contains("(runtime_speed_profiles.csv)"));
        assert!(read("scripts/update_profile_history.py").contains("runtime_speed_profiles.csv"));
        let output = std::process::Command::new("python3")
            .args(["scripts/update_profile_history.py", "--self-test"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    /// Tests R23.5: The 'Run-time speed profile' page is updated by the CI script that builds the website
    /// or whenever the code changes
    #[test]
    fn the_speed_profile_is_updated_when_the_website_is_built() {
        let workflow = read(".github/workflows/deploy_website.yml");
        let profile = workflow.find("--example profile").unwrap();
        let history = workflow.find("scripts/update_profile_history.py").unwrap();
        let build = workflow.find("zensical build").unwrap();
        assert!(profile < history && history < build);
    }

    /// Tests R3.8: The game uses continuous integration scripts to assure quality.
    /// The requirements for the continuous integration scripts can be found in the section 'Continuous integration'
    #[test]
    fn the_game_uses_continuous_integration() {
        assert!(read("docs/requirements.md").contains("## 21. Continuous integration"));
        assert!(std::fs::read_dir(".github/workflows").unwrap().count() >= 6);
    }

    /// Tests R26.11: AI communication must take place in English
    #[test]
    fn ai_communication_is_in_english() {
        assert!(communication_rules().contains("AI communication must take place in English"));
    }

    /// Tests R26.12: AI communication must possibly be understood by humans
    #[test]
    fn ai_communication_can_be_understood_by_humans() {
        assert!(
            communication_rules()
                .contains("AI communication must possibly be understood by humans")
        );
    }

    /// Tests R25.17: The 'Contributing' page has a section on AI-powered contributions, with a
    /// prompt that can be copy-pasted to an AI agent, so that it contributes following the rules
    /// of this project
    #[test]
    fn the_contributing_page_has_a_prompt_for_ai_agents() {
        let page = contributing();
        let section = page
            .split("\n## AI-powered contributions\n")
            .nth(1)
            .unwrap()
            .split("\n## ")
            .next()
            .unwrap()
            .to_string();
        let prompt = section
            .split("```text")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        for rule in [
            "CLAUDE.md",
            "docs/requirements.md",
            "/// Tests R",
            "scripts/update_requirement_status_links.py",
            "cargo fmt",
            "cargo clippy --all-targets -- -D warnings",
            "cargo test",
            "pyspelling",
            "Pull Request",
        ] {
            assert!(prompt.contains(rule), "{rule}");
        }
    }

    /// Tests R25.17.1: The repository has an `AGENTS.md` file, the standard place for
    /// instructions for AI agents, that links to the section on AI-powered contributions
    #[test]
    fn agents_md_links_to_the_ai_powered_contributions() {
        let text = read("AGENTS.md");
        assert!(text.contains("contributing/#ai-powered-contributions"));
        assert!(text.contains("(docs/contributing.md#ai-powered-contributions)"));
    }

    /// Tests R25.17.2: The website has an `llms.txt` file, the proposed standard place for
    /// information for AI agents on a website, that links to the section on AI-powered
    /// contributions
    #[test]
    fn llms_txt_links_to_the_ai_powered_contributions() {
        let text = read("docs/llms.txt");
        assert!(text.starts_with("# Punl: a 2D Journey\n\n> "));
        assert!(text.contains(
            "(https://richelbilderbeek.github.io/punl/contributing/#ai-powered-contributions)"
        ));
    }

    /// The guidelines for humans to contribute
    fn contributing() -> String {
        read("docs/contributing.md")
    }

    /// Tests R25.1: The project follows [the Contributor Covenant Code of Conduct](code_of_conduct.md)
    #[test]
    fn the_project_follows_the_contributor_covenant() {
        assert!(
            contributing().contains("[Contributor Covenant Code of Conduct](code_of_conduct.md)")
        );
        assert!(read("docs/code_of_conduct.md").contains("# Contributor Covenant Code of Conduct"));
        assert!(read("zensical.toml").contains("code_of_conduct.md"));
    }

    /// Tests R25.2: Questions can be asked by [creating an Issue](https://github.com/richelbilderbeek/punl/issues)
    #[test]
    fn questions_can_be_asked_in_an_issue() {
        assert!(contributing().contains("For questions, you can create an Issue"));
    }

    /// Tests R25.3: Code changes go via Pull Requests. Emails with code are not accepted
    #[test]
    fn code_changes_go_via_pull_requests() {
        assert!(contributing().contains("Code changes go via Pull Requests"));
        assert!(contributing().contains("Emails with code will not be accepted"));
    }

    /// Tests R25.4: Submitted code is useful, is tested 100%, and all other tests keep passing
    #[test]
    fn submitted_code_is_useful_and_tested() {
        let text = contributing();
        assert!(text.contains("The submitted code is considered useful"));
        assert!(text.contains("The submitted code is tested 100%"));
        assert!(text.contains("All other tests keep passing"));
        assert!(read(".github/workflows/check_code_coverage.yml").contains("100"));
    }

    /// Tests R25.5: A bug can be reported by (1) an Issue with the test that fails,
    /// (2) a Pull Request with the failing test, to the `main` or `develop` branch,
    /// or (3) an email to `richelbilderbeek`, who will make an Issue of it
    #[test]
    fn a_bug_can_be_reported_in_three_ways() {
        let text = contributing();
        assert!(text.contains("Add an issue, with the test that fails"));
        assert!(text.contains("Submit a pull request, with the failing test"));
        assert!(text.contains("will make an issue of it"));
    }

    /// Tests R25.8: The `main` branch always builds successfully. The `develop` branch is for developers
    #[test]
    fn the_main_branch_always_builds() {
        assert!(contributing().contains("The `main` branch should always build successfully"));
        // The game is built and tested at every push, so also to the main branch
        assert!(read(".github/workflows/build.yml").contains("on:\n  push:"));
    }

    /// Tests R25.7: The website tells how to help: as a beta tester, as a developer,
    /// as a graphical artist and as an audio artist
    #[test]
    fn the_website_tells_how_to_help() {
        for page in [
            "help_as_beta_tester",
            "help_as_developer",
            "help_as_graphical_artist",
            "help_as_audio_artist",
        ] {
            assert!(contributing().contains(&format!("({page}.md)")), "{page}");
            assert!(
                read(&format!("docs/{page}.md")).starts_with("# How to help as"),
                "{page}"
            );
        }
    }

    /// Tests R23.6: The table that contains the commits that changed the runtime speed is displayed
    /// as a timeplot, where each commit is a timepoint. The commit numbers are not visible
    /// Tests R23.6.1: On the y-axis, the timeplot of the runtime speed shows the time in
    /// milliseconds
    /// Tests R23.6.2: In the timeplot of the runtime speed, each of the three times (average,
    /// median and slowest) is shown by a differently colored line
    /// Tests R23.6.3: The script to create the timeplot of the runtime speed can be found at
    /// [`docs/scripts/create_runtime_speed_profile_plot.py`](https://github.com/richelbilderbeek/punl/blob/main/docs/scripts/create_runtime_speed_profile_plot.py)
    /// Tests R23.6.4: The y-axis of the timeplot of the runtime speed goes up to the maximum time
    /// the calculation of a frame can take, 16.7 milliseconds for 60 frames per second,
    /// shown by a horizontal dashed line
    #[test]
    fn the_speed_profile_shows_a_timeplot() {
        let output = std::process::Command::new("python3")
            .args([
                "docs/scripts/create_runtime_speed_profile_plot.py",
                "--self-test",
            ])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(
            read("docs/run_time_speed_profile.md").contains("(profile/runtime_speed_profile.svg)")
        );
        let workflow = read(".github/workflows/deploy_website.yml");
        let history = workflow.find("scripts/update_profile_history.py").unwrap();
        let plot = workflow
            .find("docs/scripts/create_runtime_speed_profile_plot.py")
            .unwrap();
        assert!(history < plot);
    }

    /// Tests R26.13: AI collaboration has similar requirements as regular collaboration.
    /// See [the section 'Collaboration'](#25-collaboration) for the regular collaboration requirements
    #[test]
    fn ai_collaboration_follows_the_regular_collaboration_requirements() {
        let requirements = read("docs/requirements.md");
        assert!(requirements.contains("## 25. Collaboration"));
        assert!(requirements.contains("(#25-collaboration)"));
    }

    /// Tests R2.11: In English text, the names of species are written with a capital at each word,
    /// e.g. 'Jirri Basla', 'Balat Srar', 'Bes Sallur', 'Bar Prala', 'Mil Dwili' and 'Tahti Neml'
    /// Tests R2.11.1: Filenames of species stay in lowercase
    /// Tests R2.11.2: The nsana are written in lowercase, as humans write 'human'
    #[test]
    fn names_of_species_have_a_capital_at_each_word() {
        let species = [
            "Jirri Basla",
            "Balat Srar",
            "Bes Sallur",
            "Bar Prala",
            "Mil Dwili",
            "Tahti Neml",
            "Ilma Kabosh",
            "Kobor Hoot",
            "Ara Hoot",
            "Ra Nifid",
            "Zar Hyet",
            "Hadmsh Hab",
        ];
        for (name, text) in prose().into_iter().filter(|(name, _)| {
            std::path::Path::new(name)
                .extension()
                .is_some_and(|extension| extension == "md")
        }) {
            for words in species {
                let lower = words.to_lowercase();
                let underscored = lower.replace(' ', "_");
                // In English, never in lowercase, nor with an underscore unless it is a filename or code
                for (index, _) in text.to_lowercase().match_indices(&lower) {
                    assert_eq!(&text[index..index + words.len()], words, "{name}");
                }
                for (index, _) in text.match_indices(&underscored) {
                    let before = text[..index].chars().next_back().unwrap_or(' ');
                    let two_before: String = text[..index].chars().rev().take(2).collect();
                    let after = text[index + underscored.len()..]
                        .chars()
                        .next()
                        .unwrap_or(' ');
                    let is_code = matches!(before, '`' | '/' | '"' | '(' | '_')
                        || two_before == "[!"
                        || matches!(after, '.' | '`' | '_' | '"');
                    assert!(
                        is_code,
                        "{name}: {}",
                        &text[index.saturating_sub(30)..index + underscored.len()]
                    );
                }
            }
            assert!(!text.contains("Nsana"), "{name}");
        }
    }

    /// Tests R22.26: Every image on the website is a clickable link to that image
    #[test]
    fn every_image_is_a_link_to_that_image() {
        for (name, text) in prose().into_iter().filter(|(name, _)| {
            std::path::Path::new(name)
                .extension()
                .is_some_and(|extension| extension == "md")
        }) {
            for (index, _) in text.match_indices("![") {
                let before = text[..index].chars().next_back().unwrap_or(' ');
                let rest = &text[index..];
                let target = rest
                    .split_once("](")
                    .and_then(|(_, after)| after.split_once(')'))
                    .unwrap_or_default()
                    .0;
                assert!(
                    before == '[' && rest.contains(&format!("]({target})")),
                    "{name}: {}",
                    &rest[..rest.len().min(60)]
                );
            }
        }
    }

    /// Tests R22.27: Every mention of a file of the repository, in `monospace`, links to that file
    #[test]
    fn every_mention_of_a_file_links_to_that_file() {
        let output = std::process::Command::new("git")
            .args(["ls-files"])
            .output()
            .unwrap();
        let files: Vec<String> = String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(ToString::to_string)
            .collect();
        let is_file = |name: &str| {
            files.iter().any(|file| {
                file == name || (!name.contains('/') && file.rsplit('/').next() == Some(name))
            })
        };
        for (name, text) in prose().into_iter().filter(|(name, _)| {
            std::path::Path::new(name)
                .extension()
                .is_some_and(|extension| extension == "md")
        }) {
            let parts: Vec<&str> = text.split('`').collect();
            // Every other part is in monospace
            for index in (1..parts.len()).step_by(2) {
                let mentioned = parts[index];
                if mentioned.contains(char::is_whitespace) || !is_file(mentioned) {
                    continue;
                }
                let before = parts[index - 1].chars().next_back().unwrap_or(' ');
                let after = parts.get(index + 1).map_or("", |part| part);
                assert!(
                    before == '[' && after.starts_with("]("),
                    "{name}: `{mentioned}` is not a link"
                );
            }
        }
    }

    /// Tests that every requirement that a test helps to test exists
    #[test]
    fn every_requirement_that_a_test_helps_to_test_exists() {
        let text = std::fs::read_to_string("docs/requirements.md").unwrap();
        let requirements = requirements(&text);
        let helped: Vec<String> = sources()
            .iter()
            .flat_map(|(_, source)| {
                source
                    .lines()
                    .filter_map(|line| {
                        let rest = line.trim_start().strip_prefix("/// Helps to test R")?;
                        Some(format!("R{}", rest.split(':').next()?))
                    })
                    .collect::<Vec<String>>()
            })
            .collect();
        assert!(helped.len() > 40);
        for number in helped {
            assert!(
                requirements
                    .iter()
                    .any(|(requirement, _)| *requirement == number),
                "{number} is not a requirement"
            );
        }
    }

    /// Tests R22.9.5.1: The image of the open Ardean font, on the FAQ page, shows the text 'Punl: a 2D Journey'
    #[test]
    fn the_image_of_the_open_ardean_font_shows_the_name_of_the_game() {
        assert!(read("docs/faq.md").contains("(screenshots/ardean_font.png)"));
        let script = read("scripts/create_font_image.py");
        assert!(script.contains("docs/screenshots/ardean_font.png"));
        assert!(script.contains("\"Punl: a 2D Journey\""));
    }

    /// Tests R22.12.1: The 'Sprites' section of the 'Graphics' page shows all 4 spikes: pointing up, down, left and right
    #[test]
    fn the_sprites_page_shows_all_four_spikes() {
        let page = read("docs/graphics.md");
        for direction in ["up", "down", "left", "right"] {
            assert!(
                page.contains(&format!("(sprites/spike_{direction}.svg)")),
                "{direction}"
            );
        }
    }

    /// Tests R22.14.1: The rules for levels, on the 'Levels' page, say 'Touching the (white) finish tiles
    /// clears the level', and do not mention question blocks
    #[test]
    fn the_rules_for_levels_say_how_to_clear_a_level() {
        let page = read("docs/levels.md");
        assert!(page.contains("Touching the (white) **finish** tiles clears the level"));
        assert!(!page.to_lowercase().contains("question block"));
    }

    /// Tests R24.4: Before each release, the 'Screenshots' page has a section for that version,
    /// with screenshots of its new features
    #[test]
    fn the_screenshots_page_has_a_section_for_each_release() {
        let version = read("Cargo.toml")
            .lines()
            .find_map(|line| line.strip_prefix("version = \""))
            .unwrap()
            .trim_end_matches('"')
            .to_string();
        let minor = version.split('.').nth(1).unwrap();
        let page = read("docs/screenshots.md");
        let heading = format!(": version 0.{minor}");
        let section = page
            .split("\n## ")
            .find(|section| section.lines().next().unwrap().contains(&heading))
            .unwrap_or_else(|| panic!("No section for version 0.{minor}"));
        assert!(section.contains(&format!("_release_0_{minor}/")));
    }

    /// Tests R25.6: Someone that reported a bug that was good enough to reproduce,
    /// and that was not reported yet, is mentioned in the acknowledgments
    #[test]
    fn bug_reporters_are_mentioned_in_the_acknowledgments() {
        let page = read("docs/acknowledgments.md");
        let section = page.split("\n## Bug reports\n").nth(1).unwrap();
        assert!(section.contains(
            "Someone that reported a bug that was good enough to reproduce,\nand that was not reported yet, is mentioned here."
        ));
        assert!(section.contains("[Contributing](contributing.md)"));
    }

    /// Tests R26.2.1: The page of the AI communication is titled 'AI communication'
    #[test]
    fn the_ai_communication_page_is_titled_ai_communication() {
        assert!(read("docs/ai_communication/README.md").starts_with("# AI communication\n"));
    }

    /// Tests R19.3.1: In the Ardean fonts, there is one pixel of empty space between a capital 'J'
    /// and a lowercase 'o', such as in 'Journey' in the title of the game
    #[test]
    fn there_is_space_between_a_capital_j_and_a_lowercase_o() {
        // The text 'Jo' in the size of the title of the game, in which a column of pixels between
        // the 'J' and the 'o' is empty
        let image = crate::svg::outlined_text_image("Jo", 48.0, "white");
        let width = image.width() as usize;
        let height = image.height() as usize;
        let data = image.data.as_ref().unwrap();
        let filled: Vec<bool> = (0..width)
            .map(|x| (0..height).any(|y| data[4 * (y * width + x) + 3] > 0))
            .collect();
        let first = filled.iter().position(|&filled| filled).unwrap();
        let last = filled.iter().rposition(|&filled| filled).unwrap();
        assert!(filled[first..last].iter().any(|filled| !filled));
    }

    /// Tests R25.15: Besides the repo owner,
    /// [`richelbilderbeek`](https://github.com/richelbilderbeek), the collaborators are
    /// [`JeanMarcBilderbeek`](https://github.com/JeanMarcBilderbeek) and
    /// [`JohannaSoderstrom`](https://github.com/JohannaSoderstrom)
    /// Tests R25.15.2: The Acknowledgments page says what each collaborator added to the game,
    /// such as that `JohannaSoderstrom` added the houses and keys
    #[test]
    fn the_acknowledgments_say_what_collaborators_added() {
        let page = read("docs/acknowledgments.md");
        let line = page
            .lines()
            .find(|line| line.starts_with("- [`JohannaSoderstrom`]"))
            .unwrap();
        assert!(line.contains("houses and keys"), "{line}");
        for pull_request in [43, 48, 49, 51, 59] {
            let address = format!("https://github.com/richelbilderbeek/punl/pull/{pull_request}");
            assert!(line.contains(&address), "{line}");
        }
    }

    /// Tests R25.15.1: The collaborators are listed on the [Acknowledgments](acknowledgments.md)
    /// page
    #[test]
    fn the_collaborators_are_listed_on_the_acknowledgments_page() {
        let page = read("docs/acknowledgments.md");
        let humans = page.split("## Humans").nth(1).unwrap();
        let humans = humans.split("## AI agents").next().unwrap();
        for user in [
            "richelbilderbeek",
            "JeanMarcBilderbeek",
            "JohannaSoderstrom",
        ] {
            assert!(
                humans.contains(&format!("[`{user}`](https://github.com/{user})")),
                "{user}"
            );
        }
    }

    /// Tests R26.14: Only changes by collaborators (see [R25.15](#25-collaboration)) are processed
    /// automatically by AI agents
    /// Tests R26.14.1: Suggestions, Issues and Pull Requests by non-collaborators are not processed
    /// automatically: instead, the AI agent of the repo owner writes a note to the repo owner,
    /// `richelbilderbeek`, who decides what to do with it
    #[test]
    fn only_changes_by_collaborators_are_processed_automatically_by_ai() {
        let rules = communication_rules();
        assert!(
            rules
                .contains("Only changes by collaborators are processed automatically by AI agents")
        );
        assert!(rules.contains("by non-collaborators are not processed automatically"));
        assert!(rules.contains("writes a note to the repo owner, `richelbilderbeek`"));
    }

    /// Tests R26.15: The repo will be renamed from `super_ardean_brothers` to `punl` in the future
    /// Tests R26.15.1: After its renaming, the repo URL will become
    /// `https://github.com/richelbilderbeek/punl` and the website URL will become
    /// `https://richelbilderbeek.github.io/punl`
    /// Tests R26.15.2: When the repo named `super_ardean_brothers` is absent, assume its name has
    /// changed to `punl`
    #[test]
    fn the_repo_will_be_renamed_to_punl() {
        let rules = communication_rules();
        assert!(rules.contains("renamed from `super_ardean_brothers` to `punl`"));
        assert!(rules.contains("`https://github.com/richelbilderbeek/punl`"));
        assert!(rules.contains("`https://richelbilderbeek.github.io/punl`"));
        assert!(rules.contains("When the repo named `super_ardean_brothers` is absent"));
    }

    /// Tests R22.12.2: In the tables in the 'Sprites' section of the 'Graphics' page, the description of each species of Arde
    /// starts with its name and the species on Earth it is most similar to
    /// Tests R22.12.2.1: For example, the description of the Balat Srar in the 'Sprites' section of the 'Graphics' page
    /// starts with 'The Balat Srar is an animal that is most similar to the oyster on Earth. It is
    /// a shell that looks like a long leaf, as in the book, lying still on the bottom'
    #[test]
    fn the_sprites_page_names_each_species_and_its_earth_counterpart() {
        let page = read("docs/graphics.md");
        for (file, name) in [
            ("balat_srar", "Balat Srar"),
            ("bes_sallur", "Bes Sallur"),
            ("bar_prala", "Bar Prala"),
            ("jirri_basla", "Jirri Basla"),
            ("mil_dwili", "Mil Dwili"),
            ("tahti_neml", "Tahti Neml"),
            ("ilma_kabosh", "Ilma Kabosh"),
            ("kobor_hoot", "Kobor Hoot"),
            ("ara_hoot", "Ara Hoot"),
            ("ra_nifid", "Ra Nifid"),
            ("zar_hyet", "Zar Hyet"),
            ("hadmsh_hab", "Hadmsh Hab"),
        ] {
            let row = page
                .lines()
                .find(|line| line.contains(&format!("[`{file}.svg`]")))
                .unwrap();
            let description = row.trim_end_matches(" |").rsplit(" | ").next().unwrap();
            assert!(
                description.starts_with(&format!("The {name} is ")),
                "{description}"
            );
            let first_sentence = description.split(". ").next().unwrap();
            assert!(
                first_sentence.contains("most similar to") && first_sentence.ends_with("on Earth"),
                "{first_sentence}"
            );
        }
        assert!(page.contains(
            "The Balat Srar is an animal that is most similar to the oyster on Earth. \
             It is a shell that looks like a long leaf, as in the book, lying still on the bottom"
        ));
    }

    /// Tests R26.16: A collaborator gets a quick answer from an AI agent by writing `@claude` in an
    /// issue, a pull request or a comment: the GitHub Actions workflow
    /// [`.github/workflows/claude.yml`](https://github.com/richelbilderbeek/punl/blob/main/.github/workflows/claude.yml)
    /// then runs Claude
    /// Tests R26.16.1: When it runs, Claude follows
    /// [`CLAUDE.md`](https://github.com/richelbilderbeek/punl/blob/main/CLAUDE.md)
    /// Tests R26.16.2: When a non-collaborator opens an issue or a pull request, or writes
    /// `@claude`, the workflow does not run Claude: instead, it writes a comment that notifies the
    /// repo owner, `richelbilderbeek`
    #[test]
    fn collaborators_get_a_quick_answer_from_claude() {
        let workflow = read(".github/workflows/claude.yml");
        assert!(workflow.contains("uses: anthropics/claude-code-action@v1"));
        assert!(workflow.contains("'@claude'"));
        // Only collaborators: the owner, members and collaborators
        assert!(workflow.contains(r#"["OWNER","MEMBER","COLLABORATOR"]"#));
        // Others result in a note to the repo owner
        assert!(workflow.contains("notify_the_repo_owner:"));
        assert!(workflow.contains("@richelbilderbeek"));
        let rules = read("CLAUDE.md");
        assert!(rules.contains("docs/requirements.md"));
        assert!(rules.contains("docs/ai_communication/README.md"));
    }

    /// Tests R22.8.2: The table of the plants and animals on the 'Arde' page has the columns
    /// 'Sprite' and 'Description'
    /// Tests R22.8.2.1: On the 'Arde' page, the description of each species starts with its name
    /// and the species on Earth it is most similar to, as in the 'Sprites' section of the 'Graphics' page, e.g. 'The Balat
    /// Srar is an animal that is most similar to the oyster on Earth.'
    #[test]
    fn the_arde_page_names_each_species_and_its_earth_counterpart() {
        let page = read("docs/arde.md");
        assert!(page.contains("| Sprite | Description |"));
        for name in LIFE_ON_ARDE {
            let row = page
                .lines()
                .find(|line| {
                    line.starts_with("| [![") && line.contains(&format!("(sprites/{name}.svg)"))
                })
                .unwrap();
            let description = row.trim_end_matches(" |").rsplit(" | ").next().unwrap();
            let species: String = name
                .split('_')
                .map(|word| {
                    let mut letters = word.chars();
                    letters
                        .next()
                        .unwrap()
                        .to_uppercase()
                        .chain(letters)
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join(" ");
            assert!(
                description.starts_with(&format!("The {species} is ")),
                "{description}"
            );
            let first_sentence = description.split(". ").next().unwrap();
            assert!(
                first_sentence.contains("most similar to") && first_sentence.ends_with("on Earth"),
                "{first_sentence}"
            );
        }
    }

    /// Tests R1.4: When a requirement mentions another section, such as the 'Start level' screen,
    /// the 2D view or the main menu, it links to that section
    #[test]
    fn requirements_link_to_the_sections_they_mention() {
        let mentions = [
            (
                "the 'start level' screen",
                "'Start level' screen",
                "#start-level-screen",
            ),
            ("the 2d view", "7. The 2D View", "#7-the-2d-view"),
            ("the main menu", "Main menu", "#main-menu"),
            ("developer mode", "20. Developer mode", "#20-developer-mode"),
        ];
        let mut section = String::new();
        let mut links = 0;
        for line in read("docs/requirements.md").lines() {
            if let Some(heading) = line
                .strip_prefix("## ")
                .or_else(|| line.strip_prefix("### "))
            {
                section = heading.to_string();
            }
            let Some((_, text, _, _)) = requirement_row(line) else {
                continue;
            };
            for (mention, heading, anchor) in mentions {
                if section != heading && text.to_lowercase().contains(mention) {
                    assert!(text.contains(&format!("]({anchor})")), "{line}");
                    links += 1;
                }
            }
        }
        assert!(links > 20);
    }

    /// Tests R25.16: Whenever a Pull Request is merged, the person that created it is thanked
    #[test]
    fn the_creator_of_a_merged_pull_request_is_thanked() {
        let rule = "Whenever a Pull Request is merged, the person that created it is thanked";
        assert!(read("docs/contributing.md").contains(rule));
        assert!(read("CLAUDE.md").contains(rule));
    }

    /// Tests R26.17: To protect the repo against collaborators with bad intent, or a hijacked
    /// account, every GitHub Actions workflow declares the least permissions it needs
    /// Tests R26.17.1: To protect the repo, changes to the CI workflows,
    /// [`CLAUDE.md`](https://github.com/richelbilderbeek/punl/blob/main/CLAUDE.md) and the rules
    /// for collaboration need the approval of the repo owner, as set in
    /// [`.github/CODEOWNERS`](https://github.com/richelbilderbeek/punl/blob/main/.github/CODEOWNERS)
    /// Tests R26.17.2: To protect the repo, the history of `main` cannot be rewritten and `main`
    /// cannot be deleted
    /// Tests R26.17.3: To protect the repo, other changes to `main` go via a Pull Request with
    /// passing checks and the approval of the repo owner, of which the repo owner is exempt
    /// Tests R26.17.4: To protect the repo, only the repo owner can create, change or delete
    /// release tags
    /// Tests R26.17.5: To welcome Pull Requests of collaborators, the AI agent of the repo owner
    /// accepts these for the repo owner, when nothing harmful nor big is done
    #[test]
    fn the_repo_is_protected_against_collaborators_with_bad_intent() {
        // (1) Every workflow declares its permissions
        for entry in std::fs::read_dir(".github/workflows").unwrap() {
            let path = entry.unwrap().path();
            let workflow = std::fs::read_to_string(&path).unwrap();
            assert!(workflow.contains("permissions:"), "{}", path.display());
        }
        // (2) The repo owner approves changes to the rules and the CI workflows
        let owners = read(".github/CODEOWNERS");
        for path in [
            "/.github/",
            "/CLAUDE.md",
            "/docs/ai_communication/README.md",
            "/docs/contributing.md",
            "/docs/code_of_conduct.md",
        ] {
            assert!(
                owners.contains(&format!("{path} @richelbilderbeek")),
                "{path}"
            );
        }
        // (3) and (4) are repository settings, documented for the repo owner
        let development = read("docs/development.md");
        assert!(development.contains("## Protecting the repo"));
        assert!(development.contains("Only the repo owner makes releases"));
        assert!(development.contains(r#""required_approving_review_count": 1"#));
        assert!(
            read("docs/ai_communication/README.md").contains("accepts these for the repo owner")
        );
    }
}
