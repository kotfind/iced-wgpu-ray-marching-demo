use wgpu::{
    BlendState, ColorTargetState, ColorWrites, Device, FragmentState, MultisampleState,
    PipelineLayoutDescriptor, PrimitiveState, RenderPass, RenderPipeline, RenderPipelineDescriptor,
    TextureFormat, VertexState,
};

use crate::{object::ObjectData, shader::ShaderData, uniform::UniformData};

#[derive(Debug)]
pub(super) struct PipelineData {
    pipeline: RenderPipeline,
}

impl PipelineData {
    pub(super) fn new(
        device: &Device,
        format: TextureFormat,
        uniform_data: &UniformData,
        shader_data: &ShaderData,
    ) -> Self {
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[uniform_data.bind_group_layout()],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,

            layout: Some(&layout),
            vertex: VertexState {
                module: shader_data.vertex_shader(),
                entry_point: "vs_main",
                buffers: &[ObjectData::vertex_buffer_layout()],
            },
            fragment: Some(FragmentState {
                module: shader_data.fragment_shader(),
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

        Self { pipeline }
    }

    pub(super) fn bind<'a>(&'a self, pass: &mut RenderPass<'a>) {
        pass.set_pipeline(&self.pipeline);
    }
}
