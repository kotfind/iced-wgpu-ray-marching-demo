use std::time::Instant;

use iced::{Element, Subscription, Task};

use crate::render::{self, Render};

#[derive(Clone, Debug)]
pub enum Msg {
    RenderMsg(render::Msg),
    Tick(Instant),
}

#[derive(Debug)]
pub struct App {
    render: Render,
}

impl Default for App {
    fn default() -> Self {
        Self {
            render: Render::new(),
        }
    }
}

impl App {
    pub fn view(&self) -> Element<'_, Msg> {
        self.render.view().map(Msg::RenderMsg)
    }

    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::RenderMsg(msg) => self.render.update(msg).map(Msg::RenderMsg),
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
