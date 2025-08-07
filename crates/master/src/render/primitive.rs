use std::time::SystemTime;

use iced::{
    Rectangle,
    widget::shader::{self, Storage, Viewport},
};
use wgpu::{CommandEncoder, Device, Queue, TextureFormat, TextureView, include_spirv};

use wgpu_frag::{Pipeline, Uniform};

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
        viewport: &Viewport,
    ) {
        if !storage.has::<StorageData>() {
            storage.store(StorageData {
                pipeline: Pipeline::new(
                    device,
                    queue,
                    format,
                    include_spirv!(env!("fragment-shader.spv")),
                ),
                start_time: SystemTime::now(),
            });
        }

        let data = storage
            .get_mut::<StorageData>()
            .expect("StorageData should be initialized");

        data.pipeline.update(
            queue,
            &Uniform {
                secs: data
                    .start_time
                    .elapsed()
                    .expect("failed to get elapsed time")
                    .as_secs_f32(),
                res: [
                    viewport.physical_size().width,
                    viewport.physical_size().height,
                ],
                ..Default::default()
            },
        );
    }

    fn render(
        &self,
        encoder: &mut CommandEncoder,
        storage: &Storage,
        target: &TextureView,
        _clip_bounds: &Rectangle<u32>,
    ) {
        let data = storage
            .get::<StorageData>()
            .expect("StorageData should be initialized");

        data.pipeline.render(encoder, target);
    }
}

struct StorageData {
    pipeline: Pipeline,
    start_time: SystemTime,
}
