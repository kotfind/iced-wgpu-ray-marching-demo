use bytemuck::{Pod, Zeroable, bytes_of};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, Buffer, BufferBindingType, BufferDescriptor, BufferUsages,
    Device, Queue, RenderPass, ShaderStages,
};

#[derive(Debug)]
pub(super) struct UniformData {
    buffer: Buffer,
    bind_group_layout: BindGroupLayout,
    bind_group: BindGroup,
}

impl UniformData {
    pub(super) fn new(device: &Device) -> Self {
        let buffer = device.create_buffer(&BufferDescriptor {
            label: None,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            size: size_of::<Uniform>() as u64,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::FRAGMENT,
                count: None,
                ty: BindingType::Buffer {
                    has_dynamic_offset: false,
                    min_binding_size: None,
                    ty: BufferBindingType::Uniform,
                },
            }],
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self {
            buffer,
            bind_group,
            bind_group_layout,
        }
    }

    pub(super) fn bind_group_layout(&self) -> &BindGroupLayout {
        &self.bind_group_layout
    }

    pub(super) fn update(&mut self, queue: &Queue, uniform: &Uniform) {
        queue.write_buffer(&self.buffer, 0, bytes_of(uniform));
    }

    pub(super) fn bind<'a>(&'a self, pass: &mut RenderPass<'a>) {
        pass.set_bind_group(0, &self.bind_group, &[]);
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, Pod, Zeroable)]
pub struct Uniform {
    /// Number of seconds from the start of the program
    pub secs: f32,

    pub _pad0: u32,

    /// Screen resolution
    pub res: [u32; 2],
}
