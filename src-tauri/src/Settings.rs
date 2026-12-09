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
    /// Question categories the test may use (grammar, vocabulary, conjugation, comprehension, culture).
    #[serde(default)]
    pub categories: Vec<String>,
    /// Single category written by older versions; folded into `categories` when loaded.
    #[serde(default, skip_serializing)]
    pub category: Option<String>,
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

/// Every selectable question category, in display order.
pub const Category_Identifiers: [&str; 5] = [
    "grammar",
    "vocabulary",
    "conjugation",
    "comprehension",
    "culture",
];

fn Default_Categories() -> Vec<String> {
    Category_Identifiers
        .iter()
        .map(|Category| Category.to_string())
        .collect()
}

/// Maps a category identifier (including the old French ones) to its canonical id.
fn Canonical_Category(Value: &str) -> Option<&'static str> {
    match Value.trim().to_lowercase().as_str() {
        "grammar" | "grammaire" => Some("grammar"),
        "vocabulary" | "vocabulaire" | "lexique" => Some("vocabulary"),
        "conjugation" | "conjugaison" => Some("conjugation"),
        "comprehension" | "compréhension" | "reading" | "lecture" => Some("comprehension"),
        "culture" | "culture generale" | "general knowledge" | "civilisation" => Some("culture"),
        _ => None,
    }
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
            categories: Default_Categories(),
            category: None,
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

        // Older versions stored a single category, sometimes with the v0.1 French ids;
        // "mixed" is no longer a category, so it means every category.
        let mut Chosen: Vec<String> = Vec::new();
        let mut Every_Category = false;
        let Stored = if self.categories.is_empty() {
            self.category.iter().cloned().collect()
        } else {
            self.categories.clone()
        };
        for Value in &Stored {
            let Trimmed = Value.trim().to_lowercase();
            if Trimmed == "mixed" || Trimmed == "mixte" || Trimmed.is_empty() {
                Every_Category = true;
            } else if let Some(Category) = Canonical_Category(Value) {
                if !Chosen.iter().any(|Entry| Entry.as_str() == Category) {
                    Chosen.push(Category.to_string());
                }
            }
        }
        self.categories = if Every_Category || Chosen.is_empty() {
            Default_Categories()
        } else {
            Chosen
        };
        self.category = None;
    }
}

fn File_Path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(Config_Dir(app)?.join("Settings.yaml"))
}

/// Settings file written by the previous application, before the Lingua rename.
fn Legacy_File_Path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .config_dir()
        .map_err(|e| format!("Config folder not found: {e}"))?
        .join("dev.enkrypt.tcfquestions")
        .join("settings.json"))
}

fn Read_String_Map(
    Object: &serde_json::Map<String, serde_json::Value>,
    Name: &str,
) -> HashMap<String, String> {
    Object
        .get(Name)
        .and_then(|Value| Value.as_object())
        .map(|Map| {
            Map.iter()
                .filter_map(|(Key, Value)| {
                    Value
                        .as_str()
                        .filter(|Text| !Text.is_empty())
                        .map(|Text| (Key.clone(), Text.to_string()))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Converts the previous JSON settings, keeping the stored keys and model choices.
fn Legacy_Settings(Text: &str) -> Option<Settings> {
    let Value: serde_json::Value = serde_json::from_str(Text).ok()?;
    let Object = Value.as_object()?;
    let Text_Field = |Name: &str| {
        Object
            .get(Name)
            .and_then(|Value| Value.as_str())
            .filter(|Value| !Value.is_empty())
            .map(str::to_string)
    };

    let mut Settings_Value = Settings::default();
    if let Some(Value) = Text_Field("uiLang") {
        Settings_Value.user_interface_language = Value;
    }
    if let Some(Value) = Text_Field("language") {
        Settings_Value.language = Value;
    }
    if let Some(Value) = Text_Field("languageName") {
        Settings_Value.language_name = Value;
    }
    if let Some(Value) = Text_Field("provider") {
        Settings_Value.provider = Value;
    }
    Settings_Value.keys = Read_String_Map(Object, "keys");
    Settings_Value.base_uniform_resource_locators = Read_String_Map(Object, "baseUrls");
    Settings_Value.models = Read_String_Map(Object, "models");

    // The oldest format kept a single key for the selected provider.
    if let Some(Value) = Text_Field("apiKey") {
        Settings_Value
            .keys
            .entry(Settings_Value.provider.clone())
            .or_insert(Value);
    }

    if let Some(Value) = Object.get("count").and_then(|Value| Value.as_u64()) {
        Settings_Value.count = Value as u32;
    }
    // Older files keep one category; newer ones keep a list.
    Settings_Value.categories = Object
        .get("categories")
        .and_then(|Value| Value.as_array())
        .map(|Values| {
            Values
                .iter()
                .filter_map(|Value| Value.as_str())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if let Some(Value) = Text_Field("category") {
        Settings_Value.category = Some(Value);
    }
    if let Some(Value) = Text_Field("level") {
        Settings_Value.level = Value;
    }
    if let Some(Value) = Object.get("timed").and_then(|Value| Value.as_bool()) {
        Settings_Value.timed = Value;
    }
    if let Some(Value) = Object.get("minutes").and_then(|Value| Value.as_u64()) {
        Settings_Value.minutes = Value as u32;
    }
    if let Some(Value) = Object.get("passageLines").and_then(|Value| Value.as_u64()) {
        Settings_Value.passage_lines = Value as u32;
    }
    if let Some(Value) = Text_Field("style") {
        Settings_Value.style = Value;
    }
    if let Some(Value) = Object.get("useNotes").and_then(|Value| Value.as_bool()) {
        Settings_Value.use_notes = Value;
    }
    if let Some(Value) = Text_Field("notes") {
        Settings_Value.notes = Value;
    }

    Settings_Value.migrate_legacy();
    Some(Settings_Value)
}

fn Config_Dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map_err(|e| format!("Config folder not found: {e}"))
}

/// Reads the settings, importing the previous settings file once if needed.
pub fn Load(app: &tauri::AppHandle) -> Settings {
    if let Some(Text) = File_Path(app)
        .ok()
        .and_then(|Path| std::fs::read_to_string(Path).ok())
    {
        if let Ok(mut Settings_Value) = serde_yaml::from_str::<Settings>(&Text) {
            Settings_Value.migrate_legacy();
            return Settings_Value;
        }
    }

    if let Some(Text) = Legacy_File_Path(app)
        .ok()
        .and_then(|Path| std::fs::read_to_string(Path).ok())
    {
        if let Some(Settings_Value) = Legacy_Settings(&Text) {
            // Persist the converted file so the old path is only read once.
            let _ = Save(app, &Settings_Value);
            return Settings_Value;
        }
    }

    Settings::default()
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
        assert_eq!(s.categories.len(), 5);
        assert!(s.categories.contains(&"grammar".to_string()));
        assert_eq!(s.category, None);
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
    fn Legacy_Settings_Keep_Keys_Models_And_Language() {
        let Text = r#"{
            "uiLang": "fr",
            "language": "ja",
            "languageName": "Japanese",
            "provider": "openai",
            "keys": { "gemini": "gemini-token" },
            "baseUrls": { "openai": "https://example.test" },
            "models": { "openai": "gpt-4o" },
            "apiKey": "single-token",
            "category": "grammaire",
            "style": "classic"
        }"#;

        let Settings_Value = Legacy_Settings(Text).expect("legacy settings parse");
        assert_eq!(Settings_Value.user_interface_language, "fr");
        assert_eq!(Settings_Value.language, "ja");
        assert_eq!(Settings_Value.language_name, "Japanese");
        assert_eq!(Settings_Value.categories, vec!["grammar".to_string()]);
        assert_eq!(Settings_Value.style, "classic");
        assert_eq!(
            Settings_Value.keys.get("gemini").map(String::as_str),
            Some("gemini-token")
        );
        assert_eq!(
            Settings_Value.keys.get("openai").map(String::as_str),
            Some("single-token")
        );
        assert_eq!(
            Settings_Value.models.get("openai").map(String::as_str),
            Some("gpt-4o")
        );
        assert_eq!(
            Settings_Value
                .base_uniform_resource_locators
                .get("openai")
                .map(String::as_str),
            Some("https://example.test")
        );
    }

    #[test]
    fn Legacy_Mixed_And_Lists_Are_Converted() {
        // "mixed" meant every category; it is no longer a stored id.
        let Text = r#"{ "category": "mixte" }"#;
        let Settings_Value = Legacy_Settings(Text).expect("legacy settings parse");
        assert_eq!(Settings_Value.categories.len(), 5);

        // A list is folded into canonical ids, without duplicates.
        let Text = r#"{ "categories": ["grammaire", "vocabulary", "grammar"] }"#;
        let Settings_Value = Legacy_Settings(Text).expect("list settings parse");
        assert_eq!(
            Settings_Value.categories,
            vec!["grammar".to_string(), "vocabulary".to_string()]
        );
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
        assert_eq!(back.categories, s.categories);
        // The old single-category key is not written back.
        assert!(!yaml.contains("category:"));
    }
}
