use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use std::time::Instant;

const W: u32 = 800;
const H: u32 = 600;
const MAP_N: usize = 16;

// 0 = empty, 1-4 = wall types (different colors)
#[rustfmt::skip]
const MAP: [[u8; MAP_N]; MAP_N] = [
    [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,2,2,2,0,0,3,3,3,0,0,0,1],
    [1,0,0,0,2,0,2,0,0,3,0,3,0,0,0,1],
    [1,0,0,0,2,0,0,0,0,3,0,3,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,3,3,3,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,4,4,4,4,4,4,0,0,0,0,0,1],
    [1,0,0,0,4,0,0,0,0,4,0,0,0,0,0,1],
    [1,0,0,0,4,0,0,0,0,4,0,0,0,0,0,1],
    [1,0,0,0,4,4,0,4,4,4,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
];

fn wall_color(tile: u8, dark: bool) -> Color {
    let (r, g, b): (u8, u8, u8) = match tile {
        1 => (180, 90, 40),
        2 => (40, 120, 200),
        3 => (40, 180, 80),
        4 => (200, 180, 40),
        _ => (160, 160, 160),
    };
    if dark { Color::RGB(r / 2, g / 2, b / 2) } else { Color::RGB(r, g, b) }
}

struct Player {
    x: f64, y: f64,
    dx: f64, dy: f64,   // direction vector
    px: f64, py: f64,   // camera plane (perpendicular to dir, controls FOV ~66°)
    z: f64,             // camera height: 0.0 = ground
    vz: f64,            // vertical velocity
}

impl Player {
    fn new() -> Self {
        Self { x: 2.5, y: 2.5, dx: 1.0, dy: 0.0, px: 0.0, py: 0.66, z: 0.0, vz: 0.0 }
    }

    fn jump(&mut self) {
        if self.z == 0.0 { self.vz = 3.5; }
    }

    fn update_z(&mut self, dt: f64) {
        self.vz -= 10.0 * dt;
        self.z += self.vz * dt;
        if self.z <= 0.0 { self.z = 0.0; self.vz = 0.0; }
    }

    fn walk(&mut self, speed: f64) {
        let nx = self.x + self.dx * speed;
        let ny = self.y + self.dy * speed;
        if MAP[self.y as usize][nx as usize] == 0 { self.x = nx; }
        if MAP[ny as usize][self.x as usize] == 0 { self.y = ny; }
    }

    fn rotate(&mut self, angle: f64) {
        let (c, s) = (angle.cos(), angle.sin());
        let (dx, px) = (self.dx, self.px);
        self.dx = dx * c - self.dy * s;
        self.dy = dx * s + self.dy * c;
        self.px = px * c - self.py * s;
        self.py = px * s + self.py * c;
    }
}

fn render(canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, p: &Player) {
    let (sw, sh) = (W as i32, H as i32);

    // Shift the horizon up/down based on camera height (jump effect)
    let z_offset = (p.z * sh as f64 * 0.5) as i32;
    let horizon = (sh / 2 + z_offset).clamp(0, sh);

    canvas.set_draw_color(Color::RGB(30, 30, 70));
    canvas.fill_rect(Rect::new(0, 0, W, horizon as u32)).unwrap();
    canvas.set_draw_color(Color::RGB(60, 50, 35));
    canvas.fill_rect(Rect::new(0, horizon, W, (sh - horizon) as u32)).unwrap();

    // Cast one ray per screen column using DDA
    for col in 0..sw {
        // Map column to camera plane: -1 (left edge) to +1 (right edge)
        let cam = 2.0 * col as f64 / sw as f64 - 1.0;
        let rdx = p.dx + p.px * cam;
        let rdy = p.dy + p.py * cam;

        let mut mx = p.x as i32;
        let mut my = p.y as i32;

        // Distance ray travels to cross one cell in x or y
        let ddx = if rdx == 0.0 { f64::INFINITY } else { (1.0 / rdx).abs() };
        let ddy = if rdy == 0.0 { f64::INFINITY } else { (1.0 / rdy).abs() };

        let (step_x, mut sdx) = if rdx < 0.0 {
            (-1_i32, (p.x - mx as f64) * ddx)
        } else {
            (1_i32, (mx as f64 + 1.0 - p.x) * ddx)
        };
        let (step_y, mut sdy) = if rdy < 0.0 {
            (-1_i32, (p.y - my as f64) * ddy)
        } else {
            (1_i32, (my as f64 + 1.0 - p.y) * ddy)
        };

        // Step through grid until we hit a wall; break yields the side (N/S vs E/W)
        let ns_side = loop {
            if sdx < sdy {
                sdx += ddx;
                mx += step_x;
                if MAP[my as usize][mx as usize] > 0 { break false; }
            } else {
                sdy += ddy;
                my += step_y;
                if MAP[my as usize][mx as usize] > 0 { break true; }
            }
        };

        // Perpendicular distance prevents fisheye distortion
        let perp = if !ns_side { sdx - ddx } else { sdy - ddy };
        let h = (sh as f64 / perp) as i32;
        let y0 = ((-h / 2) + horizon).max(0);
        let y1 = ((h / 2) + horizon).min(sh - 1);

        canvas.set_draw_color(wall_color(MAP[my as usize][mx as usize], ns_side));
        canvas.draw_line(Point::new(col, y0), Point::new(col, y1)).unwrap();
    }

    // Minimap overlay (top-left corner, 6px per cell)
    for (row, tiles) in MAP.iter().enumerate() {
        for (col, &tile) in tiles.iter().enumerate() {
            let color = if tile > 0 { wall_color(tile, false) } else { Color::RGB(15, 15, 15) };
            canvas.set_draw_color(color);
            canvas.fill_rect(Rect::new(col as i32 * 6, row as i32 * 6, 6, 6)).unwrap();
        }
    }
    // Player dot
    canvas.set_draw_color(Color::RGB(255, 230, 0));
    canvas.fill_rect(Rect::new((p.x * 6.0) as i32 - 1, (p.y * 6.0) as i32 - 1, 3, 3)).unwrap();
}

fn main() {
    let sdl = sdl2::init().unwrap();
    let video = sdl.video().unwrap();
    let window = video
        .window("Raycaster  |  WASD = move  |  Esc = quit", W, H)
        .position_centered()
        .build()
        .unwrap();
    let mut canvas = window.into_canvas().present_vsync().build().unwrap();
    let mut events = sdl.event_pump().unwrap();

    let mut player = Player::new();
    let mut last = Instant::now();
    let mut fps_timer = Instant::now();
    let mut fps_count = 0u32;

    'game: loop {
        let dt = last.elapsed().as_secs_f64();
        last = Instant::now();

        for ev in events.poll_iter() {
            if let Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } = ev {
                break 'game;
            }
        }

        let ks = events.keyboard_state();
        let ms = 3.0 * dt; // movement speed (cells/sec)
        let rs = 2.0 * dt; // rotation speed (rad/sec)
        if ks.is_scancode_pressed(Scancode::W) || ks.is_scancode_pressed(Scancode::Up)    { player.walk(ms); }
        if ks.is_scancode_pressed(Scancode::S) || ks.is_scancode_pressed(Scancode::Down)  { player.walk(-ms); }
        if ks.is_scancode_pressed(Scancode::A) || ks.is_scancode_pressed(Scancode::Left)  { player.rotate(-rs); }
        if ks.is_scancode_pressed(Scancode::D) || ks.is_scancode_pressed(Scancode::Right) { player.rotate(rs); }
        if ks.is_scancode_pressed(Scancode::Space) { player.jump(); }
        player.update_z(dt);

        canvas.set_draw_color(Color::BLACK);
        canvas.clear();
        render(&mut canvas, &player);
        canvas.present();

        fps_count += 1;
        if fps_timer.elapsed().as_secs() >= 1 {
            canvas.window_mut()
                .set_title(&format!("Raycaster  |  {} FPS  |  WASD = move  |  Space = jump  |  Esc = quit", fps_count))
                .unwrap();
            fps_count = 0;
            fps_timer = Instant::now();
        }
    }
}
