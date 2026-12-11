/// WGSL shader source for instanced cubes with diffuse lighting.
pub const SHADER: &str = r#"
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

struct InstanceInput {
    @location(2) position: vec3<f32>,
    @location(3) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) normal: vec3<f32>,
};

@group(0) @binding(0)
var<uniform> view_proj: mat4x4<f32>;

// directional + ambient + diffuse lighting
const LIGHT_DIR: vec3<f32> = vec3<f32>(0.4, 0.8, 0.6);
const AMBIENT: f32 = 0.2;
const DIFFUSE_STRENGTH: f32 = 0.8;

@vertex
fn vs_main(vertex: VertexInput, instance: InstanceInput) -> VertexOutput {
    var out: VertexOutput;
    let world_pos = vertex.position + instance.position;
    out.clip_position = view_proj * vec4<f32>(world_pos, 1.0);
    out.color = instance.color;
    out.normal = normalize(vertex.normal);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let l = normalize(LIGHT_DIR);
    let ndotl = max(dot(n, l), 0.0);
    let lighting = AMBIENT + DIFFUSE_STRENGTH * ndotl;
    var color = in.color;
    color.x = color.x * lighting;
    color.y = color.y * lighting;
    color.z = color.z * lighting;
    return color;
}
"#;

/// Alias for [`SHADER`].
pub const WGSL: &str = SHADER;
/// Alias for [`SHADER`].
pub const SOURCE: &str = SHADER;
