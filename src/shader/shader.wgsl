@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(pos, 1.0);
}

struct Uniform {
    millis: f32,
}

@group(0)
@binding(0)
var<uniform> uniform: Uniform;

@fragment
fn fs_main(@builtin(position) coord: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = coord.xy;

    return vec4<f32>(
        sin(uv.x / 30.0) / 2.0 + 0.5,
        sin(uv.y / 30.0) / 2.0 + 0.5,
        sin(uniform.millis / 100.0),
        1.0
    );
}
