# Render voxels as instanced cubes in v1

Context: a 64^3 grid can contain up to ~262k visible voxels; we need a rendering representation for v1.

Decision: render each visible (non-Air) voxel as one instance of a single cube mesh, using an instance buffer (position + color) rebuilt when the grid changes.

Reasons: instanced cubes are simple, correct, and fast enough for tens of thousands of voxels, and they keep the code focused on the simulation. Greedy meshing (merging faces) is deferred because it adds substantial complexity for a benefit only visible at much larger scales; point sprites were rejected because they read as a point cloud rather than chunky voxels.
