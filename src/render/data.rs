use std::mem::size_of;

use bytemuck::{Pod, Zeroable};
use iced::widget::shader::wgpu::{
    BufferAddress, VertexAttribute, VertexBufferLayout, VertexFormat, VertexStepMode,
};

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub(super) struct Vertex {
    pos: [f32; 3],
}

impl Vertex {
    pub(super) fn buffer_layout() -> VertexBufferLayout<'static> {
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
pub(super) const VERTICES: &[Vertex] = &[
    Vertex { pos: [ 1.0,  1.0, 0.0], },
    Vertex { pos: [-1.0,  1.0, 0.0], },
    Vertex { pos: [-1.0, -1.0, 0.0], },
    Vertex { pos: [ 1.0, -1.0, 0.0], },
];

#[rustfmt::skip]
pub(super) const INDICES: &[u16] = &[
    2, 0, 1,
    2, 3, 0,
];
