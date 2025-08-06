use iced::{
    widget::shader::{
        self,
        wgpu::{CommandEncoder, Device, Queue, TextureFormat, TextureView},
        Storage, Viewport,
    },
    Rectangle,
};

use crate::shader::pipeline::Pipeline;

#[derive(Debug)]
pub(super) struct Primitive {}

impl shader::Primitive for Primitive {
    fn prepare(
        &self,
        device: &Device,
        queue: &Queue,
        format: TextureFormat,
        storage: &mut Storage,
        _bounds: &Rectangle,
        _viewport: &Viewport,
    ) {
        if !storage.has::<Pipeline>() {
            storage.store(Pipeline::new(device, queue, format));
        }

        // let mut pipeline = storage.get_mut::<Pipeline>();
    }

    fn render(
        &self,
        encoder: &mut CommandEncoder,
        storage: &Storage,
        target: &TextureView,
        _clip_bounds: &Rectangle<u32>,
    ) {
        let pipeline = storage.get::<Pipeline>().expect("pipeline is initialized");

        pipeline.render(encoder, target);
    }
}
