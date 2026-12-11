// Grid, Material, tick (stub).

use std::ops::{Deref, DerefMut, Index, IndexMut};

/// Side length of the cubic grid (64 voxels per axis).
pub const GRID_SIZE: usize = 64;
/// Alias for [`GRID_SIZE`].
pub const SIZE: usize = GRID_SIZE;
/// Total number of voxels in a 64^3 grid.
pub const GRID_VOLUME: usize = GRID_SIZE * GRID_SIZE * GRID_SIZE;

/// The kind of stuff a single voxel can hold.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Material {
    #[default]
    Air,
    Sand,
    Stone,
}

impl Material {
    /// Returns `true` if this material is [`Material::Air`].
    pub fn is_air(self) -> bool {
        self == Material::Air
    }

    /// Returns `true` if this material is [`Material::Sand`].
    pub fn is_sand(self) -> bool {
        self == Material::Sand
    }

    /// Returns `true` if this material is [`Material::Stone`].
    pub fn is_stone(self) -> bool {
        self == Material::Stone
    }
}

/// Dense 64^3 array of voxels plus a per-voxel "moved" flag used by the
/// simulation to avoid processing a voxel twice in one tick.
#[derive(Clone)]
pub struct Grid {
    /// Voxel materials in dense row-major order.
    pub cells: [Material; GRID_VOLUME],
    /// Per-voxel "already moved this tick" flags.
    pub moved: [bool; GRID_VOLUME],
}

impl Grid {
    /// Create a new grid filled with [`Material::Air`].
    pub fn new() -> Self {
        Self {
            cells: [Material::Air; GRID_VOLUME],
            moved: [false; GRID_VOLUME],
        }
    }

    /// Number of voxels in the grid.
    pub fn len(&self) -> usize {
        GRID_VOLUME
    }

    /// A grid is never empty.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// Returns `true` if `(x, y, z)` is inside the 0..64 range on every axis.
    pub fn in_bounds(x: usize, y: usize, z: usize) -> bool {
        x < GRID_SIZE && y < GRID_SIZE && z < GRID_SIZE
    }

    /// Flatten a 3D coordinate into a dense 1D index.
    pub fn index(x: usize, y: usize, z: usize) -> usize {
        x + y * GRID_SIZE + z * GRID_SIZE * GRID_SIZE
    }

    /// Alias for [`Grid::index`].
    pub fn idx(x: usize, y: usize, z: usize) -> usize {
        Self::index(x, y, z)
    }

    /// Alias for [`Grid::index`].
    pub fn flat_index(x: usize, y: usize, z: usize) -> usize {
        Self::index(x, y, z)
    }

    /// Read the material at `(x, y, z)`. Panics if out of bounds.
    pub fn get(&self, x: usize, y: usize, z: usize) -> Material {
        self.cells[Self::index(x, y, z)]
    }

    /// Write the material at `(x, y, z)`. Panics if out of bounds.
    pub fn set(&mut self, x: usize, y: usize, z: usize, material: Material) {
        let i = Self::index(x, y, z);
        self.cells[i] = material;
    }

    /// Read the material at flat index `i`.
    pub fn get_flat(&self, i: usize) -> Material {
        self.cells[i]
    }

    /// Write the material at flat index `i`.
    pub fn set_flat(&mut self, i: usize, material: Material) {
        self.cells[i] = material;
    }

    /// Reset every voxel to [`Material::Air`] and clear moved flags.
    pub fn clear(&mut self) {
        self.cells.fill(Material::Air);
        self.moved.fill(false);
    }
}

impl Default for Grid {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for Grid {
    type Target = [Material];

    fn deref(&self) -> &Self::Target {
        &self.cells
    }
}

impl DerefMut for Grid {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.cells
    }
}

impl Index<usize> for Grid {
    type Output = Material;

    fn index(&self, i: usize) -> &Self::Output {
        &self.cells[i]
    }
}

impl IndexMut<usize> for Grid {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        &mut self.cells[i]
    }
}

impl Index<(usize, usize, usize)> for Grid {
    type Output = Material;

    fn index(&self, (x, y, z): (usize, usize, usize)) -> &Self::Output {
        &self.cells[Self::index(x, y, z)]
    }
}

impl IndexMut<(usize, usize, usize)> for Grid {
    fn index_mut(&mut self, (x, y, z): (usize, usize, usize)) -> &mut Self::Output {
        let i = Self::index(x, y, z);
        &mut self.cells[i]
    }
}

impl Index<[usize; 3]> for Grid {
    type Output = Material;

    fn index(&self, idx: [usize; 3]) -> &Self::Output {
        &self.cells[Self::index(idx[0], idx[1], idx[2])]
    }
}

impl IndexMut<[usize; 3]> for Grid {
    fn index_mut(&mut self, idx: [usize; 3]) -> &mut Self::Output {
        let i = Self::index(idx[0], idx[1], idx[2]);
        &mut self.cells[i]
    }
}


/// Run one simulation tick on `grid`, applying falling-sand rules.
///
/// Returns `true` if any voxel moved during the tick.
pub fn tick(grid: &mut Grid) -> bool {
    grid.moved.fill(false);
    let mut changed = false;

    for y in 0..GRID_SIZE {
        for z in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                if grid.get(x, y, z) != Material::Sand {
                    continue;
                }
                let idx = Grid::index(x, y, z);
                if grid.moved[idx] {
                    continue;
                }

                // 1. Straight down.
                if y > 0 {
                    let ny = y - 1;
                    let below_idx = Grid::index(x, ny, z);
                    if grid.cells[below_idx] == Material::Air && !grid.moved[below_idx] {
                        grid.cells[idx] = Material::Air;
                        grid.cells[below_idx] = Material::Sand;
                        grid.moved[below_idx] = true;
                        changed = true;
                        continue;
                    }

                    // 2. Down-diagonals (N, S, E, W).
                    let diagonals: [(isize, isize); 4] = [
                        (0, -1), // North
                        (0, 1),  // South
                        (1, 0),  // East
                        (-1, 0), // West
                    ];
                    for (dx, dz) in diagonals {
                        let nx = x as isize + dx;
                        let nz = z as isize + dz;
                        if nx < 0 || nz < 0 {
                            continue;
                        }
                        let nx = nx as usize;
                        let nz = nz as usize;
                        if !Grid::in_bounds(nx, ny, nz) {
                            continue;
                        }
                        let diag_idx = Grid::index(nx, ny, nz);
                        if grid.cells[diag_idx] == Material::Air && !grid.moved[diag_idx] {
                            grid.cells[idx] = Material::Air;
                            grid.cells[diag_idx] = Material::Sand;
                            grid.moved[diag_idx] = true;
                            changed = true;
                            break;
                        }
                    }
                }
            }
        }
    }

    changed
}

impl Grid {
    /// Convenience wrapper around [`tick`].
    pub fn tick(&mut self) -> bool {
        tick(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_variants_are_distinct() {
        assert_ne!(Material::Air, Material::Sand);
        assert_ne!(Material::Sand, Material::Stone);
        assert_ne!(Material::Air, Material::Stone);
    }

    #[test]
    fn material_default_is_air() {
        assert_eq!(Material::default(), Material::Air);
    }

    #[test]
    fn grid_size_is_64_cubed() {
        assert_eq!(GRID_SIZE, 64);
        assert_eq!(GRID_VOLUME, 64 * 64 * 64);
        let grid = Grid::new();
        assert_eq!(grid.len(), 64 * 64 * 64);
        assert_eq!(grid.cells.len(), 64 * 64 * 64);
        assert_eq!(grid.moved.len(), 64 * 64 * 64);
    }

    #[test]
    fn grid_defaults_to_air() {
        let grid = Grid::new();
        for m in grid.cells.iter() {
            assert_eq!(*m, Material::Air);
        }
        for &m in grid.iter() {
            assert_eq!(m, Material::Air);
        }
    }

    #[test]
    fn grid_set_get_roundtrip() {
        let mut grid = Grid::new();
        grid.set(1, 2, 3, Material::Sand);
        assert_eq!(grid.get(1, 2, 3), Material::Sand);
        assert_eq!(grid[(1, 2, 3)], Material::Sand);
        assert_eq!(grid[[1, 2, 3]], Material::Sand);
        assert_eq!(grid[Grid::index(1, 2, 3)], Material::Sand);
        assert_eq!(grid.get(0, 0, 0), Material::Air);
    }

    #[test]
    fn grid_index_is_in_bounds() {
        assert!(Grid::in_bounds(0, 0, 0));
        assert!(Grid::in_bounds(63, 63, 63));
        assert!(!Grid::in_bounds(64, 0, 0));
        assert!(!Grid::in_bounds(0, 64, 0));
        assert!(!Grid::in_bounds(0, 0, 64));
    }

    #[test]
    fn grid_clear_resets() {
        let mut grid = Grid::new();
        grid.set(0, 0, 0, Material::Stone);
        grid.moved[0] = true;
        grid.clear();
        assert_eq!(grid.get(0, 0, 0), Material::Air);
        assert!(!grid.moved[0]);
    }

    #[test]
    fn sand_falls_down_into_air() {
        let mut grid = Grid::new();
        grid.set(1, 1, 1, Material::Sand);
        let changed = tick(&mut grid);
        assert!(changed);
        assert_eq!(grid.get(1, 1, 1), Material::Air);
        assert_eq!(grid.get(1, 0, 1), Material::Sand);
    }

    #[test]
    fn sand_stays_at_floor() {
        let mut grid = Grid::new();
        grid.set(1, 0, 1, Material::Sand);
        let changed = tick(&mut grid);
        assert!(!changed);
        assert_eq!(grid.get(1, 0, 1), Material::Sand);
    }

    #[test]
    fn sand_slides_down_diagonal_when_blocked() {
        let mut grid = Grid::new();
        // block below
        grid.set(1, 0, 1, Material::Stone);
        grid.set(1, 1, 1, Material::Sand);
        // air to the east diagonal
        let changed = tick(&mut grid);
        assert!(changed);
        assert_eq!(grid.get(1, 1, 1), Material::Air);
        // sand moved to one of the down-diagonals
        let moved = (0..GRID_SIZE).any(|x| {
            (0..GRID_SIZE).any(|z| grid.get(x, 0, z) == Material::Sand && !(x == 1 && z == 1))
        });
        assert!(moved);
    }

    #[test]
    fn sand_stays_when_no_move_possible() {
        let mut grid = Grid::new();
        grid.set(1, 1, 1, Material::Sand);
        // surround below and all down-diagonals with stone
        grid.set(1, 0, 1, Material::Stone);
        for (dx, dz) in [(0isize, -1isize), (0, 1), (1, 0), (-1, 0)] {
            let x = (1 as isize + dx) as usize;
            let z = (1 as isize + dz) as usize;
            grid.set(x, 0, z, Material::Stone);
        }
        let changed = tick(&mut grid);
        assert!(!changed);
        assert_eq!(grid.get(1, 1, 1), Material::Sand);
    }

    #[test]
    fn stone_and_air_never_moved() {
        let mut grid = Grid::new();
        grid.set(2, 2, 2, Material::Stone);
        grid.set(3, 3, 3, Material::Air);
        let before_stone = grid.get(2, 2, 2);
        let before_air = grid.get(3, 3, 3);
        tick(&mut grid);
        assert_eq!(grid.get(2, 2, 2), before_stone);
        assert_eq!(grid.get(3, 3, 3), before_air);
    }

    #[test]
    fn grid_tick_method_works() {
        let mut grid = Grid::new();
        grid.set(0, 1, 0, Material::Sand);
        assert!(grid.tick());
        assert_eq!(grid.get(0, 0, 0), Material::Sand);
    }
}