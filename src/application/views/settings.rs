use crate::Todo;
use crate::application::Message;

use iced::{self, Element};
use iced::widget::{text};

pub struct SettingsView {}

impl SettingsView {
  pub fn render(_app: &Todo) -> Element<'_, Message> {
    text("Tehe Settings").into()
  }
}
