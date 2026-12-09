pub struct Preferences {
  // Font preferences
  font_family: &str,
  font_weight: FontWeight,

  // Implicate window preferences
  fullscreen: bool,
  width: f32,
  height: f32,
  split_ratio: f32,
}

pub enum FontWeight {
  Light,
  Medium,
  Bold
}
