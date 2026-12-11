# Voxel representation: dense 64^3 array

Context: The grid is 64^3 voxels; we need a representation for v1.

Decision: Use a dense 64×64×64 array of `Material` plus a parallel `moved` flag array.

Reasons: Simplicity, predictable memory (~262 KB), fast random access, and small scope. Sparse/chunked representations are deferred until larger grids are needed.
