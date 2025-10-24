use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Form {
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<PathBuf>,
    pub entries: Vec<FormEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormEntry {
    Auto(AutoEntry),
    Text(TextEntry),
    Rating(RatingEntry),
    Num(NumEntry),
    Confirm(ConfirmEntry),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoEntry {
    Now,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextEntry {
    pub prompt: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_message: Option<String>,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<String>,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_false")]
    pub editor: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingEntry {
    pub prompt: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_message: Option<String>,
    pub max_value: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumEntry {
    pub prompt: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_message: Option<String>,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Number of precision digits - default is 2
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmEntry {
    pub prompt: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_message: Option<String>,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_false")]
    pub default: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let data = Form {
            title: Some("Dail check-in".to_string()),
            target: None,
            entries: vec![
                FormEntry::Auto(AutoEntry::Now),
                FormEntry::Text(TextEntry {
                    prompt: "There you are:".to_string(),
                    help_message: Some("Here you go".to_string()),
                    default_value: None,
                    editor: true,
                }),
                FormEntry::Rating(RatingEntry {
                    prompt: "Rate your symptoms".to_string(),
                    help_message: None,
                    max_value: 5,
                }),
            ],
        };

        println!("Yaml:");
        println!("{}", serde_yaml::to_string(&data).unwrap());
        println!("Json:");
        println!("{}", serde_json::to_string_pretty(&data).unwrap());
        println!("Toml:");
        println!("{}", toml::ser::to_string_pretty(&data).unwrap());

        panic!();
    }
}
