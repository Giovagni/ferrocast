use sdl2::audio::{AudioQueue, AudioSpecDesired};
use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use std::time::Instant;

const W: u32 = 800;
const H: u32 = 600;

#[rustfmt::skip]
const MAP: [[u8; 16]; 16] = [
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

// Sine sweep f0→f1, exponential decay — decay=1.5 ≈ soft, decay=6 = sharp thud.
fn pcm(f0: f32, f1: f32, ms: u32, vol: f32, decay: f32) -> Vec<f32> {
    let n = (44100 * ms / 1000) as usize;
    (0..n).map(|i| {
        let p = i as f32 / n as f32;
        ((i as f32 / 44100.0) * (f0 + (f1 - f0) * p) * std::f32::consts::TAU).sin()
            * vol * (-p * decay).exp()
    }).collect()
}

// Two harmonics (75 Hz + 225 Hz) with fast exponential decay → stony thud.
fn knock() -> Vec<f32> {
    let a = pcm(75.0, 75.0, 90, 0.21, 6.0);
    pcm(225.0, 225.0, 90, 0.09, 6.0).into_iter().zip(a).map(|(x, y)| x + y).collect()
}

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
    dx: f64, dy: f64,
    px: f64, py: f64,
    z: f64, vz: f64,
}

impl Player {
    fn new() -> Self {
        Self { x: 2.5, y: 2.5, dx: 1.0, dy: 0.0, px: 0.0, py: 0.66, z: 0.0, vz: 0.0 }
    }
    fn walk(&mut self, spd: f64) -> bool {
        let (nx, ny) = (self.x + self.dx * spd, self.y + self.dy * spd);
        let mut hit = false;
        if MAP[self.y as usize][nx as usize] == 0 { self.x = nx; } else { hit = true; }
        if MAP[ny as usize][self.x as usize] == 0 { self.y = ny; } else { hit = true; }
        hit
    }
    fn rotate(&mut self, a: f64) {
        let (c, s, dx, px) = (a.cos(), a.sin(), self.dx, self.px);
        self.dx = dx * c - self.dy * s; self.dy = dx * s + self.dy * c;
        self.px = px * c - self.py * s; self.py = px * s + self.py * c;
    }
    fn jump(&mut self) { if self.z == 0.0 { self.vz = 3.5; } }
    fn update_z(&mut self, dt: f64) {
        self.vz -= 10.0 * dt;
        self.z = (self.z + self.vz * dt).max(0.0);
        if self.z == 0.0 { self.vz = 0.0; }
    }
}

fn render(canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, p: &Player) {
    let (sw, sh) = (W as i32, H as i32);
    let hz = (sh / 2 + (p.z * sh as f64 * 0.5) as i32).clamp(0, sh);

    canvas.set_draw_color(Color::RGB(30, 30, 70));
    canvas.fill_rect(Rect::new(0, 0, W, hz as u32)).unwrap();
    canvas.set_draw_color(Color::RGB(60, 50, 35));
    canvas.fill_rect(Rect::new(0, hz, W, (sh - hz) as u32)).unwrap();

    for col in 0..sw {
        let cam = 2.0 * col as f64 / sw as f64 - 1.0;
        let (rdx, rdy) = (p.dx + p.px * cam, p.dy + p.py * cam);
        let (mut mx, mut my) = (p.x as i32, p.y as i32);
        let ddx = if rdx == 0.0 { f64::INFINITY } else { (1.0 / rdx).abs() };
        let ddy = if rdy == 0.0 { f64::INFINITY } else { (1.0 / rdy).abs() };
        let (sx, mut sdx) = if rdx < 0.0 { (-1, (p.x - mx as f64) * ddx) } else { (1, (mx as f64 + 1.0 - p.x) * ddx) };
        let (sy, mut sdy) = if rdy < 0.0 { (-1, (p.y - my as f64) * ddy) } else { (1, (my as f64 + 1.0 - p.y) * ddy) };
        let ns = loop {
            if sdx < sdy { sdx += ddx; mx += sx; if MAP[my as usize][mx as usize] > 0 { break false; } }
            else         { sdy += ddy; my += sy; if MAP[my as usize][mx as usize] > 0 { break true;  } }
        };
        let h = (sh as f64 / (if !ns { sdx - ddx } else { sdy - ddy })) as i32;
        canvas.set_draw_color(wall_color(MAP[my as usize][mx as usize], ns));
        canvas.draw_line(Point::new(col, (hz - h / 2).max(0)), Point::new(col, (hz + h / 2).min(sh - 1))).unwrap();
    }

    for (row, tiles) in MAP.iter().enumerate() {
        for (col, &tile) in tiles.iter().enumerate() {
            canvas.set_draw_color(if tile > 0 { wall_color(tile, false) } else { Color::RGB(15, 15, 15) });
            canvas.fill_rect(Rect::new(col as i32 * 6, row as i32 * 6, 6, 6)).unwrap();
        }
    }
    canvas.set_draw_color(Color::RGB(255, 230, 0));
    canvas.fill_rect(Rect::new((p.x * 6.0) as i32 - 1, (p.y * 6.0) as i32 - 1, 3, 3)).unwrap();
}

fn main() {
    let sdl = sdl2::init().unwrap();
    let window = sdl.video().unwrap()
        .window("Ferrocast | WASD / Arrows = move | Space = jump | Esc = quit", W, H)
        .position_centered().build().unwrap();
    let mut canvas = window.into_canvas().present_vsync().build().unwrap();
    let mut events = sdl.event_pump().unwrap();

    let audio: AudioQueue<f32> = sdl.audio().unwrap()
        .open_queue(None, &AudioSpecDesired { freq: Some(44100), channels: Some(1), samples: None })
        .unwrap();
    audio.resume();

    let mut player = Player::new();
    let (mut last, mut fps_t) = (Instant::now(), Instant::now());
    let (mut fps_n, mut step_t, mut knock_t) = (0u32, 0.35f64, 0.5f64);

    'game: loop {
        let dt = last.elapsed().as_secs_f64();
        last = Instant::now();

        for ev in events.poll_iter() {
            if let Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } = ev {
                break 'game;
            }
        }

        let (w, s, a, d, space) = {
            let ks = events.keyboard_state();
            (
                ks.is_scancode_pressed(Scancode::W) || ks.is_scancode_pressed(Scancode::Up),
                ks.is_scancode_pressed(Scancode::S) || ks.is_scancode_pressed(Scancode::Down),
                ks.is_scancode_pressed(Scancode::A) || ks.is_scancode_pressed(Scancode::Left),
                ks.is_scancode_pressed(Scancode::D) || ks.is_scancode_pressed(Scancode::Right),
                ks.is_scancode_pressed(Scancode::Space),
            )
        };
        let (ms, rs) = (3.0 * dt, 2.0 * dt);
        let grounded = player.z == 0.0;
        let mut hit = false;
        if w { if player.walk(ms)  { hit = true; } }
        if s { if player.walk(-ms) { hit = true; } }
        if a { player.rotate(-rs); }
        if d { player.rotate(rs); }
        if space { player.jump(); }
        player.update_z(dt);

        let q = audio.size();
        if (w || s) && !hit {
            step_t += dt;
            if step_t >= 0.35 { step_t = 0.0; if q < 4096 { let _ = audio.queue_audio(&pcm(110.0, 110.0, 70, 0.10, 1.5)); } }
        } else { step_t = 0.35; }
        knock_t += dt;
        if hit && knock_t >= 0.5 && q < 4096 { knock_t = 0.0; let _ = audio.queue_audio(&knock()); }
        if grounded && player.z > 0.0 { let _ = audio.queue_audio(&pcm(220.0, 550.0, 110, 0.22, 1.5)); }

        canvas.set_draw_color(Color::BLACK);
        canvas.clear();
        render(&mut canvas, &player);
        canvas.present();

        fps_n += 1;
        if fps_t.elapsed().as_secs() >= 1 {
            // Write FPS digits directly into a byte array — avoids format! and std::fmt overhead.
            let f = fps_n.min(999);
            let mut t = *b"Ferrocast | 000 FPS | WASD/Arrows | Space=jump | Esc";
            t[12] = b'0' + (f / 100) as u8;
            t[13] = b'0' + ((f / 10) % 10) as u8;
            t[14] = b'0' + (f % 10) as u8;
            // SAFETY: all bytes are ASCII
            canvas.window_mut().set_title(unsafe { std::str::from_utf8_unchecked(&t) }).unwrap();
            fps_n = 0;
            fps_t = Instant::now();
        }
    }
}
