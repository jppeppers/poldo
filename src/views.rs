use crate::Todo;
use crate::todo_pane::TodoPaneId;
use crate::todo::Message;

// External
use iced::{self, Element, Padding};
use iced::widget::{
  Container, Column, button, column, container, pane_grid, row, text
};
use iced::Length::Fill;

#[derive(Default)]
pub struct NavMenu {}

impl NavMenu {
  pub fn render(app: &Todo) -> Container<'_, Message> {
    let sidebar_column = Column::with_children(
      app.lists.iter().map( |l| 
        row![
          button(text(l.name.clone()))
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
  pub fn render() -> Container<'static, Message> {
    container(row![
      container(
        button("+ New Todo List")
          .on_press(Message::OpenNewListForm)
      ),
      container(
        button("Settings")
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
    let actions_menu = ActionsMenu::render();

    match app.panes {
      Some(ref panes) => {
        let grid = pane_grid(panes, |_pane, pane_state, _is_maximized| {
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

pub struct SettingsView {}

impl SettingsView {
  pub fn render(_app: &Todo) -> Element<'_, Message> {
    row([
      column([
        text("settings tabs").into()
      ]).width(200).into(),

      column([
        text("settings form").into()
      ]).width(600).into()
    ]).into()
  }
}

