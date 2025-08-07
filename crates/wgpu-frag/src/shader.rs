use std::borrow::Cow;

use wgpu::{Device, ShaderModule, ShaderModuleDescriptor, ShaderSource};

#[derive(Debug)]
pub(super) struct ShaderData {
    vertex_shader: ShaderModule,
    fragment_shader: ShaderModule,
}

impl ShaderData {
    pub(super) fn new(device: &Device, frag_desc: ShaderModuleDescriptor) -> Self {
        let vertex_shader = device.create_shader_module(ShaderModuleDescriptor {
            label: None,
            source: ShaderSource::Wgsl(Cow::Borrowed(VERTEX_SHADER)),
        });

        let fragment_shader = device.create_shader_module(frag_desc);

        Self {
            vertex_shader,
            fragment_shader,
        }
    }

    pub(super) fn vertex_shader(&self) -> &ShaderModule {
        &self.vertex_shader
    }

    pub(super) fn fragment_shader(&self) -> &ShaderModule {
        &self.fragment_shader
    }
}

static VERTEX_SHADER: &str = r#"
@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(pos, 1.0);
}
"#;
