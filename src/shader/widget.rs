use iced::{Element, Length::Fill, Task};

use crate::shader::program::Program;

#[derive(Clone, Debug)]
pub enum Msg {}

#[derive(Debug)]
pub struct Shader {}

impl Shader {
    pub fn new() -> Self {
        Self {}
    }

    pub fn view(&self) -> Element<'_, Msg> {
        let prog = Program {};

        iced::widget::shader(prog).width(Fill).height(Fill).into()
    }

    pub fn update(&mut self, _msg: Msg) -> Task<Msg> {
        Task::none()
    }
}
