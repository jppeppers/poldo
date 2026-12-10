use std::fs;

use serde::{Deserialize, Serialize};

use crate::Todo;

#[derive(Debug, Deserialize, Serialize)]
pub struct Preferences {
  // Font preferences
  pub font_family: String,
  pub font_weight: FontWeight,
  pub text_size:   f32,

  // Implicate window preferences
  pub fullscreen: bool,
  pub width: f32,
  pub height: f32,
  pub split_ratio: f32,
}

impl Preferences {
  pub fn read_or_create_preferences() -> Self {
    let path = Self::preferences_path();

    if let Ok(bool) = fs::exists(&path)
      && bool {
        if let Ok(preference_string) = fs::read_to_string(&path) {
          if let Ok(obj) = 
            serde_json::from_str::<Self>(&preference_string) {
              return obj
          }
        }
      }

    let preferences = Preferences::default();
    
    Self::write_preferences(&preferences);

    preferences
  }

  pub fn write_preferences(preferences: &Preferences) {
    Todo::persist_config_directory();
    let path = Self::preferences_path();

    let _ = fs::write(
      &path, 
      serde_json::to_string(preferences).unwrap()
    );
  }

  pub fn preferences_path() -> String {
    String::from("./.poldo/preferences.json")
  }
}

impl Default for Preferences {
  fn default() -> Self {
    Self {
      // Font preferences
      font_family: String::from("SansSerif"),
      font_weight: FontWeight::Medium,
      text_size:   14.0,

      // Implicate window preferences
      fullscreen:  false,
      width:       800.0,
      height:      800.0,
      split_ratio: 0.25,
    }
  }
}

#[derive(Debug, Deserialize, Serialize)]
pub enum FontWeight {
  Light,
  Medium,
  Bold
}
