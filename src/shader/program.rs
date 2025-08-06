use iced::{
    mouse::Cursor,
    widget::shader::{self},
    Rectangle,
};

use crate::shader::primitive::Primitive;

use super::widget::Msg;

#[derive(Debug)]
pub(super) struct Program {}

impl shader::Program<Msg> for Program {
    type State = ();
    type Primitive = Primitive;

    fn draw(&self, _state: &Self::State, _cursor: Cursor, _bounds: Rectangle) -> Primitive {
        Primitive {}
    }

    // fn update(
    //     &self,
    //     _state: &mut Self::State,
    //     event: Event,
    //     _bounds: Rectangle,
    //     _cursor: Cursor,
    //     _shell: &mut iced::advanced::Shell<'_, Msg>,
    // ) -> (event::Status, Option<Msg>) {
    //     (event::Status::Ignored, None)
    // }
}
