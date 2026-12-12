# Coding Standards — voxel-sand

Standards the review axis enforces. Read alongside `GLOSSARY.md` (vocabulary) and `docs/adr/*` (decisions). `AGENTS.md` points here.

## Language & tooling (Rust)

- Format with `cargo fmt` before committing; `cargo fmt --check` must pass.
- `cargo clippy` should be clean (warnings are allowed only with a reason in a comment).
- No speculative aliasing: keep one canonical name per concept; do not add `type X = Y` aliases or `fn foo`/`bar` duplicates. Remove aliases, don't accumulate them.
- Prefer `usize` grid indices; convert to `f32` only at render boundaries.
- No `unwrap()`/`panic!` in hot paths (`tick`, render) without a documented invariant.

## Architecture

- Single crate, modules: `app`, `sim`, `render`, `mesh`, `buffer`, `shader`, `camera`, `input`, `raycast`.
- `App` owns `Grid`, `Camera`, `InputState`, `dirty` flag, preallocated `instances: Vec<Instance>`, and timing (`accumulator`, `last_tick`).
- Data flow per frame: accumulate time → `sim::tick` (set `dirty` if changed) → rebuild instances only if `dirty` → upload camera view-proj → render.
- Reuse the preallocated `Vec` in `rebuild_instances` (clear + push), never allocate a fresh `Vec` per tick.

## Coordinates & conventions

- **Grid space**: integer `(x, y, z)` in `0..64`. `y = 0` is the bottom; gravity moves sand to `y - 1`. See `sim::tick`.
- **World space**: `Grid` maps 1:1 to world units; grid center is not at origin in v1 (voxels at integer coords), camera target defaults to `(32, 32, 32)`.
- **Y-up**: world +Y is up. Projection must be WebGPU/directx convention (Z in `[0, 1]`, Y-up). Do not use the Vulkan projection (Y-down) — it inverts the vertical axis.
- **Camera far plane** must exceed the maximum camera-to-grid distance (camera sits ~138 units out; use `zfar = 500.0`). A far plane below that clips the whole grid to a grey window.

## Simulation

- Iterate voxels bottom-up (`y` from `0` to `63`).
- Sand moves straight down, then to one of 4 down-diagonals (N/S/E/W at `y - 1`), into the first Air cell not already moved this tick.
- Stone and Air are never moved; `moved` flags prevent double-processing within a tick.
- `Grid::set` does not touch `moved`; spawns happen between ticks, so this is safe.

## Rendering

- Instance buffer rebuilt only when `dirty` is true; `App::spawn` sets `dirty` only when a voxel was actually placed.
- `Renderer` uses `Camera`'s view-proj (uniform buffer updated each frame via `set_camera`), never a hardcoded matrix.
- Spawn places material in the last empty cell before a solid hit (or top surface); ignore spawn when the top layer is full.

## Input & picking

- Orbit: drag to orbit, scroll to zoom. Keys `1`/`2` select Sand/Stone (no Air/Stone dead keys).
- Raycast is a pure function of ray + grid; `traverse` must not return the starting voxel when it is solid.

## Testing

- `cargo test` must pass. Unit tests live next to `sim`, `raycast`, `camera`, `buffer`, `mesh`.
- When changing sim rules, update or add tests in `sim::tests` and keep the "sand falls down into air" invariant.

## Review

- Review axis checks Standards (this file) and Spec (`docs/research/design.md` + issue #1).
- Mechanical violations should become linter/pre-commit checks; judgement calls live here.