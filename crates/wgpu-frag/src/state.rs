use wgpu::{CommandEncoder, Device, ShaderModuleDescriptor, TextureFormat, TextureView};

use crate::{
    object::ObjectData, pipeline::PipelineData, render_pass, shader::ShaderData,
    uniform::UniformData,
};

#[derive(Debug)]
pub struct State {
    pipeline_data: PipelineData,
    object_data: ObjectData,
    uniform_data: UniformData,
}

impl State {
    pub fn new(device: &Device, format: TextureFormat, frag_desc: ShaderModuleDescriptor) -> Self {
        let object_data = ObjectData::new(device);
        let uniform_data = UniformData::new(device);
        let shader_data = ShaderData::new(device, frag_desc);
        let pipeline_data = PipelineData::new(device, format, &uniform_data, &shader_data);

        Self {
            pipeline_data,
            object_data,
            uniform_data,
        }
    }

    pub fn uniform_data_mut(&mut self) -> &mut UniformData {
        &mut self.uniform_data
    }

    pub fn render(&self, encoder: &mut CommandEncoder, target: &TextureView) {
        let mut pass = render_pass::new(encoder, target);

        self.pipeline_data.bind(&mut pass);
        self.uniform_data.bind(&mut pass);
        self.object_data.bind(&mut pass);
        self.object_data.draw(&mut pass);
    }
}
