use std::time::SystemTime;

use iced::{
    widget::shader::{
        self,
        wgpu::{CommandEncoder, Device, Queue, TextureFormat, TextureView},
        Storage, Viewport,
    },
    Rectangle,
};

use crate::shader::{pipeline::Pipeline, uniform::Uniform};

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
                pipeline: Pipeline::new(device, queue, format),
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
                _padding: [0.0],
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
