use crate::list::views::list_views::NewListView;
use crate::list::{List, views::ListView};
use crate::application::{
  Message, TodoPane, TodoPaneId, views::SettingsView
};

use iced::{self, Element, Task, Theme};
// use iced::theme::Palette;
use iced::widget::{pane_grid, text};
use iced::window::{self};

pub struct Todo {
  pub panes:           Option<pane_grid::State<TodoPane>>,
  pub main_window:     Option<window::Id>,
  pub settings_window: Option<window::Id>,
  pub new_list_window: Option<window::Id>,
  pub selected_list:   Option<List>,
  pub lists:           Vec<List>,
}

impl Todo {
  pub fn boot() -> (Self, Task<Message>) {
    let mut app: Todo = Self::default();

    let (main_window, open_main_window) = Self::new_main_window();

    // Create pane grid for displaying content, starting with the main content
    let (mut panes, init_pane) = pane_grid::State::new(
      TodoPane::new(TodoPaneId::MainContent)
    );

    // Split the sidebar pane off from the main content
    let (second_pane, split) = panes.split(
      pane_grid::Axis::Vertical,
      init_pane,
      TodoPane::new(TodoPaneId::Sidebar)
    ).unwrap();

    // Swap panes so the sidebar is displayed on the left
    panes.swap(init_pane, second_pane);
    panes.resize(split, 0.25);

    app.main_window = Some(main_window);
    app.panes =       Some(panes);
    app.lists =       vec![
      List::new(0, "List 1"),
      List::new(1, "List 2"),
      List::new(2, "List 3"),
    ];
    
    (app, open_main_window.discard())
  }

  pub fn update(app: &mut Self, message: Message) -> Task<Message> {
    match message {
      Message::OpenNewListForm => {
        match app.new_list_window {
          Some(id) => { 
            let focus_task = window::gain_focus::<window::Id>(id);
            focus_task.discard()
          }

          None => {
            let mut new_list_win_settings = 
              window::Settings::default();

            new_list_win_settings.exit_on_close_request = false;
            new_list_win_settings.size = iced::Size { 
              width: 300.0, height: 150.0
            };

            let (new_list_window_id, open_new_list_window) =
              window::open(new_list_win_settings);

            app.new_list_window = Some(new_list_window_id);

            open_new_list_window.discard()
          }
        }
      }

      Message::SetSelectedList(list) => {
        app.selected_list = Some(list);
        Task::none()
      }

      Message::OpenSettings => {
        match app.settings_window {
          Some(id) => { 
            let focus_task = window::gain_focus::<window::Id>(id);
            focus_task.discard()
          }

          None => {
            let mut settings_win_settings = 
              window::Settings::default();

            settings_win_settings.exit_on_close_request = false;
            settings_win_settings.size = iced::Size { 
              width: 300.0, height: 150.0 
            };

            let (settings_window_id, open_settings_window) =
              window::open(settings_win_settings);

            app.settings_window = Some(settings_window_id);

            open_settings_window.discard()
          }
        }
      }

      Message::PaneResized(pane_grid::ResizeEvent { split, ratio }) => {
        match app.panes.as_mut() {
          Some(panes) => { panes.resize(split, ratio) }
          _ => { println!("placeholder error") }
        }

        Task::none()
      }

      Message::WindowCloseRequest(id) => {
        match app.settings_window {
          Some(settings_win_id) => {
            if id == settings_win_id {
              let close_task = window::close::<window::Id>(
                settings_win_id
              );

              app.settings_window = None;

              return close_task.discard()
            }
          }

          _ => {}
        }

        match app.new_list_window {
          Some(new_list_win_id) => {
            if id == new_list_win_id {
              let close_task = window::close::<window::Id>(
                new_list_win_id
              );

              app.new_list_window = None;

              return close_task.discard()
            }
          }

          _ => {}
        }

        Task::none()
      }

      Message::WindowCloseEvent(id) => {
        if id == app.main_window.unwrap() {
          Task::batch([
            window::close::<Message>(id),
            iced::exit()
          ])
        } else {
          window::close::<Message>(id)
        }
      }
    }
  }

  pub fn view(app: &Self, window_id: iced::window::Id) -> Element<'_, Message> {
    match app.main_window {
      Some(id) => {
        if id == window_id {
          return ListView::render(app)
        }
      }

      _ => {}
    }

    match app.settings_window {
      Some(id) => {
        if id == window_id {
          return SettingsView::render(app)
        }
      }

      _ => {}
    }

    match app.new_list_window {
      Some(id) => {
        if id == window_id {
          return NewListView::render(app)
        }
      }

      _ => {}
    }

    text("Something went wrong... :(").into()
  }

  pub fn subscription(&self) -> iced::Subscription<Message> {
    iced::Subscription::batch([
      window::close_requests().map(
        |id| Message::WindowCloseRequest(id)
      ),

      window::close_events().map(
        |id| Message::WindowCloseEvent(id)
      )
    ])
  }

  fn new_main_window() -> (window::Id, Task<window::Id>) {
    let win_settings = window::Settings::default();

    window::open(win_settings)
  }

  pub fn theme(&self, _window_id: iced::window::Id) -> Theme {
    Theme::GruvboxDark
    // Theme::custom("Panda", Self::panda_palette())
  }

  // pub fn panda_palette() -> Palette {
  //   Palette {
  //     background: color!(0x242526),
  //     text:       color!(0xE6E6E6),
  //     primary:    color!(0x45A9F9),
  //     success:    color!(0x19F9D8),
  //     warning:    color!(0xFFB86C),
  //     danger:     color!(0xFF2C6D),
  //   }
  // }

  pub fn window_title(app: &Self, window_id: window::Id) -> String {
    match app.main_window {
      Some(id) => {
        if id == window_id {
          return String::from("Poldo")
        }
      }

      _ => {}
    }

    match app.settings_window {
      Some(id) => {
        if id == window_id {
          return String::from("Poldo - Settings")
        }
      }

      _ => {}
    }

    match app.new_list_window {
      Some(id) => {
        if id == window_id {
          return String::from("Poldo - New List")
        }
      }

      _ => {}
    }

    String::from("Error: unrecognized window")
  }

  pub fn settings() -> iced::Settings {
    let mut settings = iced::Settings::default();

    settings.default_font = iced::Font::with_name("MonaspiceRn Nerd Font");
    settings.default_text_size = iced::Pixels(14.0);
    settings.antialiasing = false;
    settings.vsync = false;

    settings
  }
}

impl Default for Todo {
  fn default() -> Todo {
    Todo {
      panes:           None,
      main_window:     None,
      settings_window: None,
      new_list_window: None,
      selected_list:   None,
      lists:           vec![],
    }
  }
}
