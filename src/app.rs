use std::time::Instant;

use iced::{Element, Subscription, Task};

use crate::shader::{self, Shader};

#[derive(Clone, Debug)]
pub enum Msg {
    ShaderMsg(shader::Msg),
    Tick(Instant),
}

#[derive(Debug)]
pub struct App {
    shader: Shader,
}

impl Default for App {
    fn default() -> Self {
        Self {
            shader: Shader::new(),
        }
    }
}

impl App {
    pub fn view(&self) -> Element<'_, Msg> {
        self.shader.view().map(Msg::ShaderMsg)
    }

    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::ShaderMsg(msg) => self.shader.update(msg).map(Msg::ShaderMsg),
            Msg::Tick(_time) => {
                // Just forces iced to redraw on each frame
                Task::none()
            }
        }
    }

    pub fn subscription(&self) -> Subscription<Msg> {
        iced::window::frames().map(Msg::Tick)
    }
}
