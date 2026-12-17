use std::fs;

use crate::PREFERENCES_DIR;
use crate::views::NewListView;
use crate::list::List;
use crate::views::ListView;

use crate::preferences::{FontWeight, Preferences};
use crate::theme::TodoTheme;
use crate::todo_pane::{TodoPane, TodoPaneId};
use crate::views::SettingsView;

use iced::{self, Element, Task, Theme};
// use iced::theme::Palette;
use iced::widget::{pane_grid, text};
use iced::window::{self};

#[derive(Default)]
pub struct Todo {
  pub lists:             Vec<List>,
  pub main_window:       Option<window::Id>,
  pub new_list_window:   Option<window::Id>,
  pub panes:             Option<pane_grid::State<TodoPane>>,
  pub preferences:       Preferences,
  pub selected_list:     Option<List>,
  pub settings_window:   Option<window::Id>,
}

impl Todo {
  pub fn boot() -> (Self, Task<Message>) {
    let mut app: Todo = Self::default();

    let preferences = Preferences::read_or_create_preferences();

    let (main_window, open_main_window) = 
      Self::new_main_window(&preferences);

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
    panes.resize(split, preferences.split_ratio);

    app.preferences = preferences;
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
            let new_list_win_settings = 
              window::Settings {
                exit_on_close_request: false,
                size: iced::Size { width: 300.0, height: 150.0 },
                ..Default::default()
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
            let settings_win_settings = 
              window::Settings {
                exit_on_close_request: false,
                size: iced::Size { width: 600.0, height: 400.0 },
                min_size: Some(iced::Size { width: 400.0, height: 200.0 }),
                ..Default::default()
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
          Some(panes) => {
            panes.resize(split, ratio);
            app.preferences.split_ratio = ratio;
            Preferences::write_preferences(&app.preferences);
          }
          _ => { println!("placeholder error") }
        }

        Task::none()
      }

      Message::WindowCloseRequest(id) => {
        if let Some(settings_win_id) = app.settings_window
          && id == settings_win_id {
            let close_task = window::close::<window::Id>(
              settings_win_id
            );

            app.settings_window = None;
            return close_task.discard()
          }

        if let Some(new_list_win_id) = app.new_list_window
          && id == new_list_win_id {
            let close_task = window::close::<window::Id>(
              new_list_win_id
            );

            app.new_list_window = None;
            return close_task.discard()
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

      Message::WindowResized(win_id, size) => {
        if let Some(id) = app.main_window && id == win_id {
          let maximized_window_task = 
            window::is_maximized(win_id).map(Message::WindowMaximized);

          app.preferences.width  = size.width;
          app.preferences.height = size.height;
          Preferences::write_preferences(&app.preferences);

          Task::batch([
            maximized_window_task
          ])
        } else {
          Task::none()
        }
      }

      Message::WindowMaximized(maximized) => {
        app.preferences.maximized = maximized;
        Preferences::write_preferences(&app.preferences);

        Task::none()
      }

      Message::WindowMoved(win_id, point) => {
        if let Some(id) = app.main_window
          && id == win_id {
            app.preferences.point_x = point.x;
            app.preferences.point_y = point.y;
            Preferences::write_preferences(&app.preferences);
          }

        Task::none()
      }

      Message::UpdateTheme(theme) => {
        app.preferences.theme = theme;
        Preferences::write_preferences(&app.preferences);

        Task::none()
      }

      Message::UpdateFontFamily(font) => {
        app.preferences.font_family = font;
        Preferences::write_preferences(&app.preferences);

        Task::none()
      }

      Message::UpdateFontWeight(font_weight) => {
        app.preferences.font_weight = font_weight;
        Preferences::write_preferences(&app.preferences);

        Task::none()
      }

      Message::IncrementTextSize => {
        app.preferences.text_size += 1.0;
        Preferences::write_preferences(&app.preferences);

        Task::none()
      }

      Message::DecrementTextSize => {
        app.preferences.text_size -= 1.0;
        Preferences::write_preferences(&app.preferences);

        Task::none()
      }

      Message::WindowEmpty => { Task::none() }
    }
  }

  pub fn view(app: &Self, window_id: iced::window::Id) -> Element<'_, Message> {
    if let Some(id) = app.main_window
      && id == window_id {
        return ListView::render(app)
      }

    if let Some(id) = app.settings_window
      && id == window_id {
        return SettingsView::render(app)
      }

    if let Some(id) = app.new_list_window
      && id == window_id {
        return NewListView::render(app)
      }

    text("Something went wrong... :(").into()
  }

  pub fn subscription(&self) -> iced::Subscription<Message> {
    iced::Subscription::batch([
      window::events().map(Self::resolve_event),
    ])
  }

  pub fn resolve_event(
    (win_id, event): (window::Id, window::Event)
  ) -> Message {
    match event {
      window::Event::CloseRequested => Message::WindowCloseRequest(win_id),
      window::Event::Closed => Message::WindowCloseEvent(win_id),
      window::Event::Resized(size) => 
        Message::WindowResized(win_id, size),
      window::Event::Moved(point) => Message::WindowMoved(win_id, point),

      _ => {Message::WindowEmpty}
    }
  }

  fn new_main_window(
    preferences: &Preferences
  ) -> (window::Id, Task<window::Id>) {
    let size = iced::Size {
      width: preferences.width,
      height: preferences.height
    };

    let win_settings = window::Settings {
      size,
      maximized: preferences.maximized,
      position: window::Position::Specific(
        iced::Point{x: preferences.point_x, y: preferences.point_y}
      ),
      min_size: Some(iced::Size { width: 400.0, height: 300.0 }),
      ..Default::default()
    };

    window::open(win_settings)
  }

  pub fn theme(app: &Self, _window_id: iced::window::Id) -> Theme {
    app.preferences.theme.iced_compatible_theme()
  }

  pub fn window_title(app: &Self, window_id: window::Id) -> String {
    if let Some(id) = app.main_window
      && id == window_id {
        return String::from("Poldo")
      }

    if let Some(id) = app.settings_window
      && id == window_id {
        return String::from("Poldo - Settings")
      }

    if let Some(id) = app.new_list_window
      && id == window_id {
        return String::from("Poldo - New List")
      }

    String::from("Error: unrecognized window")
  }

  pub fn settings() -> iced::Settings {
    iced::Settings {
      default_font:      iced::Font::with_name("MonaspiceRn Nerd Font"),
      default_text_size: iced::Pixels(14.0),
      antialiasing:      false,
      vsync:             false,
      ..Default::default()
    }
  }

  pub fn persist_config_directory() {
    if let Ok(bool) = fs::exists(PREFERENCES_DIR) 
      && !bool {
        let dir_created = 
          fs::create_dir(PREFERENCES_DIR);

        match dir_created {
          Ok(_) => {}
          Err(err) => { 
            println!(
              "An error occurred while trying to create a config directory: {}",
              err
            ) 
          }
        }
      }
  }

  pub fn preferred_font(&self) -> iced::Font {
    // Hypothetically fills someones memory if someone spam changes fonts.
    // Should find a way to free this later
    let name: &'static str = self.preferences.font_family.clone().leak();

    iced::Font {
      family: iced::font::Family::Name(name),
      weight: FontWeight::iced_compatible_weight(&self),
      ..Default::default()
    }
  }

  pub fn preferred_text_size(&self) -> iced::Pixels {
    iced::Pixels(self.preferences.text_size)
  }
}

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
  WindowCloseRequest(window::Id),
  // Window closed
  WindowCloseEvent(window::Id),
  // Window resized
  WindowResized(window::Id, iced::Size),
  // Window maximized
  WindowMaximized(bool),
  // Window moved
  WindowMoved(window::Id, iced::Point),
  // Used to catch unmatched window events
  WindowEmpty,
  // Update the theme from settings
  UpdateTheme(TodoTheme),
  // Update font family from settings
  UpdateFontFamily(String),
  // Update font weight from settings
  UpdateFontWeight(FontWeight),
  // Increment text size from settings
  IncrementTextSize,
  // Decrement text size from settings
  DecrementTextSize,
}
