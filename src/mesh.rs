// Cube mesh (pure data): 8 vertices, 36 indices, position + normal.

use bytemuck::{Pod, Zeroable};

/// A single vertex of the cube mesh.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    /// Position in local space.
    pub position: [f32; 3],
    /// Unit normal at this vertex.
    pub normal: [f32; 3],
}

/// Cube mesh data (vertices + indices).
#[derive(Clone, Debug)]
pub struct CubeMesh {
    /// The 8 corner vertices.
    pub vertices: Vec<Vertex>,
    /// The 36 triangle indices.
    pub indices: Vec<u16>,
}

/// Alias for [`CubeMesh`].
pub type Mesh = CubeMesh;
/// Alias for [`CubeMesh`].
pub type MeshData = CubeMesh;
/// Alias for [`CubeMesh`].
pub type Cube = CubeMesh;
/// Alias for [`CubeMesh`].
pub type CubeData = CubeMesh;

const N: f32 = 0.5773502691896258;

/// The 8 corner vertices of a unit cube centered at the origin.
pub const VERTICES: [Vertex; 8] = [
    Vertex { position: [-0.5, -0.5, -0.5], normal: [-N, -N, -N] },
    Vertex { position: [ 0.5, -0.5, -0.5], normal: [ N, -N, -N] },
    Vertex { position: [ 0.5,  0.5, -0.5], normal: [ N,  N, -N] },
    Vertex { position: [-0.5,  0.5, -0.5], normal: [-N,  N, -N] },
    Vertex { position: [-0.5, -0.5,  0.5], normal: [-N, -N,  N] },
    Vertex { position: [ 0.5, -0.5,  0.5], normal: [ N, -N,  N] },
    Vertex { position: [ 0.5,  0.5,  0.5], normal: [ N,  N,  N] },
    Vertex { position: [-0.5,  0.5,  0.5], normal: [-N,  N,  N] },
];

/// The 36 indices of the cube (12 triangles).
pub const INDICES: [u16; 36] = [
    0, 1, 2,  2, 3, 0,
    4, 5, 6,  6, 7, 4,
    0, 4, 7,  7, 3, 0,
    1, 5, 6,  6, 2, 1,
    3, 7, 6,  6, 2, 3,
    0, 1, 5,  5, 4, 0,
];

/// The same indices as [`INDICES`] but as `u32`.
pub const INDICES_U32: [u32; 36] = [
    0, 1, 2,  2, 3, 0,
    4, 5, 6,  6, 7, 4,
    0, 4, 7,  7, 3, 0,
    1, 5, 6,  6, 2, 1,
    3, 7, 6,  6, 2, 3,
    0, 1, 5,  5, 4, 0,
];

/// Number of vertices in the cube mesh.
pub const VERTEX_COUNT: usize = 8;
/// Number of indices in the cube mesh.
pub const INDEX_COUNT: usize = 36;

/// Returns the cube vertices as a `Vec`.
pub fn vertices() -> Vec<Vertex> {
    VERTICES.to_vec()
}

/// Alias for [`vertices`].
pub fn cube_vertices() -> Vec<Vertex> {
    vertices()
}

/// Returns the cube indices as a `Vec<u16>`.
pub fn indices() -> Vec<u16> {
    INDICES.to_vec()
}

/// Alias for [`indices`].
pub fn cube_indices() -> Vec<u16> {
    indices()
}

/// Returns the cube indices as a `Vec<u32>`.
pub fn indices_u32() -> Vec<u32> {
    INDICES_U32.to_vec()
}

/// Alias for [`indices_u32`].
pub fn cube_indices_u32() -> Vec<u32> {
    indices_u32()
}

/// Returns the cube mesh as `(vertices, indices)` (u16 indices).
pub fn cube() -> (Vec<Vertex>, Vec<u16>) {
    (vertices(), indices())
}

/// Alias for [`cube`].
pub fn cube_mesh_data() -> (Vec<Vertex>, Vec<u16>) {
    cube()
}

/// Returns a [`CubeMesh`] (u16 indices).
pub fn cube_mesh() -> CubeMesh {
    CubeMesh {
        vertices: vertices(),
        indices: indices(),
    }
}

/// Alias for [`cube_mesh`].
pub fn mesh() -> CubeMesh {
    cube_mesh()
}

/// Alias for [`cube_mesh`].
pub fn mesh_data() -> CubeMesh {
    cube_mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertex_count_is_8() {
        assert_eq!(VERTICES.len(), 8);
        assert_eq!(vertices().len(), 8);
        assert_eq!(VERTEX_COUNT, 8);
    }

    #[test]
    fn index_count_is_36() {
        assert_eq!(INDICES.len(), 36);
        assert_eq!(indices().len(), 36);
        assert_eq!(INDEX_COUNT, 36);
    }

    #[test]
    fn normals_are_unit_length() {
        for v in VERTICES.iter() {
            let n = v.normal;
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-6, "normal not unit: {}", len);
        }
    }

    #[test]
    fn indices_in_range() {
        for &i in INDICES.iter() {
            assert!(i < VERTICES.len() as u16);
        }
    }

    #[test]
    fn cube_mesh_struct() {
        let m = cube_mesh();
        assert_eq!(m.vertices.len(), 8);
        assert_eq!(m.indices.len(), 36);
    }

    #[test]
    fn bytemuck_pod() {
        let bytes = bytemuck::bytes_of(&VERTICES[0]);
        assert_eq!(bytes.len(), std::mem::size_of::<Vertex>());
    }
}
