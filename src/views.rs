use crate::preferences::{FontWeight};
use crate::Todo;
use crate::theme::{TodoTheme};
use crate::todo_pane::TodoPaneId;
use crate::todo::Message;

// External
use iced::{self, Element, Padding};
use iced::widget::{
  Container, Column, button, column, container, pane_grid, pick_list, row, text,
  text_input
};
use iced::Length::Fill;

#[derive(Default)]
pub struct NavMenu {}

impl NavMenu {
  pub fn render(app: &Todo) -> Container<'_, Message> {
    let sidebar_column = Column::with_children(
      app.lists.iter().map( |l| 
        row![
          button(todo_text(&l.name, app))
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
            if app.selected_list.is_some() 
              && let Some(l) = &app.selected_list{
                todo_text(&l.name, app)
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
      // If we add more settings later and need to break them out, use the
      // below bit of code to host the settings tabs. As it is, we don't have
      // a large enough amount of settings to warrant breaking them up into
      // categories
      // 
      // container(
      //   column([
      //     todo_text("settings tabs", app).into()
      //   ]).height(Fill).width(200)
      // ).style(container::bordered_box).into(),

      container(
        column([
          // "Theme" field
          column([
            todo_text("Theme", app).into(),
            Self::theme_list(app),
          ]).padding(field_padding()).into(),

          // "Font Family" and "Font Weight" fields
          row([
            column([
              todo_text("Font Family", app).into(),
              Self::font_list(app)
            ]).padding(field_padding()).into(),

            column([
              todo_text("Font Weight", app).into(),
              Self::font_weight_list(app)
            ]).padding(field_padding()).into(),

            column([
              todo_text("Font Size", app).into(),

              row([
                text_input(
                  "Please Enter a Font Size...", 
                  &app.preferences.text_size.to_string()
                )
                .font(app.preferred_font())
                .size(app.preferred_text_size())
                .width(Fill)
                .into(),

                container(
                  button(
                    todo_text("+", app)
                  ).on_press(Message::IncrementTextSize)
                ).padding([0, 10]).into(),

                button(
                  todo_text("-", app)
                ).on_press(Message::DecrementTextSize).into(),
              ]).into()
            ]).padding(field_padding()).into()
          ]).into()
        ]).width(Fill)
      ).into()

    ]).into()
  }

  fn theme_list(app: &Todo) -> Element<'_, Message> {
    let options = TodoTheme::list();

    todo_pick_list(
      options,
      Some(app.preferences.theme),
      Message::UpdateTheme,
      app
    ).into()
  }

  fn font_list(app: &Todo) -> Element<'_, Message> {
    let options = [
      String::from("SansSerif"),
      String::from("MonaspiceRn Nerd Font")
    ];

    todo_pick_list(
      options,
      Some(&app.preferences.font_family), 
      Message::UpdateFontFamily,
      app
    ).into()
  }

  fn font_weight_list(app: &Todo) -> Element<'_, Message> {
    let options = FontWeight::list();

    todo_pick_list(
      options, 
      Some(&app.preferences.font_weight), 
      Message::UpdateFontWeight,
      app
    ).into()
  }
}

fn todo_text<'a>(string: &'a str, app: &'a Todo) -> iced::widget::Text<'a> 
{
  text(string).font(app.preferred_font()).size(app.preferred_text_size())
}

fn todo_pick_list<
  'b, 'a, 
  T: std::clone::Clone + std::fmt::Display + std::cmp::PartialEq + 'b, 
  L: std::borrow::Borrow<[T]>, 
  V: std::borrow::Borrow<T>
>(
  options: L,
  selected: Option<V>,
  on_selected: impl Fn(T) -> Message + 'a + 'b,
  app: &'b Todo,
) -> iced::widget::PickList<'b, T, L, V, Message> {
  pick_list (
    options,
    selected,
    on_selected
  ).width(Fill).font(app.preferred_font()).text_size(app.preferred_text_size())
}

fn field_padding() -> iced::Padding {
  iced::Padding::from(10)
}
