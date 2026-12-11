use serde::{Deserialize, Serialize};

use iced::Theme;

// If you update this list, please update the list() fn and Display 
// implementation later in this file
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum TodoTheme {
  Default(TodoThemeBrightness),
  Dracula,
  Nord,
  Solarized(TodoThemeBrightness),
  Gruvbox(TodoThemeBrightness),
  CatppuccinLatte,
  CatppuccinFrappe,
  CatppuccinMacchiato,
  CatppuccinMocha,
  TokyoNight,
  TokyoNightStorm,
  TokyoNightLight,
  KanagawaWave,
  KanagawaDragon,
  KanagawaLotus,
  Moonfly,
  Nightfly,
  Oxocarbon,
  Ferra,
}

impl std::fmt::Display for TodoTheme {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(match self {
      Self::Default(TodoThemeBrightness::Light) => "Light",
      Self::Default(TodoThemeBrightness::Dark) => "Dark",
      Self::Dracula => "Dracula",
      Self::Nord => "Nord",
      Self::Solarized(TodoThemeBrightness::Light) => "Solarized Light",
      Self::Solarized(TodoThemeBrightness::Dark) => "Solarized Dark",
      Self::Gruvbox(TodoThemeBrightness::Light) => "Gruvbox Light",
      Self::Gruvbox(TodoThemeBrightness::Dark) => "Gruvbox Dark",
      Self::CatppuccinLatte => "Catppuccin Latte",
      Self::CatppuccinFrappe => "Catppuccin Frappe",
      Self::CatppuccinMacchiato => "Catppuccin Macchiato",
      Self::CatppuccinMocha => "Catppuccin Mocha",
      Self::TokyoNight => "Tokyo Night",
      Self::TokyoNightStorm => "Tokyo Night Storm",
      Self::TokyoNightLight => "Tokyo Night Light",
      Self::KanagawaWave => "Kanagawa Wave",
      Self::KanagawaDragon => "Kanagawa Dragon",
      Self::KanagawaLotus => "Kanagawa Lotus",
      Self::Moonfly => "Moonfly",
      Self::Nightfly => "Nightfly",
      Self::Oxocarbon => "Oxocarbon",
      Self::Ferra => "Ferra",
    })

    
  }
}

impl TodoTheme {
  pub fn list() -> [TodoTheme; 22] {
    [
      Self::Default(TodoThemeBrightness::Light),
      Self::Default(TodoThemeBrightness::Dark),
      Self::Dracula,
      Self::Nord,
      Self::Solarized(TodoThemeBrightness::Light),
      Self::Solarized(TodoThemeBrightness::Dark),
      Self::Gruvbox(TodoThemeBrightness::Light),
      Self::Gruvbox(TodoThemeBrightness::Dark),
      Self::CatppuccinLatte,
      Self::CatppuccinFrappe,
      Self::CatppuccinMacchiato,
      Self::CatppuccinMocha,
      Self::TokyoNight,
      Self::TokyoNightStorm,
      Self::TokyoNightLight,
      Self::KanagawaWave,
      Self::KanagawaDragon,
      Self::KanagawaLotus,
      Self::Moonfly,
      Self::Nightfly,
      Self::Oxocarbon,
      Self::Ferra,
    ]
  }
  
  pub fn iced_compatible_theme(&self) -> Theme {
    match &self {
      Self::Default(TodoThemeBrightness::Light) => Theme::Light,
      Self::Default(TodoThemeBrightness::Dark) => Theme::Dark,
      Self::Dracula => Theme::Dracula,
      Self::Nord => Theme::Nord,
      Self::Solarized(TodoThemeBrightness::Light) => Theme::SolarizedLight,
      Self::Solarized(TodoThemeBrightness::Dark) => Theme::SolarizedDark,
      Self::Gruvbox(TodoThemeBrightness::Light) => Theme::GruvboxLight,
      Self::Gruvbox(TodoThemeBrightness::Dark) => Theme::GruvboxDark,
      Self::CatppuccinLatte => Theme::CatppuccinLatte,
      Self::CatppuccinFrappe => Theme::CatppuccinFrappe,
      Self::CatppuccinMacchiato => Theme::CatppuccinMacchiato,
      Self::CatppuccinMocha => Theme::CatppuccinMocha,
      Self::TokyoNight => Theme::TokyoNight,
      Self::TokyoNightStorm => Theme::TokyoNightStorm,
      Self::TokyoNightLight => Theme::TokyoNightLight,
      Self::KanagawaWave => Theme::KanagawaWave,
      Self::KanagawaDragon => Theme::KanagawaDragon,
      Self::KanagawaLotus => Theme::KanagawaLotus,
      Self::Moonfly => Theme::Moonfly,
      Self::Nightfly => Theme::Nightfly,
      Self::Oxocarbon => Theme::Oxocarbon,
      Self::Ferra => Theme::Ferra,
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum TodoThemeBrightness {
  Dark,
  Light
}
