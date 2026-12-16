use crate::preferences::{FontWeight, preferred_font};
use crate::Todo;
use crate::theme::{TodoTheme};
use crate::todo_pane::TodoPaneId;
use crate::todo::Message;

// External
use iced::{self, Element, Padding};
use iced::widget::{
  Container, Column, button, column, container, pane_grid, pick_list, row, text
};
use iced::Length::Fill;

#[derive(Default)]
pub struct NavMenu {}

impl NavMenu {
  pub fn render(app: &Todo) -> Container<'_, Message> {
    let sidebar_column = Column::with_children(
      app.lists.iter().map( |l| 
        row![
          button(text(l.name.clone()).font(preferred_font(app)))
            .on_press(Message::SetSelectedList(l.clone()))
            .width(Fill)
        ].into()
      )
    );

    container(sidebar_column)
      .style(container::bordered_box)
      .width(iced::Length::Fixed(250.0))
      .height(Fill)
  }
}

#[derive(Default)]
pub struct ActionsMenu {}

impl ActionsMenu {
  pub fn render(app: &Todo) -> Container<'_, Message> {
    container(row![
      container(
        button(todo_text("+ New Todo List", app))
          .on_press(Message::OpenNewListForm)
      ),
      container(
        button(todo_text("Settings", app))
          .on_press(Message::OpenSettings)
      ).padding(
        Padding {
          top: 0.0,
          right: 0.0,
          bottom: 0.0,
          left: 10.0,
        }
      )
    ])
      .style(container::bordered_box)
      .align_right(Fill)
      .padding(iced::Padding::new(10.0).right(10))
  }
}

#[derive(Default)]
pub struct ListView {}

impl ListView {
  pub fn render(app: &Todo) -> Element<'_, Message> {
    let actions_menu = ActionsMenu::render(app);

    match app.panes {
      Some(ref panes) => {
        let grid = pane_grid(panes, |_pane, pane_state, _is_maximized| {
          let view_text =
            if app.selected_list.is_some() {
              // Seems a bit complicated, probably an easier way to do this
              text(app.selected_list.clone().unwrap().name).font(
                preferred_font(app)
              )
            } else {
              todo_text("No Selected List", app)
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
        todo_text("Something went wrong...", app).into()
      }
    }
  }
}

#[derive(Default)]
pub struct NewListView {}

impl NewListView {
  pub fn render(app: &Todo) -> Element<'_, Message> {
    todo_text("You are viewing the NEW list form", app).into() 
  }
}

#[derive(PartialEq)]
pub struct SettingsView {}

impl SettingsView {
  pub fn render(app: &Todo) -> Element<'_, Message> {
    row([
      container(
        column([
          todo_text("settings tabs", app).into()
        ]).height(Fill).width(200)
      ).style(container::bordered_box).into(),

      container(
        column([
          todo_text("Theme", app).into(),
          Self::theme_list(app),

          row([
            column([
              todo_text("Font Family", app).into(),
              Self::font_list(app)
            ]).into(),

            column([
              todo_text("Font Weight", app).into(),
              Self::font_weight_list(app)
            ]).into()
          ]).into()
        ]).width(Fill).padding(10)
      ).into()

    ]).into()
  }

  fn theme_list(app: &Todo) -> Element<'static, Message> {
    let options = TodoTheme::list();

    pick_list(
      options,
      Some(app.preferences.theme),
      Message::UpdateTheme
    ).font(preferred_font(app)).width(Fill).into()
  }

  fn font_list(app: &Todo) -> Element<'_, Message> {
    let options = [
      String::from("SansSerif"),
      String::from("MonaspiceRn Nerd Font")
    ];

    pick_list(
      options,
      Some(&app.preferences.font_family), 
      Message::UpdateFontFamily
    ).font(preferred_font(app)).width(Fill).into()
  }

  fn font_weight_list(app: &Todo) -> Element<'_, Message> {
    let options = FontWeight::list();

    pick_list(
      options, 
      Some(&app.preferences.font_weight), 
      Message::UpdateFontWeight
    ).font(preferred_font(app)).width(Fill).into()
  }
}

fn todo_text<'a>(string: &'static str, app: &'a Todo) -> iced::widget::Text<'a> 
{
  text(string).font(preferred_font(app))
}
