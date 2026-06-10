use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use minifb::{Key, Window, WindowOptions};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Instant;

const W: usize = 800;
const H: usize = 600;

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
    pcm(75.0, 75.0, 90, 0.21, 6.0).iter().zip(pcm(225.0, 225.0, 90, 0.09, 6.0)).map(|(x, y)| x + y).collect()
}

// 0x00RRGGBB, indexed by tile id. Dark variant halves each channel.
const COLORS: [u32; 5] = [0xA0A0A0, 0xB45A28, 0x2878C8, 0x28B450, 0xC8B428];

fn wall_color(tile: u8, dark: bool) -> u32 {
    let c = COLORS[tile as usize];
    if dark { (c >> 1) & 0x7F7F7F } else { c }
}

fn fill_rect(buf: &mut [u32], x: i32, y: i32, w: i32, h: i32, color: u32) {
    for row in y.max(0)..(y + h).min(H as i32) {
        for col in x.max(0)..(x + w).min(W as i32) {
            buf[row as usize * W + col as usize] = color;
        }
    }
}

fn draw_vline(buf: &mut [u32], x: i32, y0: i32, y1: i32, color: u32) {
    for y in y0.max(0)..=y1.min(H as i32 - 1) {
        buf[y as usize * W + x as usize] = color;
    }
}

struct Player {
    x: f64, y: f64,
    dx: f64, dy: f64,
    px: f64, py: f64,
    z: f64, vz: f64,
}

impl Player {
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

fn render(buf: &mut [u32], p: &Player) {
    let (sw, sh) = (W as i32, H as i32);
    let hz = (sh / 2 + (p.z * sh as f64 * 0.5) as i32).clamp(0, sh);

    fill_rect(buf, 0, 0, sw, hz, 0x1E1E46);
    fill_rect(buf, 0, hz, sw, sh - hz, 0x3C3223);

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
        draw_vline(buf, col, (hz - h / 2).max(0), (hz + h / 2).min(sh - 1), wall_color(MAP[my as usize][mx as usize], ns));
    }

    for (row, tiles) in MAP.iter().enumerate() {
        for (col, &tile) in tiles.iter().enumerate() {
            fill_rect(buf, col as i32 * 6, row as i32 * 6, 6, 6,
                if tile > 0 { wall_color(tile, false) } else { 0x0F0F0F });
        }
    }
    fill_rect(buf, (p.x * 6.0) as i32 - 1, (p.y * 6.0) as i32 - 1, 3, 3, 0xFFE600);
}

fn main() {
    let mut window = Window::new(
        "Ferrocast | WASD / Arrows = move | Space = jump | Esc = quit",
        W, H, WindowOptions::default(),
    ).unwrap();
    window.set_target_fps(60);

    let host = cpal::default_host();
    let device = host.default_output_device().unwrap();
    let config = cpal::StreamConfig {
        channels: 1,
        sample_rate: cpal::SampleRate(44100),
        buffer_size: cpal::BufferSize::Default,
    };
    let audio_buf: Arc<Mutex<VecDeque<f32>>> = Arc::new(Mutex::new(VecDeque::new()));
    let audio_cb = audio_buf.clone();
    let _stream = device.build_output_stream(
        &config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut q = audio_cb.lock().unwrap();
            for s in data.iter_mut() { *s = q.pop_front().unwrap_or(0.0); }
        },
        |_| {},
        None,
    ).unwrap();
    _stream.play().unwrap();

    let mut buf = vec![0u32; W * H];
    let mut player = Player { x: 2.5, y: 2.5, dx: 1.0, dy: 0.0, px: 0.0, py: 0.66, z: 0.0, vz: 0.0 };
    let (mut last, mut fps_t) = (Instant::now(), Instant::now());
    let (mut fps_n, mut step_t, mut knock_t) = (0u32, 0.35f64, 0.5f64);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let dt = last.elapsed().as_secs_f64();
        last = Instant::now();

        let [w, s, a, d] = [[Key::W, Key::Up], [Key::S, Key::Down], [Key::A, Key::Left], [Key::D, Key::Right]]
            .map(|ks| ks.iter().any(|&k| window.is_key_down(k)));

        let (ms, rs) = (3.0 * dt, 2.0 * dt);
        let grounded = player.z == 0.0;
        let mut hit = w && player.walk(ms);
        hit |= s && player.walk(-ms);
        if a { player.rotate(-rs); }
        if d { player.rotate(rs); }
        if window.is_key_down(Key::Space) { player.jump(); }
        player.update_z(dt);

        {
            let mut q = audio_buf.lock().unwrap();
            if (w || s) && !hit {
                step_t += dt;
                if step_t >= 0.35 && q.len() < 4096 { step_t = 0.0; q.extend(pcm(110.0, 110.0, 70, 0.10, 1.5)); }
            } else { step_t = 0.35; }
            knock_t += dt;
            if hit && knock_t >= 0.5 && q.len() < 4096 { knock_t = 0.0; q.extend(knock()); }
            if grounded && player.z > 0.0 { q.extend(pcm(220.0, 550.0, 110, 0.22, 1.5)); }
        }

        render(&mut buf, &player);
        window.update_with_buffer(&buf, W, H).unwrap();

        fps_n += 1;
        if fps_t.elapsed().as_secs() >= 1 {
            // Write FPS digits directly into a byte array — avoids format! and std::fmt overhead.
            let f = fps_n.min(999);
            let mut t = *b"Ferrocast | 000 FPS | WASD/Arrows | Space=jump | Esc";
            t[12] = b'0' + (f / 100) as u8;
            t[13] = b'0' + ((f / 10) % 10) as u8;
            t[14] = b'0' + (f % 10) as u8;
            // SAFETY: all bytes are ASCII
            window.set_title(unsafe { std::str::from_utf8_unchecked(&t) });
            fps_n = 0;
            fps_t = Instant::now();
        }
    }
}
