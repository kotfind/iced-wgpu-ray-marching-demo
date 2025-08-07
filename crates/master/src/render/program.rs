use iced::{
    mouse::Cursor,
    widget::shader::{self},
    Rectangle,
};

use crate::render::primitive::Primitive;

use super::widget::Msg;

#[derive(Debug)]
pub(super) struct Program {}

impl shader::Program<Msg> for Program {
    type State = ();
    type Primitive = Primitive;

    fn draw(&self, _state: &Self::State, _cursor: Cursor, _bounds: Rectangle) -> Primitive {
        Primitive {}
    }
}
