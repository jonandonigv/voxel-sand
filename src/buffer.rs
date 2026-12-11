use bytemuck::{Pod, Zeroable};
use wgpu::{Buffer, BufferUsages, Device};

/// Per-instance data: position (vec3) + color (vec4).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct Instance {
    /// World-space position of the cube.
    pub position: [f32; 3],
    /// Solid color (RGBA).
    pub color: [f32; 4],
}

/// Alias for [`Instance`].
pub type InstanceData = Instance;
/// Alias for [`Instance`].
pub type InstanceBuffer = Instance;

impl Instance {
    /// Create an instance from glam vectors.
    pub fn new(position: glam::Vec3, color: glam::Vec4) -> Self {
        Self {
            position: position.to_array(),
            color: color.to_array(),
        }
    }
}

/// Size in bytes of one instance.
pub const INSTANCE_SIZE: usize = std::mem::size_of::<Instance>();

/// Create a GPU buffer initialized with `data`.
pub fn create_buffer_with_data<T: Pod>(
    device: &Device,
    label: Option<&str>,
    usage: BufferUsages,
    data: &[T],
) -> Buffer {
    use wgpu::util::DeviceExt;
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label,
        contents: bytemuck::cast_slice(data),
        usage,
    })
}

/// Alias helper for vertex buffers.
pub fn create_vertex_buffer<T: Pod>(device: &Device, data: &[T]) -> Buffer {
    create_buffer_with_data(device, Some("vertex-buffer"), BufferUsages::VERTEX, data)
}

/// Alias helper for index buffers.
pub fn create_index_buffer<T: Pod>(device: &Device, data: &[T]) -> Buffer {
    create_buffer_with_data(device, Some("index-buffer"), BufferUsages::INDEX, data)
}

/// Alias helper for instance buffers.
pub fn create_instance_buffer(device: &Device, data: &[Instance]) -> Buffer {
    create_buffer_with_data(
        device,
        Some("instance-buffer"),
        BufferUsages::VERTEX | BufferUsages::COPY_DST,
        data,
    )
}

/// Empty instance buffer with the given capacity (in instances).
pub fn empty_instance_buffer(device: &Device, capacity: usize) -> Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("instance-buffer"),
        size: (capacity.max(1) * INSTANCE_SIZE) as u64,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
