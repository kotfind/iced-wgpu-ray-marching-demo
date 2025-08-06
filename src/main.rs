#![feature(duration_millis_float)]

use crate::app::App;

mod app;
mod shader;

fn main() -> anyhow::Result<()> {
    iced::application("Iced Shader Demo", App::update, App::view)
        .subscription(App::subscription)
        .run()?;

    Ok(())
}
