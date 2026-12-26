//! `weft init`: look at what the project already is, and write the one file Weft needs.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use config::{CONFIG_FILE, Config, TokenLayer};
use diag::Color;
use ir::Target;

use crate::report;

/// What was found in a project, which decides what `init` writes.
#[derive(Debug, Default)]
pub struct Found {
    /// Whether an Xcode project or a Swift package is here.
    pub ios: Option<PathBuf>,
    /// Whether a Gradle build is here.
    pub android: Option<PathBuf>,
    /// Whether a `package.json` is here, and whether it names Nuxt.
    pub web: Option<PathBuf>,
    /// Whether the web project is a Nuxt one, which changes where components go.
    pub nuxt: bool,
}

impl Found {
    /// The targets a project looks like it wants.
    pub fn targets(&self) -> Vec<Target> {
        let mut out = Vec::new();
        if self.ios.is_some() {
            out.push(Target::known(Target::IOS));
        }
        if self.android.is_some() {
            out.push(Target::known(Target::ANDROID));
        }
        if self.web.is_some() {
            out.push(Target::known(Target::WEB));
        }
        // A project Weft recognises nothing in still gets all three, because that is the shape
        // the question is usually asked in.
        if out.is_empty() {
            Target::builtin()
        } else {
            out
        }
    }

    /// A line per thing found, for the report.
    pub fn lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(path) = &self.ios {
            out.push(format!("  ios      {}", path.display()));
        }
        if let Some(path) = &self.android {
            out.push(format!("  android  {}", path.display()));
        }
        if let Some(path) = &self.web {
            let what = if self.nuxt { "nuxt" } else { "vite" };
            out.push(format!("  web      {} ({what})", path.display()));
        }
        out
    }
}

/// Look for the projects Weft generates into.
pub fn look(root: &Path) -> Found {
    let mut found = Found::default();
    let candidates = |names: &[&str]| -> Option<PathBuf> {
        for name in names {
            let direct = root.join(name);
            if direct.exists() {
                return Some(PathBuf::from(name));
            }
        }
        // One level down covers the usual monorepo shape, where each app has its own directory.
        let entries = std::fs::read_dir(root).ok()?;
        let mut children: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        children.sort();
        for child in children {
            for name in names {
                if child.join(name).exists() {
                    return child
                        .join(name)
                        .strip_prefix(root)
                        .ok()
                        .map(Path::to_path_buf);
                }
            }
        }
        None
    };

    found.ios = candidates(&["Package.swift"]).or_else(|| find_xcode(root));
    found.android = candidates(&["settings.gradle.kts", "settings.gradle"]);
    found.web = candidates(&["package.json"]);
    if let Some(package) = &found.web
        && let Ok(text) = std::fs::read_to_string(root.join(package))
    {
        found.nuxt = text.contains("\"nuxt\"");
    }
    found
}

/// An Xcode project directory, which is a bundle rather than a file.
fn find_xcode(root: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(root).ok()?;
    let mut children: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    children.sort();
    children
        .into_iter()
        .find(|path| {
            path.extension()
                .is_some_and(|e| e == "xcodeproj" || e == "xcworkspace")
        })
        .and_then(|path| path.strip_prefix(root).ok().map(Path::to_path_buf))
}

/// The configuration a project of this shape wants.
pub fn configure(found: &Found, name: &str) -> Config {
    let mut config = Config {
        project: config::ProjectPaths {
            language: String::new(),
            name: name.to_owned(),
            components: vec![PathBuf::from("weft/components")],
            adapters: PathBuf::from("weft/adapters"),
            targets: found.targets(),
        },
        ..Config::default()
    };

    // Where a target's build expects generated source is the emitter's knowledge, so each one is
    // asked rather than listed here. Nuxt is the exception it states for itself: it scans its own
    // components directory, so pointing the output there is the whole integration.
    let registry = registry::build();
    let web = (!found.nuxt).then_some(found.web.as_ref()).flatten();
    let roots = [
        (Target::WEB, web),
        (Target::ANDROID, found.android.as_ref()),
        (Target::IOS, found.ios.as_ref()),
    ];
    if found.nuxt {
        config.output.place(
            Target::known(Target::WEB),
            web_root(found).join("app/components/weft"),
        );
    }
    let defaults = registry::defaults();
    for (name, build_file) in roots {
        let target = Target::known(name);
        if config.output.is_placed(&target) {
            continue;
        }
        let under = registry
            .emitter(&target)
            .map(plugin::Emitter::output_under)
            .unwrap_or_default();
        if under.is_empty() {
            continue;
        }
        // Where a build file was found, the output goes beside it. Where none was, the target's
        // own convention stands, so the written configuration says where things go either way.
        match build_file {
            Some(found) => {
                let root = found.parent().unwrap_or(Path::new("."));
                config.output.place(target, root.join(under));
            }
            None => {
                if let Some(directory) = defaults.output(name) {
                    config.output.place(target, directory.clone());
                }
            }
        }
    }

    config.design.tokens = PathBuf::from("weft/tokens.json");
    config.design.layers = vec![TokenLayer {
        file: PathBuf::from("weft/tokens.dark.json"),
        theme: ir::Theme::Dark,
        width: None,
    }];
    config
}

/// The directory a web project lives in.
fn web_root(found: &Found) -> PathBuf {
    found
        .web
        .as_ref()
        .and_then(|package| package.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

/// Run the command.
pub fn run(root: &Path, color: Color, force: bool, language: Option<&str>) -> ExitCode {
    let config_path = root.join(CONFIG_FILE);
    if config_path.exists() && !force {
        report::fail(
            &format!("{} already exists", config_path.display()),
            "run `weft init --force` to write it again, or edit the file you have",
        );
        return ExitCode::FAILURE;
    }

    let found = look(root);
    let name = root
        .canonicalize()
        .ok()
        .and_then(|path| path.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "app".to_owned());
    let config = configure(&found, &name);
    let built = registry::build();
    let written: Vec<String> = built
        .written_languages()
        .iter()
        .map(ToString::to_string)
        .collect();
    let language = match language {
        Some(name) => match name.parse::<ir::Language>() {
            Ok(language) if built.writer(&language).is_some() => language,
            Ok(language) => {
                report::fail(
                    &format!("nothing writes a starter in {language}"),
                    &format!("the languages are {}", written.join(", ")),
                );
                return ExitCode::FAILURE;
            }
            Err(error) => {
                report::fail(&error.to_string(), "name a language, such as `vue`");
                return ExitCode::FAILURE;
            }
        },
        None => ir::Language::known(ir::Language::VUE),
    };

    let mut written: Vec<PathBuf> = Vec::new();
    if let Err(error) = write(&config_path, &config.to_toml(), &mut written) {
        report::fail(&error, "check the directory is writable");
        return ExitCode::FAILURE;
    }
    for (path, text) in sample(&config, &language) {
        let full = root.join(&path);
        if full.exists() && !force {
            continue;
        }
        if let Err(error) = write(&full, &text, &mut written) {
            report::fail(&error, "check the directory is writable");
            return ExitCode::FAILURE;
        }
    }

    report::done(&format!(
        "weft {} in {}",
        crate::WEFT_VERSION,
        root.display()
    ));
    if found.lines().is_empty() {
        report::done("found no app to generate into yet, so all three targets are listed");
    } else {
        report::done("found");
        for line in found.lines() {
            report::done(&line);
        }
    }
    report::done("wrote");
    for path in &written {
        report::done(&format!("  {}", path.display()));
    }
    report::done("");
    report::done("Next: `weft check`, then `weft build`.");
    let _ = color;
    ExitCode::SUCCESS
}

/// Write one file, remembering it for the report.
fn write(path: &Path, text: &str, written: &mut Vec<PathBuf>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("{} could not be created: {error}", parent.display()))?;
    }
    std::fs::write(path, text)
        .map_err(|error| format!("{} could not be written: {error}", path.display()))?;
    written.push(path.to_path_buf());
    Ok(())
}

/// The sample a new project starts from: a token file, a dark layer, and one component.
pub fn sample(config: &Config, language: &ir::Language) -> Vec<(PathBuf, String)> {
    let component = config
        .project
        .components
        .first()
        .cloned()
        .unwrap_or_else(|| PathBuf::from("weft/components"));
    vec![
        (config.design.tokens.clone(), TOKENS.to_owned()),
        (
            config.design.layers.first().map_or_else(
                || PathBuf::from("weft/tokens.dark.json"),
                |layer| layer.file.clone(),
            ),
            DARK.to_owned(),
        ),
        (
            component.join(format!(
                "Greeting.{}",
                registry::build()
                    .writer(language)
                    .map_or("ui.vue", |writer| writer.extension())
            )),
            starter(language),
        ),
        (
            config.project.adapters.join("README.md"),
            ADAPTERS.to_owned(),
        ),
    ]
}

const TOKENS: &str = r##"{
  "$description": "The light appearance, at every width. Your reference platform's design.",
  "color": {
    "$type": "color",
    "surface": { "$value": "#ffffff", "$description": "Behind everything" },
    "ink": { "$value": "#1c1c1e", "$description": "Body text" },
    "inkMuted": { "$value": "#6c6c70" },
    "accent": { "$value": "#0a84ff" }
  },
  "space": {
    "$type": "dimension",
    "sm": { "$value": "8px" },
    "md": { "$value": "12px" },
    "lg": { "$value": "20px" }
  },
  "radius": {
    "$type": "dimension",
    "md": { "$value": "12px" }
  },
  "type": {
    "$type": "typography",
    "headline": { "$value": { "fontSize": "17px", "fontWeight": "semibold", "lineHeight": 1.3 } },
    "body": { "$value": { "fontSize": "17px", "lineHeight": 1.4 } }
  }
}
"##;

const DARK: &str = r##"{
  "$description": "The dark appearance. Only what differs from the base.",
  "color": {
    "$type": "color",
    "surface": { "$value": "#000000" },
    "ink": { "$value": "#f2f2f7" },
    "inkMuted": { "$value": "#98989f" },
    "accent": { "$value": "#0a84ff" }
  }
}
"##;

/// The starter component, in whichever language the project will author in.
///
/// It is the same component in all three, because that is the point: the file a team starts from
/// says the same thing whichever language they picked.
fn starter(language: &ir::Language) -> String {
    match language.as_str() {
        ir::Language::SWIFT => GREETING_SWIFT.to_owned(),
        ir::Language::COMPOSE => GREETING_COMPOSE.to_owned(),
        _ => GREETING.to_owned(),
    }
}

const GREETING_SWIFT: &str = r#"import SwiftUI

struct Greeting: WeftComponent {
  let name: String
  var onGreet: () -> Void = {}

  var body: some View {
    VStack(spacing: WeftSpace.md) {
      Text("Hello, \(name)")
        .weftType(WeftType.headline)
        .foregroundStyle(WeftColor.ink)
      Text("One source. Three apps. Edit this file and run `weft build`.")
        .weftType(WeftType.body)
        .foregroundStyle(WeftColor.inkMuted)
      Button(action: onGreet, label: {
        Text("Say hello")
          .weftType(WeftType.headline)
          .foregroundStyle(WeftColor.accent)
      })
        .accessibilityLabel("Say hello")
    }
      .padding(WeftSpace.lg)
      .background(WeftColor.surface)
      .frame(maxWidth: .infinity)
  }
}
"#;

const GREETING_COMPOSE: &str = r#"@Composable
fun Greeting(
    name: String,
    onGreet: () -> Unit = {},
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(WeftSpace.lg)
            .background(WeftColor.surface),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.md),
    ) {
        Text("Hello, $name", style = WeftType.headline, color = WeftColor.ink)
        Text(
            "One source. Three apps. Edit this file and run `weft build`.",
            style = WeftType.body,
            color = WeftColor.inkMuted,
        )
        Button(
            onClick = { onGreet() },
            modifier = Modifier.semantics { contentDescription = "Say hello" },
        ) {
            Text("Say hello", style = WeftType.headline, color = WeftColor.accent)
        }
    }
}
"#;

const GREETING: &str = r#"<script setup lang="ts">
const props = defineProps<{ name: string }>()
const emit = defineEmits<{ greet: [] }>()
</script>

<template>
  <VStack :spacing="space.md" :padding="space.lg" :background="color.surface" width="fill">
    <Text :type="type.headline" :foreground="color.ink">Hello, {{ name }}</Text>
    <Text :type="type.body" :foreground="color.inkMuted">
      One source. Three apps. Edit this file and run `weft build`.
    </Text>
    <Button a11y-label="Say hello" @tap="emit('greet')">
      <Text :type="type.headline" :foreground="color.accent">Say hello</Text>
    </Button>
  </VStack>
</template>
"#;

const ADAPTERS: &str = r#"# Adapters

An adapter says what a component name becomes on each target, and whether it is **brand**
(identical everywhere, driven by tokens) or **platform** (the native control).

```toml
# app.toml
[Avatar]
kind = "brand"
ios = "GossAvatar"
android = "GossAvatar"
web = "GAvatar"

[MapView]
kind = "extern"
```

Any key that is not `kind` or `doc` names a target, so a target Weft does not yet write is
adapted for the same way as one it does.
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "weft-init-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_project_with_nothing_in_it_gets_all_three_targets() {
        let found = Found::default();
        assert_eq!(found.targets().len(), 3);
        assert_eq!(found.lines(), Vec::<String>::new());
    }

    #[test]
    fn finds_each_app_at_the_root_and_one_level_down() {
        let dir = temp();
        std::fs::write(dir.join("Package.swift"), "// swift-tools-version:6.3\n").unwrap();
        std::fs::create_dir_all(dir.join("web")).unwrap();
        std::fs::write(
            dir.join("web/package.json"),
            "{\"dependencies\":{\"vue\":\"3.5\"}}",
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("android")).unwrap();
        std::fs::write(dir.join("android/settings.gradle.kts"), "").unwrap();

        let found = look(&dir);
        assert_eq!(found.ios.as_deref(), Some(Path::new("Package.swift")));
        assert_eq!(
            found.android.as_deref(),
            Some(Path::new("android/settings.gradle.kts"))
        );
        assert_eq!(found.web.as_deref(), Some(Path::new("web/package.json")));
        assert!(!found.nuxt);
        assert_eq!(found.targets().len(), 3);
    }

    #[test]
    fn a_nuxt_project_writes_where_nuxt_already_looks() {
        let dir = temp();
        std::fs::create_dir_all(dir.join("web")).unwrap();
        std::fs::write(
            dir.join("web/package.json"),
            "{\"devDependencies\":{\"nuxt\":\"^4\"}}",
        )
        .unwrap();
        let found = look(&dir);
        assert!(found.nuxt);
        let config = configure(&found, "app");
        assert_eq!(
            config.output_dir(&Target::known(Target::WEB)),
            PathBuf::from("web/app/components/weft")
        );
    }

    #[test]
    fn a_plain_vite_project_writes_under_its_own_source() {
        let dir = temp();
        std::fs::write(
            dir.join("package.json"),
            "{\"dependencies\":{\"vue\":\"3.5\"}}",
        )
        .unwrap();
        let config = configure(&look(&dir), "app");
        assert_eq!(
            config.output_dir(&Target::known(Target::WEB)),
            PathBuf::from("src/weft/generated")
        );
    }

    #[test]
    fn the_sample_is_a_component_a_token_file_and_a_dark_layer() {
        let config = configure(&Found::default(), "app");
        let files: Vec<String> = sample(&config, &ir::Language::known(ir::Language::VUE))
            .into_iter()
            .map(|(path, _)| path.display().to_string())
            .collect();
        assert!(files.contains(&"weft/tokens.json".to_owned()), "{files:?}");
        assert!(
            files.contains(&"weft/tokens.dark.json".to_owned()),
            "{files:?}"
        );
        assert!(
            files.contains(&"weft/components/Greeting.ui.vue".to_owned()),
            "{files:?}"
        );
    }

    #[test]
    fn the_written_config_round_trips() {
        let config = configure(&Found::default(), "app");
        let back: Config = toml::from_str(&config.to_toml()).unwrap();
        assert_eq!(config, back);
    }

    #[test]
    fn the_sample_component_passes_every_rule() {
        let dir = temp();
        assert_eq!(run(&dir, Color::Never, false, None), ExitCode::SUCCESS);
        let mut report = diag::Report::new();
        let loaded = crate::check::load(&dir, &mut report);
        let loaded = loaded.unwrap_or_else(|| panic!("{}", report.render(Color::Never, false)));
        assert!(
            !report.has_errors(),
            "{}",
            report.render(Color::Never, false)
        );
        assert_eq!(loaded.components.len(), 1);
        assert_eq!(loaded.components[0].name, "Greeting");
    }

    #[test]
    fn a_second_init_refuses_unless_forced() {
        let dir = temp();
        assert_eq!(run(&dir, Color::Never, false, None), ExitCode::SUCCESS);
        assert_eq!(run(&dir, Color::Never, false, None), ExitCode::FAILURE);
        assert_eq!(run(&dir, Color::Never, true, None), ExitCode::SUCCESS);
    }

    #[test]
    fn a_project_starts_in_the_language_it_asks_for() {
        for (language, file, marker) in [
            (
                "swift",
                "Greeting.ui.swift",
                "struct Greeting: WeftComponent",
            ),
            ("compose", "Greeting.ui.kt", "@Composable"),
            ("vue", "Greeting.ui.vue", "<script setup lang=\"ts\">"),
        ] {
            let dir = temp();
            assert_eq!(
                run(&dir, Color::Never, false, Some(language)),
                ExitCode::SUCCESS
            );
            let written = std::fs::read_to_string(dir.join("weft/components").join(file))
                .unwrap_or_else(|_| panic!("the {language} starter"));
            assert!(written.contains(marker), "{written}");
            // The starter has to pass every rule, whichever language it is in.
            assert_eq!(crate::check::run(&dir, Color::Never), ExitCode::SUCCESS);
        }
    }

    #[test]
    fn a_language_nothing_writes_says_which_ones_it_does() {
        let dir = temp();
        assert_eq!(
            run(&dir, Color::Never, false, Some("react")),
            ExitCode::FAILURE
        );
        assert!(!dir.join("weft.config").exists());
    }
}
