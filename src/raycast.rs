// Voxel DDA raycast: pure traversal of a ray through the grid.

use glam::Vec3;

use crate::sim::{Grid, GRID_SIZE};

/// A ray in grid space: an origin plus a (non-zero) direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Ray origin in grid space.
    pub origin: Vec3,
    /// Ray direction in grid space (need not be unit length).
    pub direction: Vec3,
}

impl Ray {
    /// Create a new ray.
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self { origin, direction }
    }
}

/// Result of a successful raycast: the grid coordinates of the hit voxel.
pub type RaycastHit = (usize, usize, usize);
/// Alias for [`RaycastHit`].
pub type Hit = (usize, usize, usize);
/// Alias for [`RaycastHit`].
pub type VoxelHit = (usize, usize, usize);
/// Alias for [`RaycastHit`].
pub type RayHit = (usize, usize, usize);

const SIZE: f32 = GRID_SIZE as f32;

fn in_bounds_i(x: isize, y: isize, z: isize) -> bool {
    x >= 0 && y >= 0 && z >= 0 && x < GRID_SIZE as isize && y < GRID_SIZE as isize && z < GRID_SIZE as isize
}

fn sign(v: f32) -> isize {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

fn argmin3(a: f32, b: f32, c: f32) -> usize {
    if a <= b && a <= c {
        0
    } else if b <= a && b <= c {
        1
    } else {
        2
    }
}

/// Clip a ray to the grid's AABB `[0, SIZE]^3`. Returns `(t_enter, t_exit)`
/// along the ray, or `None` if it never intersects.
fn clip(grid_origin: Vec3, dir: Vec3) -> Option<(f32, f32)> {
    let mut t_min = 0.0_f32;
    let mut t_max = f32::INFINITY;
    let origin = grid_origin;
    for i in 0..3 {
        let o = origin[i];
        let d = dir[i];
        if d.abs() < 1e-8 {
            if o < 0.0 || o > SIZE {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t0 = (0.0 - o) * inv;
            let mut t1 = (SIZE - o) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            if t0 > t_min {
                t_min = t0;
            }
            if t1 < t_max {
                t_max = t1;
            }
            if t_min > t_max {
                return None;
            }
        }
    }
    if t_max < 0.0 {
        return None;
    }
    Some((t_min, t_max))
}

/// Core DDA traversal. If `solid_only` is true, only non-Air voxels count as
/// hits; otherwise the first in-bounds voxel is returned.
fn traverse(grid: &Grid, origin: Vec3, dir: Vec3, solid_only: bool) -> Option<(usize, usize, usize)> {
    if !dir.x.is_finite() || !dir.y.is_finite() || !dir.z.is_finite() {
        return None;
    }
    if dir.length_squared() < 1e-20 {
        return None;
    }

    let (t_enter, _t_exit) = clip(origin, dir)?;
    let t_start = t_enter.max(0.0);
    // Nudge slightly into the grid to avoid landing exactly on a boundary.
    let t_start = t_start + 1e-4;
    let mut p = origin + dir * t_start;

    for i in 0..3 {
        if p[i] < 0.0 {
            p[i] = 0.0;
        }
        if p[i] > SIZE - 1e-4 {
            p[i] = SIZE - 1e-4;
        }
    }

    let mut voxel = [p.x.floor() as isize, p.y.floor() as isize, p.z.floor() as isize];

    // Check the starting voxel. In solid-only mode we never report the
    // voxel the ray starts inside, so a ray originating within a solid
    // does not immediately "hit" itself.
    if in_bounds_i(voxel[0], voxel[1], voxel[2]) && !solid_only {
        let (x, y, z) = (voxel[0] as usize, voxel[1] as usize, voxel[2] as usize);
        return Some((x, y, z));
    }

    let step = [sign(dir.x), sign(dir.y), sign(dir.z)];

    // If the ray cannot advance along any axis, we are done.
    if step[0] == 0 && step[1] == 0 && step[2] == 0 {
        return None;
    }

    let t_delta = [
        if dir.x.abs() < 1e-8 {
            f32::INFINITY
        } else {
            1.0 / dir.x.abs()
        },
        if dir.y.abs() < 1e-8 {
            f32::INFINITY
        } else {
            1.0 / dir.y.abs()
        },
        if dir.z.abs() < 1e-8 {
            f32::INFINITY
        } else {
            1.0 / dir.z.abs()
        },
    ];

    let mut t_max = [0.0_f32; 3];
    for i in 0..3 {
        if dir[i].abs() < 1e-8 {
            t_max[i] = f32::INFINITY;
        } else {
            let boundary = if step[i] > 0 {
                (voxel[i] + 1) as f32
            } else {
                voxel[i] as f32
            };
            t_max[i] = (boundary - p[i]).abs() * t_delta[i];
        }
    }

    let max_steps = GRID_SIZE * 3 + 8;
    for _ in 0..max_steps {
        let axis = argmin3(t_max[0], t_max[1], t_max[2]);
        voxel[axis] += step[axis];
        t_max[axis] += t_delta[axis];

        if !in_bounds_i(voxel[0], voxel[1], voxel[2]) {
            break;
        }
        let (x, y, z) = (voxel[0] as usize, voxel[1] as usize, voxel[2] as usize);
        if !solid_only || !grid.get(x, y, z).is_air() {
            return Some((x, y, z));
        }
    }

    None
}

/// Return the last Air voxel along the ray before a solid hit or before the
/// ray exits the grid (top surface). Used for spawn placement.
pub fn last_empty(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<(usize, usize, usize)> {
    if !direction.x.is_finite() || !direction.y.is_finite() || !direction.z.is_finite() {
        return None;
    }
    if direction.length_squared() < 1e-20 {
        return None;
    }
    let (t_enter, t_exit) = clip(origin, direction)?;
    if t_exit < 0.0 {
        return None;
    }
    let t_start = t_enter.max(0.0) + 1e-4;
    let mut p = origin + direction * t_start;
    for i in 0..3 {
        if p[i] < 0.0 { p[i] = 0.0; }
        if p[i] > SIZE - 1e-4 { p[i] = SIZE - 1e-4; }
    }
    let mut voxel = [p.x.floor() as isize, p.y.floor() as isize, p.z.floor() as isize];
    let mut last_air: Option<(usize, usize, usize)> = None;

    if in_bounds_i(voxel[0], voxel[1], voxel[2]) {
        let (x, y, z) = (voxel[0] as usize, voxel[1] as usize, voxel[2] as usize);
        if grid.get(x, y, z).is_air() {
            last_air = Some((x, y, z));
        } else {
            return last_air;
        }
    }

    let step = [sign(direction.x), sign(direction.y), sign(direction.z)];
    if step[0] == 0 && step[1] == 0 && step[2] == 0 {
        return last_air;
    }
    let t_delta = [
        if direction.x.abs() < 1e-8 { f32::INFINITY } else { 1.0 / direction.x.abs() },
        if direction.y.abs() < 1e-8 { f32::INFINITY } else { 1.0 / direction.y.abs() },
        if direction.z.abs() < 1e-8 { f32::INFINITY } else { 1.0 / direction.z.abs() },
    ];
    let mut t_max = [0.0_f32; 3];
    for i in 0..3 {
        if direction[i].abs() < 1e-8 {
            t_max[i] = f32::INFINITY;
        } else {
            let boundary = if step[i] > 0 { (voxel[i] + 1) as f32 } else { voxel[i] as f32 };
            t_max[i] = (boundary - p[i]).abs() * t_delta[i];
        }
    }
    let max_steps = GRID_SIZE * 3 + 8;
    for _ in 0..max_steps {
        let axis = argmin3(t_max[0], t_max[1], t_max[2]);
        voxel[axis] += step[axis];
        t_max[axis] += t_delta[axis];
        if !in_bounds_i(voxel[0], voxel[1], voxel[2]) {
            break;
        }
        let (x, y, z) = (voxel[0] as usize, voxel[1] as usize, voxel[2] as usize);
        if grid.get(x, y, z).is_air() {
            last_air = Some((x, y, z));
        } else {
            return last_air;
        }
    }
    last_air
}

/// Raycast a ray through the grid, returning the first non-Air voxel hit, or
/// `None` if the ray exits the grid without hitting anything.
pub fn raycast(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    traverse(grid, origin, direction, true)
}

/// Alias for [`raycast`].
pub fn cast_ray(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    raycast(grid, origin, direction)
}

/// Alias for [`raycast`].
pub fn cast(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    raycast(grid, origin, direction)
}

/// Alias for [`raycast`].
pub fn dda(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    raycast(grid, origin, direction)
}

/// Alias for [`raycast`].
pub fn voxel_raycast(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    raycast(grid, origin, direction)
}

/// Alias for [`raycast`].
pub fn raycast_grid(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    raycast(grid, origin, direction)
}

/// Alias for [`raycast`].
pub fn pick(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    raycast(grid, origin, direction)
}

/// Raycast using a [`Ray`] struct.
pub fn raycast_ray(grid: &Grid, ray: Ray) -> Option<RaycastHit> {
    raycast(grid, ray.origin, ray.direction)
}

/// Alias for [`raycast_ray`].
pub fn cast_ray_ray(grid: &Grid, ray: Ray) -> Option<RaycastHit> {
    raycast_ray(grid, ray)
}

/// Traverse the grid returning the first voxel (including Air) the ray enters.
pub fn first_voxel(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    traverse(grid, origin, direction, false)
}

/// Alias for [`first_voxel`].
pub fn traverse_first(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    first_voxel(grid, origin, direction)
}

/// Alias for [`first_voxel`].
pub fn raycast_any(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<RaycastHit> {
    first_voxel(grid, origin, direction)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Material;

    #[test]
    fn raycast_hits_solid_voxel() {
        let mut grid = Grid::new();
        grid.set(5, 5, 5, Material::Stone);
        let hit = raycast(&grid, Vec3::new(-1.0, 5.5, 5.5), Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(hit, Some((5, 5, 5)));
    }

    #[test]
    fn raycast_misses_empty_grid() {
        let grid = Grid::new();
        let hit = raycast(&grid, Vec3::new(-1.0, 5.5, 5.5), Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(hit, None);
    }

    #[test]
    fn raycast_misses_when_ray_points_away() {
        let mut grid = Grid::new();
        grid.set(5, 5, 5, Material::Sand);
        let hit = raycast(&grid, Vec3::new(-1.0, 5.5, 5.5), Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(hit, None);
    }

    #[test]
    fn raycast_hits_along_diagonal() {
        let mut grid = Grid::new();
        grid.set(3, 3, 3, Material::Stone);
        let hit = raycast(&grid, Vec3::new(0.5, 0.5, 0.5), Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(hit, Some((3, 3, 3)));
    }

    #[test]
    fn raycast_ray_struct_works() {
        let mut grid = Grid::new();
        grid.set(2, 4, 6, Material::Stone);
        let ray = Ray::new(Vec3::new(2.5, 4.5, -1.0), Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(raycast_ray(&grid, ray), Some((2, 4, 6)));
    }

    #[test]
    fn first_voxel_returns_air() {
        let grid = Grid::new();
        let hit = first_voxel(&grid, Vec3::new(-1.0, 5.5, 5.5), Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(hit, Some((0, 5, 5)));
    }
}
