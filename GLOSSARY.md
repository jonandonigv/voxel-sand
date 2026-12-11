# voxel-sand

A 3D falling-sand voxel simulation built in Rust with wgpu.

## Language

**Voxel**:
A single cubic cell in the grid, identified by its (x, y, z) position. It holds exactly one Material.
_Avoid_: cell, cube, block

**Material**:
The kind of stuff a voxel can be: Air, Sand, or Stone.
_Avoid_: block type, tile, element

**Grid**:
The dense 64×64×64 array of voxels that is the entire simulation world.
_Avoid_: world, map, level

**Air**:
The empty material; a voxel with no matter in it.

**Sand**:
A granular material that falls downward and piles up.

**Stone**:
A solid, immovable material.

**Instance**:
One GPU draw instance representing a single visible (non-Air) voxel: its world position and color.
_Avoid_: sprite, quad

**Sim tick**:
One fixed 30 Hz simulation step in which the grid is updated.
_Avoid_: frame, update

**Render frame**:
One 60 Hz draw of the current grid to the screen.
_Avoid_: tick, frame (ambiguous)

**World space**:
Coordinates in the rendered scene; the grid is centered at the origin.

**Grid space**:
Integer (x, y, z) indices into the Grid, ranging 0..64 per axis.
