use std::mem::size_of;

use bytemuck::{cast_slice, Pod, Zeroable};
use iced::{
    mouse::Cursor,
    widget::shader::{
        self,
        wgpu::{
            include_wgsl,
            util::{BufferInitDescriptor, DeviceExt},
            BlendState, Buffer, BufferAddress, BufferUsages, ColorTargetState, ColorWrites,
            CommandEncoder, Device, FragmentState, IndexFormat, LoadOp, MultisampleState,
            Operations, PipelineLayoutDescriptor, PrimitiveState, Queue, RenderPassColorAttachment,
            RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, StoreOp, TextureFormat,
            TextureView, VertexAttribute, VertexBufferLayout, VertexFormat, VertexState,
            VertexStepMode,
        },
        Storage, Viewport,
    },
    Element,
    Length::Fill,
    Rectangle, Task,
};

#[derive(Clone, Debug)]
pub enum Msg {}

#[derive(Debug)]
pub struct Shader {}

impl Shader {
    pub fn new() -> Self {
        Self {}
    }

    pub fn view(&self) -> Element<'_, Msg> {
        let prog = Program {};

        iced::widget::shader(prog).width(Fill).height(Fill).into()
    }

    pub fn update(&mut self, _msg: Msg) -> Task<Msg> {
        Task::none()
    }
}

#[derive(Debug)]
struct Program {}

impl shader::Program<Msg> for Program {
    type State = ();
    type Primitive = Primitive;

    fn draw(&self, _state: &Self::State, _cursor: Cursor, _bounds: Rectangle) -> Primitive {
        Primitive {}
    }
}

#[derive(Debug)]
struct Primitive {}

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

#[derive(Debug)]
struct Pipeline {
    pipeline: RenderPipeline,

    vertex_buffer: Buffer,
    index_buffer: Buffer,
    index_count: usize,
}

impl Pipeline {
    fn new(device: &Device, _queue: &Queue, format: TextureFormat) -> Self {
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

        let shader = device.create_shader_module(include_wgsl!("./shader.wgsl"));

        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,

            layout: Some(&layout),
            vertex: VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::buffer_layout()],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(ColorTargetState {
                    format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
            }),

            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        Self {
            pipeline,
            vertex_buffer,
            index_buffer,
            index_count: INDICES.len(),
        }
    }

    fn render(&self, encoder: &mut CommandEncoder, target: &TextureView) {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        pass.set_pipeline(&self.pipeline);

        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), IndexFormat::Uint16);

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
