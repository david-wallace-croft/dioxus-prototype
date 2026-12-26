#[expect(clippy::struct_excessive_bools)]
#[derive(Default)]
pub struct UserInput {
  pub blur: bool,
  pub click: bool,
  pub drift: i8,
  pub focus: bool,
  pub pause: bool,
  pub play: bool,
}
