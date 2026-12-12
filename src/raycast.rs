// Voxel DDA raycast: a single deep traversal primitive shared by every
// picking operation. The walk yields the in-bounds voxels along a ray in
// traversal order; raycast/first_voxel/last_empty are thin filters over it.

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
fn clip(origin: Vec3, dir: Vec3) -> Option<(f32, f32)> {
    let mut t_min = 0.0_f32;
    let mut t_max = f32::INFINITY;
    let origin = origin;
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

/// A walk over the in-bounds voxels a ray passes through, in traversal order.
pub struct VoxelWalk {
    voxel: [isize; 3],
    step: [isize; 3],
    t_max: [f32; 3],
    t_delta: [f32; 3],
    yielded_initial: bool,
    can_advance: bool,
    finished: bool,
    max_steps: usize,
    steps: usize,
}

impl Iterator for VoxelWalk {
    type Item = (usize, usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        if !self.yielded_initial {
            self.yielded_initial = true;
            return Some((self.voxel[0] as usize, self.voxel[1] as usize, self.voxel[2] as usize));
        }
        if self.finished || !self.can_advance {
            return None;
        }
        loop {
            if self.steps >= self.max_steps {
                self.finished = true;
                return None;
            }
            self.steps += 1;
            let axis = argmin3(self.t_max[0], self.t_max[1], self.t_max[2]);
            self.voxel[axis] += self.step[axis];
            self.t_max[axis] += self.t_delta[axis];

            if !in_bounds_i(self.voxel[0], self.voxel[1], self.voxel[2]) {
                self.finished = true;
                return None;
            }
            return Some((self.voxel[0] as usize, self.voxel[1] as usize, self.voxel[2] as usize));
        }
    }
}

/// Walk the in-bounds voxels along a ray in traversal order. Returns `None`
/// if the ray never intersects the grid.
pub fn walk(origin: Vec3, direction: Vec3) -> Option<VoxelWalk> {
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
        if p[i] < 0.0 {
            p[i] = 0.0;
        }
        if p[i] > SIZE - 1e-4 {
            p[i] = SIZE - 1e-4;
        }
    }
    let voxel = [p.x.floor() as isize, p.y.floor() as isize, p.z.floor() as isize];
    if !in_bounds_i(voxel[0], voxel[1], voxel[2]) {
        return None;
    }

    let step = [sign(direction.x), sign(direction.y), sign(direction.z)];
    let can_advance = !(step[0] == 0 && step[1] == 0 && step[2] == 0);

    let t_delta = [
        if direction.x.abs() < 1e-8 {
            f32::INFINITY
        } else {
            1.0 / direction.x.abs()
        },
        if direction.y.abs() < 1e-8 {
            f32::INFINITY
        } else {
            1.0 / direction.y.abs()
        },
        if direction.z.abs() < 1e-8 {
            f32::INFINITY
        } else {
            1.0 / direction.z.abs()
        },
    ];

    let mut t_max = [0.0_f32; 3];
    for i in 0..3 {
        if direction[i].abs() < 1e-8 {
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

    Some(VoxelWalk {
        voxel,
        step,
        t_max,
        t_delta,
        yielded_initial: false,
        can_advance,
        finished: false,
        max_steps: GRID_SIZE * 3 + 8,
        steps: 0,
    })
}

/// Return the last Air voxel along the ray before a solid hit or before the
/// ray exits the grid (top surface). Used for spawn placement.
pub fn last_empty(grid: &Grid, origin: Vec3, direction: Vec3) -> Option<(usize, usize, usize)> {
    let mut last_air: Option<(usize, usize, usize)> = None;
    for (x, y, z) in walk(origin, direction)? {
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
    // The starting voxel is never reported as a hit, matching the original
    // "don't hit the voxel the ray starts inside" rule.
    walk(origin, direction)?.skip(1).find(|&(x, y, z)| !grid.get(x, y, z).is_air())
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
    let _ = grid;
    walk(origin, direction)?.next()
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

    #[test]
    fn last_empty_returns_air_before_solid() {
        let mut grid = Grid::new();
        grid.set(5, 5, 5, Material::Stone);
        let hit = last_empty(&grid, Vec3::new(-1.0, 5.5, 5.5), Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(hit, Some((4, 5, 5)));
    }

    #[test]
    fn walk_yields_entry_voxel() {
        let grid = Grid::new();
        let mut w = walk(Vec3::new(-1.0, 5.5, 5.5), Vec3::new(1.0, 0.0, 0.0)).unwrap();
        assert_eq!(w.next(), Some((0, 5, 5)));
    }
}
