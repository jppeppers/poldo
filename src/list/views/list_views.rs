// Application
use crate::Todo;

// Messages
use crate::application::{Message, TodoPaneId};

// Views
use crate::application::views::{ActionsMenu, NavMenu};

// External
use iced::widget::{Column, column, container, pane_grid, row, text};
use iced::{Element, Length::Fill};

#[derive(Default)]
pub struct ListView {}

impl ListView {
  pub fn render(app: &Todo) -> Element<'_, Message> {
    let actions_menu = ActionsMenu::render();

    match app.panes {
      Some(ref panes) => {
        let grid = pane_grid(&panes, |_pane, pane_state, _is_maximized| {
          let view_text =
            if app.selected_list.is_some() {
              text(app.selected_list.clone().unwrap().name.clone())
            } else {
              text("No Selected List")
            };

          let view: Column<'_, Message> = column![view_text];
          
          pane_grid::Content::new(match pane_state.id {
            TodoPaneId::Sidebar => NavMenu::render(app),
            TodoPaneId::MainContent => {
              container( view)
            }
          })
        }).on_resize(10, Message::PaneResized);

        column![
          actions_menu,
          grid
        ].into()
      }

      _ => {
        text("Something went wrong...").into()
      }
    }
  }
}

#[derive(Default)]
pub struct NewListView {}

impl NewListView {
  pub fn render(_app: &Todo) -> Element<'_, Message> {
    text("You are viewing the NEW list form").into() 
  }
}
