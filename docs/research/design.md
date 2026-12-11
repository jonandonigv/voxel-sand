# voxel-sand — Design Document

## Goal
Build a 3D falling-sand voxel simulation in Rust using wgpu, with an eye toward writing a blog post/essay about the process. Primary purpose is learning Rust graphics/systems; shipping polish is secondary.

## Project location
`/Users/jonandoni/dev/sandbox/voxel-sand` (Rust binary crate, edition 2024).

## Chosen idea
**F — 3D cellular automata / falling-sand simulation in voxels.** v1 scope: falling sand only (granular sand + stone + air); fluids/reactions deferred.

## Core decisions

- **Grid:** 64^3 dense array of `Material { Air, Sand, Stone }`.
- **Simulation:** falling sand only; fixed 30 Hz tick; walls + floor, open top (box boundary).
- **Spawn/interaction:** mouse (left = sand, right = stone), drag to paint; keys switch material.
- **Rendering:** wgpu; instanced cubes (one cube mesh + instance buffer); orbit camera; simple directional lighting.
- **Dependencies:** wgpu, winit, glam, bytemuck, pollster.

## Simulation rules (v1)

- Gravity: -Y.
- Per sim tick, iterate voxels bottom-up (y from 0 to 63).
- For each Sand voxel, in order of preference:
  1. If the voxel below is Air → move down.
  2. Else try each of 4 down-diagonal neighbors (N/S/E/W, y-1) → move into the first that is Air.
  3. Else stay put (granular pile, angle of repose).
- Update is in-place with a `moved` flag per voxel to prevent a voxel being processed twice in one tick.
- Stone and Air are never moved.
- Boundary: Sand at the floor or walls cannot leave the grid; moves that would exit are skipped.
- Open top: Sand may be spawned in the top layer; if the top layer is full the spawn is ignored.

## First milestone
Window opens; orbit camera; render a pre-filled pile + spawn sand with mouse; simulation settles.

## Rendering pipeline (v1)

- Windowing: winit.
- Graphics API: wgpu (Metal backend on macOS).
- Shader language: WGSL.
- Mesh: one cube (8 vertices, 36 indices) with position + normal.
- Instance buffer: position (vec3) + color (vec4 f32), rebuilt on sim tick.
- Camera: perspective projection; orbit controls (drag to orbit, scroll to zoom); view-proj in a uniform buffer.
- Lighting: simple diffuse (directional + ambient) using vertex normals.
- Depth buffer: enabled.
- Clear color: dark gray.

## Rendering backend rationale
wgpu chosen over SDL2 software / OpenGL / Bevy: modern, safe, cross-platform (Metal/Vulkan/DX12/WebGPU), Rust-native, best fit for a new project with compute potential later.

## Deferred / future
- Water/fluids, reactions (fire/smoke/gas).
- Greedy meshing optimization.
- GPU compute simulation.
- Larger grids / chunking.
- Blog post/essay write-up.

## Module layout (v1)

Single crate with modules:
- `main.rs` — entry + run.
- `app.rs` — App state + main loop (owns Grid, Camera, InputState, Renderer, Timing, dirty flag).
- `sim.rs` — Grid, Material, tick() (returns bool changed).
- `render.rs` — Renderer coordinating pipelines, buffers, draw.
- `mesh.rs` — cube mesh (vertices/indices).
- `buffer.rs` — GPU buffer helpers (vertex/instance/uniform).
- `shader.rs` — WGSL shader sources.
- `camera.rs` — Camera + orbit controls + matrices.
- `input.rs` — InputState.
- `raycast.rs` — mouse ray → grid voxel picking.

## Data flow (v1)

1. Input events update InputState.
2. If mouse pressed, raycast.rs picks a target voxel; app spawns material into the Grid.
3. Accumulate time; when >= 1/30s, call sim::tick(&mut grid) → (changed). If changed, set `dirty = true`.
4. If dirty, Renderer rebuilds instance buffer from grid; clear dirty.
5. Render frame: camera matrices → uniform buffer; draw instanced cubes with depth.

## Performance & limits (v1)

- Target: 60 FPS render with 64^3 grid; simulation at fixed 30 Hz.
- Grid memory: ~262k cells (Material as u8) ≈ 262 KB plus a `moved` flag array ≈ 262 KB.
- Instance buffer: up to 262k instances × (vec3 + vec4 = 28 bytes) ≈ 7.3 MB, rebuilt on dirty ticks.
- Sim cost: ~7.8M cell-visits/sec at 30 Hz — trivial for a single CPU thread.
- Render cost: one draw call, 262k instances; well within GPU limits on Metal.
- Rebuild cost: ~7 MB upload at up to 30 Hz ≈ 210 MB/s — acceptable; reuse a preallocated Vec/buffer to avoid per-tick allocation.
- Scaling: 128^3 (2M cells) is the next step (~58 MB instance buffer); 256^3 is out of scope for v1.
- Mouse picking: voxel DDA traversal of at most 64 steps.

## Notes
- Collaborative build (agent + user).
- User is learning Rust (systems focus); keep unsafe/async internals out of scope where possible.
