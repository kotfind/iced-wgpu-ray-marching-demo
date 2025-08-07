use std::mem::size_of;

use bytemuck::{Pod, Zeroable, cast_slice};
use wgpu::{
    Buffer, BufferAddress, BufferUsages, Device, IndexFormat, RenderPass, VertexAttribute,
    VertexBufferLayout, VertexFormat, VertexStepMode,
    util::{BufferInitDescriptor, DeviceExt},
};

#[derive(Debug)]
pub(super) struct ObjectData {
    vertex_buffer: Buffer,
    index_buffer: Buffer,
    index_count: usize,
}

impl ObjectData {
    pub(super) fn new(device: &Device) -> Self {
        let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            usage: BufferUsages::VERTEX,
            contents: cast_slice(VERTICES),
        });

        let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            usage: BufferUsages::INDEX,
            contents: cast_slice(INDICES),
        });

        let index_count = INDICES.len();

        Self {
            vertex_buffer,
            index_buffer,
            index_count,
        }
    }

    pub(super) fn vertex_buffer_layout() -> VertexBufferLayout<'static> {
        Vertex::buffer_layout()
    }

    pub(super) fn bind<'a>(&'a self, pass: &mut RenderPass<'a>) {
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), IndexFormat::Uint16);
    }

    pub(super) fn draw(&self, pass: &mut RenderPass) {
        pass.draw_indexed(0..self.index_count as u32, 0, 0..1);
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
struct Vertex {
    pos: [f32; 3],
}

impl Vertex {
    fn buffer_layout() -> VertexBufferLayout<'static> {
        VertexBufferLayout {
            array_stride: size_of::<Self>() as BufferAddress,
            step_mode: VertexStepMode::Vertex,
            attributes: &[VertexAttribute {
                shader_location: 0,
                offset: 0,
                format: VertexFormat::Float32x3,
            }],
        }
    }
}

#[rustfmt::skip]
const VERTICES: &[Vertex] = &[
    Vertex { pos: [ 1.0,  1.0, 0.0], },
    Vertex { pos: [-1.0,  1.0, 0.0], },
    Vertex { pos: [-1.0, -1.0, 0.0], },
    Vertex { pos: [ 1.0, -1.0, 0.0], },
];

#[rustfmt::skip]
const INDICES: &[u16] = &[
    2, 0, 1,
    2, 3, 0,
];
