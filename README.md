# voxel-sand

A 3D falling-sand voxel simulation built in Rust with [wgpu](https://wgpu.rs/).

Sand grains fall under gravity, pile up with an angle of repose, and settle against
immovable stone, all rendered as instanced cubes with simple directional lighting.
The simulation runs at a fixed 30 Hz tick while rendering at 60 FPS.

## Features

- 64×64×64 dense voxel grid of `Air`, `Sand`, and `Stone`
- Falling-sand cellular automaton: sand falls straight down, then tries the four
  down-diagonals, otherwise stays put
- Orbit camera (drag to orbit, scroll to zoom)
- Mouse painting: left button spawns the active material, right button spawns stone;
  drag to paint
- Material keys: `1`/`s` Sand, `2`/`t`/`d` Stone
- Rebuilt instance buffer on dirty ticks (no per-frame reallocation of the mesh)

## Building and running

Requires a recent Rust toolchain (edition 2024) and a GPU with Metal/Vulkan/DX12 support.

```sh
cargo run --release
```

On macOS the Metal backend is used by default.

## Controls

| Input | Action |
| --- | --- |
| Left mouse drag | Paint the active material (default: Sand) |
| Right mouse drag | Paint Stone |
| Middle mouse drag | Orbit camera |
| Scroll wheel | Zoom |
| `1` / `s` | Select Sand |
| `2` / `t` / `d` | Select Stone |

## Project layout

```
src/
  main.rs      entry point
  app.rs       application state + main loop
  sim.rs       Grid, Material, tick()
  render.rs    renderer, pipelines, buffers
  mesh.rs      cube mesh (vertices/indices)
  buffer.rs    GPU buffer helpers
  shader.rs    WGSL shader sources
  camera.rs    camera + orbit controls + matrices
  input.rs     input state
  raycast.rs   mouse ray → voxel picking
```

## Design

See `docs/research/design.md` for the full design, `GLOSSARY.md` for vocabulary, and
`docs/adr/` for architectural decisions.

## License

MIT — see [LICENSE](LICENSE).
