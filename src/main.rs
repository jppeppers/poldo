mod application;
mod list;

use list::{List, views::ListView};
use application::{
  Message, TodoPane, TodoPaneId, views::View, views::SettingsView
};

use iced::{self, color, Element, Theme};
use iced::theme::Palette;
use iced::widget::pane_grid;

fn main() -> iced::Result {
  iced::application(
    Todo::new,
    Todo::update,
    Todo::view,
  ).antialiasing(false).theme(Todo::theme).run()
}

pub struct Todo {
  pub panes: pane_grid::State<TodoPane>,
  pub selected_list: Option<List>,
  pub lists: Vec<List>,
  pub view: View,
}

impl Todo {
  pub fn new() -> Self {
    let (mut panes, init_pane) = pane_grid::State::new(
      TodoPane::new(TodoPaneId::MainContent)
    );

    let (second_pane, _split) = panes.split(
      pane_grid::Axis::Vertical,
      init_pane,
      TodoPane::new(TodoPaneId::Sidebar)
    ).unwrap();

    panes.swap(init_pane, second_pane);
    
    Self {
      panes: panes,
      selected_list: None,
      lists: vec![
        List::new(0, "List 1"),
        List::new(1, "List 2"),
        List::new(2, "List 3"),
      ],
      view: View::List,
    }
  }

  pub fn update(&mut self, message: Message) {
    match message {
      Message::OpenNewListForm => {
        println!("Open New Form!")
      }
      Message::SetSelectedList(list) => {
        self.view = View::List;
        self.selected_list = Some(list)
      }
      Message::OpenSettings => {
        self.view = View::Settings
      }
      Message::CloseSettings => {
        self.view = View::List;
      }
      Message::PaneResized(pane_grid::ResizeEvent { split, ratio }) => {
        self.panes.resize(split, ratio)
      }
    }
  }

  pub fn view(&self) -> Element<'_, Message> {
    match self.view {
      View::List => {
        ListView::render(self)
      }
      View::NewList => {
        println!("New List Form!");
        ListView::render(self)
      }
      View::Settings => {
        SettingsView::render(self)
      }
    }
  }

  pub fn theme(&self) -> Theme {
    Theme::GruvboxDark
    // Theme::custom("Panda", Self::panda_palette())
  }

  pub fn panda_palette() -> Palette {
    Palette {
      background: color!(0x242526),
      text:       color!(0xE6E6E6),
      primary:    color!(0x45A9F9),
      success:    color!(0x19F9D8),
      warning:    color!(0xFFB86C),
      danger:     color!(0xFF2C6D),
    }
  }
}
