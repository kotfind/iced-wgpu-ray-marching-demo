use iced::{Element, Task};

use crate::shader::{self, Shader};

#[derive(Clone, Debug)]
pub enum Msg {
    ShaderMsg(shader::Msg),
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
        }
    }
}
