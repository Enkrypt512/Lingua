use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tauri::Manager;

/// Persisted app settings (Settings.yaml); application programming interface keys only go to the selected provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Interface language code (`en`, `fr`, `de`); missing strings fall back to English.
    pub user_interface_language: String,
    /// Test language code, e.g. `en`, `fr`, `de` (see `src/Languages.ts`).
    pub language: String,
    /// English name of the test language, e.g. `French`.
    pub language_name: String,
    /// Selected provider id: `gemini` | `openai` | `anthropic` | `ollama`.
    pub provider: String,
    /// Provider id → application programming interface key.
    pub keys: HashMap<String, String>,
    /// Provider id → custom endpoint (empty = provider default).
    pub base_uniform_resource_locators: HashMap<String, String>,
    /// Provider id → model id.
    pub models: HashMap<String, String>,
    pub count: u32,
    pub category: String,
    pub level: String,
    pub timed: bool,
    pub minutes: u32,
    /// Length of the reading-comprehension passages, in lines (1-100).
    pub passage_lines: u32,
    /// Item style: `exercises` for fresh document-based items, `classic` for the generic bank.
    #[serde(default = "Default_Style")]
    pub style: String,
    /// When true, questions come from `notes` instead of the category selection.
    #[serde(default)]
    pub use_notes: bool,
    /// Student notes (word lists, translations, lesson notes) the questions are based on.
    #[serde(default)]
    pub notes: String,
}

fn Default_Style() -> String {
    "exercises".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            user_interface_language: "en".to_string(),
            language: "en".to_string(),
            language_name: "English".to_string(),
            provider: "gemini".to_string(),
            keys: HashMap::new(),
            base_uniform_resource_locators: HashMap::new(),
            models: HashMap::new(),
            count: 20,
            category: "mixed".to_string(),
            level: "tous".to_string(),
            timed: false,
            minutes: 0,
            passage_lines: 3,
            style: Default_Style(),
            use_notes: false,
            notes: String::new(),
        }
    }
}

impl Settings {
    /// Normalises values written by older versions of the application.
    fn migrate_legacy(&mut self) {
        if self.style != "classic" && self.style != "exercises" {
            self.style = Default_Style();
        }

        // v0.1 category ids were French words.
        self.category = match self.category.as_str() {
            "mixte" | "" => "mixed".to_string(),
            "grammaire" => "grammar".to_string(),
            "vocabulaire" => "vocabulary".to_string(),
            "conjugaison" => "conjugation".to_string(),
            other => other.to_string(),
        };
    }
}

fn File_Path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(Config_Dir(app)?.join("Settings.yaml"))
}

fn Config_Dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map_err(|e| format!("Config folder not found: {e}"))
}

/// Reads the settings, falling back to defaults when the file is missing or invalid.
pub fn Load(app: &tauri::AppHandle) -> Settings {
    let mut s: Settings = File_Path(app)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_yaml::from_str(&s).ok())
        .unwrap_or_default();
    s.migrate_legacy();
    s
}

pub fn Save(app: &tauri::AppHandle, Settings: &Settings) -> Result<(), String> {
    let path = File_Path(app)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create the config folder: {e}"))?;
    }
    let mut value = Settings.clone();
    value.migrate_legacy();
    let yaml = serde_yaml::to_string(&value)
        .map_err(|e| format!("Could not serialise the settings: {e}"))?;
    std::fs::write(&path, yaml).map_err(|e| format!("Could not write the settings file: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod Tests {
    use super::*;

    #[test]
    fn Defaults_Are_Sane() {
        let s = Settings::default();
        assert_eq!(s.user_interface_language, "en");
        assert_eq!(s.language, "en");
        assert_eq!(s.language_name, "English");
        assert_eq!(s.provider, "gemini");
        assert_eq!(s.count, 20);
        assert_eq!(s.category, "mixed");
        assert_eq!(s.level, "tous");
        assert_eq!(s.passage_lines, 3);
        assert_eq!(s.style, "exercises");
    }

    #[test]
    fn Missing_Fields_Fall_Back_To_Defaults() {
        let s: Settings = serde_yaml::from_str("{}").expect("empty settings parse");
        assert_eq!(s.provider, "gemini");
        assert!(s.keys.is_empty());
    }

    #[test]
    fn YAML_Round_Trip_Keeps_Multiline_Notes() {
        let mut s = Settings::default();
        s.language = "ja".into();
        s.language_name = "Japanese".into();
        s.keys.insert("openai".into(), "sk-test: value".into());
        s.notes = "one = un\ntwo = deux\n".into();

        let yaml = serde_yaml::to_string(&s).expect("settings serialise");
        assert!(yaml.contains("notes:"));
        assert!(yaml.lines().count() > 5);
        let back: Settings = serde_yaml::from_str(&yaml).expect("settings parse");
        assert_eq!(back.language, "ja");
        assert_eq!(
            back.keys.get("openai").map(String::as_str),
            Some("sk-test: value")
        );
        assert_eq!(back.notes, s.notes);
        assert_eq!(back.style, "exercises");
    }
}
