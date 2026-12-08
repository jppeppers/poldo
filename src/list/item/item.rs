#[derive(Clone, Default, Debug)]
pub struct Item {
  id: usize,
  description: String,
  complete: bool,
}

impl Item {
  pub fn new(id: usize, description: String) -> Self {
    Self {
      id,
      description,
      complete: false
    }
  }
}
