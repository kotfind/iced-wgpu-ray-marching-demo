use bytemuck::bytes_of;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, Buffer, BufferBindingType, BufferDescriptor, BufferUsages,
    Device, Queue, RenderPass, ShaderStages,
};

#[derive(Debug)]
pub struct UniformData {
    buffer0: Buffer,
    buffer1: Buffer,
    bind_group_layout: BindGroupLayout,
    bind_group: BindGroup,
}

impl UniformData {
    pub(super) fn new(device: &Device) -> Self {
        let buffer0 = device.create_buffer(&BufferDescriptor {
            label: None,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            size: size_of::<f32>() as u64,
            mapped_at_creation: false,
        });

        let buffer1 = device.create_buffer(&BufferDescriptor {
            label: None,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            size: size_of::<[u32; 2]>() as u64,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    count: None,
                    ty: BindingType::Buffer {
                        has_dynamic_offset: false,
                        min_binding_size: None,
                        ty: BufferBindingType::Uniform,
                    },
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    count: None,
                    ty: BindingType::Buffer {
                        has_dynamic_offset: false,
                        min_binding_size: None,
                        ty: BufferBindingType::Uniform,
                    },
                },
            ],
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: buffer0.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: buffer1.as_entire_binding(),
                },
            ],
        });

        Self {
            buffer0,
            buffer1,
            bind_group,
            bind_group_layout,
        }
    }

    pub(super) fn bind_group_layout(&self) -> &BindGroupLayout {
        &self.bind_group_layout
    }

    pub fn update(&mut self, queue: &Queue, secs: f32, res_x: u32, res_y: u32) {
        queue.write_buffer(&self.buffer0, 0, bytes_of(&secs));
        queue.write_buffer(&self.buffer1, 0, bytes_of(&[res_x, res_y]));
    }

    pub(super) fn bind<'a>(&'a self, pass: &mut RenderPass<'a>) {
        pass.set_bind_group(0, &self.bind_group, &[]);
    }
}
