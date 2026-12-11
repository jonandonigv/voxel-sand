# Use wgpu as the rendering backend

Context: this is a new voxel project with no existing renderer, and the developer already has experience with SDL2 + OpenGL (rdoom). We chose wgpu over SDL2 software, OpenGL (gl crate), and Bevy.

Decision: use wgpu as the sole rendering backend for voxel-sand.

Reasons: wgpu is modern, safe, cross-platform (Metal/Vulkan/DX12/WebGPU), and Rust-native; it also leaves a path to GPU compute for the simulation later. OpenGL would have been familiar but is an older API; SDL2 software is too slow for dense voxel grids; Bevy's high-level abstractions would hide the low-level graphics learning this project exists for.
