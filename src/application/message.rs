use iced::widget::pane_grid;

use crate::list::List;

#[derive(Clone)]
pub enum Message {
  // Open the "New List" form
  OpenNewListForm,
  // Set selected list
  SetSelectedList(List),
  // Open settings modal
  OpenSettings,
  // Close settings modal
  CloseSettings,
  // Resizing the sidebar/main navigation panes
  PaneResized(pane_grid::ResizeEvent),
  // Window close requested
  WindowCloseRequest(iced::window::Id),
  // Window closed
  WindowCloseEvent(iced::window::Id),
}
