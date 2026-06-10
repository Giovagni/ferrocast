<p align="center">
  <img src="assets/icon.svg" width="96" alt="Raycaster icon"/>
</p>

<h1 align="center">Ferrocast</h1>

<p align="center">
  A Doom-style 3D engine in <strong>~140 lines of Rust</strong>.<br/>
  No game engine &nbsp;·&nbsp; no assets &nbsp;·&nbsp; just math.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/SDL2-2.x-005BBB" alt="SDL2"/>
  <img src="https://img.shields.io/badge/binary-%3C300%20KB-brightgreen" alt="size"/>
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
- Single `main.rs` file — the entire engine in one place
- Release binary under **300 KB**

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

| What                     | How                                                                                             |
| ------------------------ | ----------------------------------------------------------------------------------------------- |
| **Rust**                 | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh`                               |
| **SDL2** (macOS)         | `brew install sdl2` — if linking still fails, run `cargo clean && cargo run`                    |
| **SDL2** (Ubuntu/Debian) | `sudo apt install libsdl2-dev`                                                                  |
| **SDL2** (Windows)       | Add `features = ["bundled"]` to `Cargo.toml` — Cargo compiles SDL2 from source, no manual setup |

### Run

```bash
git clone https://github.com/yourusername/ferrocast
cargo run
```

First build takes ~1–2 minutes (SDL2 bindings compile). Subsequent builds are fast.

### Release build

```bash
cargo build --release
./target/release/ferrocast

# Check binary size
ls -lh target/release/ferrocast   # → ~280 KB stripped on macOS/Linux
```

The `[profile.release]` in `Cargo.toml` sets `opt-level = "z"`, `lto = true`, and `strip = true` to squeeze the binary as small as possible.

To go further, compress the binary with **UPX** (~50% reduction):

```bash
brew install upx          # macOS
upx --best target/release/ferrocast   # → ~130 KB
```

---

## Project structure

```
raycaster/
├── Cargo.toml        # one dependency: sdl2
├── build.rs          # tells the linker where Homebrew installs SDL2
├── assets/
│   └── icon.svg      # project icon (SVG, scalable)
└── src/
    └── main.rs       # ~140 lines — the entire engine
```

---

## License

MIT — do whatever you want with it.
