<p align="center">
  <img src="assets/icon.svg" width="96" alt="Raycaster icon"/>
</p>

<h1 align="center">Ferrocast</h1>

<p align="center">
  A Doom-style 3D engine in <strong>~200 lines of Rust</strong>.<br/>
  No game engine &nbsp;·&nbsp; no assets &nbsp;·&nbsp; just math.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/deps-minifb%20%2B%20cpal-blue" alt="deps"/>
  <img src="https://img.shields.io/badge/binary-%3C100%20KB-brightgreen" alt="size"/>
  <img src="https://img.shields.io/badge/license-MIT-lightgrey" alt="MIT"/>
</p>

---

## What is this?

A from-scratch first-person 3D renderer built on the **DDA (Digital Differential Analysis) raycasting** algorithm — the same technique that powered Wolfenstein 3D (1992) and directly inspired early Doom.

No meshes, no OpenGL, no textures loaded from disk. The "3D" is a carefully crafted illusion: the world is a flat 2D grid, and for each pixel column on screen a single ray is cast to find the wall distance and determine the height of that slice.

## Features

- First-person 3D rendering via DDA raycasting
- 4 wall types with distinct colors (brown / blue / green / yellow)
- N/S vs E/W shading — a free directional light, no GPU needed
- Collision detection against walls
- Jump mechanic with physics (gravity + vertical velocity)
- Procedural audio — footsteps, jump, wall collision (no audio files)
- Minimap overlay (top-left corner)
- Framerate-independent movement via delta-time
- FPS counter in the window title
- Single `main.rs` file — the entire engine in ~200 lines
- Release binary around **60 KB** (macOS), no system dependencies

---

## How the algorithm works

```
Top-down view:                Screen result:

  ┌───┬───┬───┬───┐           ┌────────────────────┐
  │   │   │   │   │           │      c e i l i n g  │
  │   │   │   │░░░│           │   ░░░░░░░░░░░░░░░   │ ← wall slices
  │ P─┼───┼───►░░░│           │   ░░░░░░░░░░░░░░░   │   height ∝ 1/dist
  │   │   │   │░░░│           │         f l o o r   │
  └───┴───┴───┴───┘           └────────────────────┘
        ray →   wall hit
```

**Step by step, for each screen column `x`:**

1. **Camera mapping** — convert `x` to a value in `[-1, +1]` along the camera plane (controls FOV).
2. **Ray direction** — sum the player's look direction and the camera offset.
3. **DDA stepping** — advance through grid cells one boundary at a time, comparing how far the ray travels in x vs y to decide which cell edge to cross next.
4. **Perpendicular distance** — computed without the full Euclidean length to avoid the fisheye distortion you'd otherwise get.
5. **Wall slice height** — `SCREEN_HEIGHT / perp_dist`. Close wall → tall slice. Far wall → short slice.
6. **Shading** — N/S-facing walls are rendered at 50% brightness, creating a cheap but convincing ambient shadow.

---

## Controls

| Key       | Action        |
| --------- | ------------- |
| `W` / `↑` | Move forward  |
| `S` / `↓` | Move backward |
| `A` / `←` | Rotate left   |
| `D` / `→` | Rotate right  |
| `Space`   | Jump          |
| `Esc`     | Quit          |

---

## Map

The world is a hardcoded 16×16 grid. Edit `MAP` in `src/main.rs` to design your own levels.

```
################
#..............#
#.@............#  ←  player spawn (2.5, 2.5), looking east
#..............#
#...BBB..GGG...#
#...B.B..G.G...#
#...B....G.G...#
#........GGG...#
#..............#
#...YYYYYY.....#
#...Y....Y.....#
#...Y....Y.....#
#...YY.YYY.....#
#..............#
#..............#
################

  #  outer wall (brown)     B  room A (blue)
  G  room B (green)         Y  room C (yellow, open at south)
```

---

## Install & Run

### Prerequisites

Only **Rust** is required — no system libraries.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Run

```bash
git clone https://github.com/yourusername/ferrocast
cargo run --release --target "$(rustc -vV | sed -n 's/^host: //p')"
```

The explicit `--target` is required: the project rebuilds the standard library
from source (`-Zbuild-std`, see below), and Cargo only allows that for an
explicit target. `rustup` picks up the pinned nightly toolchain automatically
on first build (`rust-toolchain.toml`).

First build compiles `std`, `minifb` and `cpal` (~1 minute). Subsequent builds are fast.

### How the binary stays small

- `Cargo.toml` → `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`
- `.cargo/config.toml` → `-Zbuild-std` rebuilds `std` from source with `optimize_for_size`
- `-Cpanic=immediate-abort` → panics become a plain trap: no unwinding, no panic messages, no `core::fmt` machinery
- `-Zlocation-detail=none` / `-Zfmt-debug=none` → strips file/line panic metadata and `#[derive(Debug)]` bodies

```bash
ls -lh target/<triple>/release/ferrocast   # → ~60 KB on macOS (was ~320 KB on stable defaults)
```

---

## Project structure

```
ferrocast/
├── Cargo.toml             # two dependencies: minifb, cpal
├── rust-toolchain.toml    # pins nightly (needed for -Zbuild-std)
├── .cargo/config.toml     # size-oriented build flags
├── assets/
│   └── icon.svg           # project icon (SVG, scalable)
└── src/
    └── main.rs            # ~200 lines — the entire engine
```

---

## License

MIT — do whatever you want with it.
