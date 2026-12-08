use iced::widget::pane_grid;

use crate::list::List;

#[derive(Clone)]
pub enum Message {
  // Open the new list form window
  OpenNewListForm,
  // Set selected list
  SetSelectedList(List),
  // Open settings window
  OpenSettings,
  // Resizing the sidebar/main navigation panes
  PaneResized(pane_grid::ResizeEvent),
  // Window close requested
  WindowCloseRequest(iced::window::Id),
  // Window closed
  WindowCloseEvent(iced::window::Id),
}
