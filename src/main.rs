mod application;
mod list;
mod todo;

use iced;

use todo::Todo;

fn main() -> iced::Result {
  iced::daemon(
    Todo::boot,
    Todo::update,
    Todo::view,
  )
  .subscription(Todo::subscription)
  .title(Todo::window_title)
  .antialiasing(false)
  .theme(Todo::theme)
  .run()
}
