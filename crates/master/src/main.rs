use crate::app::App;

mod app;
mod render;

fn main() -> anyhow::Result<()> {
    iced::application("Iced Shader Demo", App::update, App::view)
        .subscription(App::subscription)
        .run()?;

    Ok(())
}
