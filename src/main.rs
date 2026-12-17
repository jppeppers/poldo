mod item;
mod list;
mod preferences;
mod theme;
mod todo_pane;
mod todo;
mod views;

use todo::Todo;

static PREFERENCES_DIR:&'static str = "./.poldo/";
static PREFERENCES_FILE:&'static str = "./.poldo/preferences.json";

fn main() -> iced::Result {
  iced::daemon(
    Todo::boot,
    Todo::update,
    Todo::view,
  )
  .settings(Todo::settings())
  .subscription(Todo::subscription)
  .theme(Todo::theme)
  .title(Todo::window_title)
  .run()
}
