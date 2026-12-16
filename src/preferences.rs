use std::fs;
use std::ops::Deref;

use serde::{Deserialize, Serialize};

use crate::Todo;
use crate::theme::{TodoTheme, TodoThemeBrightness};

#[derive(Debug, Deserialize, Serialize)]
pub struct Preferences {
  // Font preferences
  pub font_family: String, 
  pub font_weight: FontWeight,
  pub text_size:   f32,
  pub theme:       TodoTheme,

  // Implicate window preferences
  pub maximized: bool,
  pub width: f32,
  pub height: f32,
  pub split_ratio: f32,
  pub point_x: f32,
  pub point_y: f32,
}

impl Preferences {
  pub fn read_or_create_preferences() -> Self {
    let path = Self::preferences_path();

    if let Ok(bool) = fs::exists(&path)
      && bool 
      && let Ok(preference_string) = fs::read_to_string(&path)
      && let Ok(obj) =
        serde_json::from_str::<Self>(&preference_string) {
          obj
        } else {
          let preferences: Preferences = Preferences::default();
          
          Self::write_preferences(&preferences);

          preferences
        }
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
      theme:       TodoTheme::Default(TodoThemeBrightness::Dark),

      // Implicate window preferences
      maximized:   false,
      width:       800.0,
      height:      600.0,
      split_ratio: 0.25,
      point_x:     200.0,
      point_y:     200.0,
    }
  }
}

pub fn preferred_font(app: &Todo) -> iced::Font {
  // Hypothetically fills someones memory if someone spam changes fonts.
  // Should find a way to free this later
  let name: &'static str = app.preferences.font_family.clone().leak();

  iced::Font {
    family: iced::font::Family::Name(name),
    weight: FontWeight::iced_compatible_weight(app),
    ..Default::default()
  }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub enum FontWeight {
  Light,
  Medium,
  Bold
}

impl std::fmt::Display for FontWeight {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(match self {
      Self::Light  => "Light",
      Self::Medium => "Medium",
      Self::Bold   => "Bold",
    })
  }
}

impl FontWeight {
  pub fn list() -> [Self; 3] {
    [
      Self::Light,
      Self::Medium,
      Self::Bold
    ]
  }

  fn iced_compatible_weight(app: &Todo) -> iced::font::Weight {
    match app.preferences.font_weight {
      Self::Light => iced::font::Weight::Light,
      Self::Medium => iced::font::Weight::Medium,
      Self::Bold => iced::font::Weight::Bold
    }
  }
}
