struct Uniform {
    secs: f32,
    res: vec2<u32>,
}

@group(0)
@binding(0)
var<uniform> uni: Uniform;

@fragment
fn fs_main(@builtin(position) cord4d: vec4<f32>) -> @location(0) vec4<f32> {
    let cord = cord4d.xy;
    let res = vec2<f32>(uni.res);

    let uv = (cord - res / 2.0) / min(res.x, res.y) * 2.0;

    if length(uv) < 1.0 {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    } else {
        return vec4<f32>(1.0, 1.0, 1.0, 1.0);
    }
}
