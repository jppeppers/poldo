pub struct TodoPane {
  pub id: TodoPaneId
}

impl TodoPane {
  pub fn new(id: TodoPaneId) -> Self {
    Self {
      id
    }
  }
}

#[derive(Default)]
pub enum TodoPaneId {
  Sidebar,
  #[default]
  MainContent
}