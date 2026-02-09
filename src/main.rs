use mouse_position::mouse_position::Mouse;

use std::f32::consts::PI;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub struct Tracked {
    pos: [f32; 2],
    vel: [f32; 2],
}

impl Tracked {
    pub fn new(pos: [f32; 2]) -> Self {
        Self {
            pos,
            vel: [0.0, 0.0],
        }
    }

    pub fn get_pos(&self) -> &[f32; 2] {
        &self.pos
    }

    pub fn get_vel(&self) -> &[f32; 2] {
        &self.vel
    }

    pub fn update(&mut self, dt: f32) {
        let prev_pos = self.pos;
        if let Mouse::Position { x, y } = Mouse::get_mouse_position() {
            self.pos[0] = x as f32;
            self.pos[1] = y as f32;
        };
        self.vel[0] = (self.pos[0] - prev_pos[0]) / dt;
        self.vel[1] = (self.pos[1] - prev_pos[1]) / dt;
    }
}

#[allow(dead_code)]
pub struct Parametres {
    pub f: f32,
    pub z: f32,
    pub r: f32,
}

pub struct Constants {
    pub k1: f32,
    pub k2: f32,
    pub k3: f32,
}

pub struct Body {
    pos: [f32; 2],
    vel: [f32; 2],
    ks: Constants,
    vals: Parametres,
}

impl Body {
    pub fn new(f: f32, z: f32, r: f32, coord: [f32; 2]) -> Self {
        let constants = Constants {
            k1: z / (PI * f),
            k2: 1.0 / ((2.0 * PI * f) * (2.0 * PI * f)),
            k3: (r * z) / (2.0 * PI * f),
        };
        Self {
            pos: coord,
            vel: [0.0, 0.0],
            ks: constants,
            vals: Parametres { f, z, r },
        }
    }

    pub fn follow(&mut self, x: &[f32; 2], xd: &[f32; 2], t: f32) {
        let k1 = self.ks.k1;
        let k2 = self.ks.k2;
        let k3 = self.ks.k3;

        let k2_stable = [k2, (t * k2 + t * t) / 2.0, t * k1]
            .iter()
            .cloned()
            .fold(f32::NEG_INFINITY, f32::max);

        self.pos[0] += t * self.vel[0];
        self.pos[1] += t * self.vel[1];

        self.vel[0] = self.vel[0] + t * (x[0] + k3 * xd[0] - self.pos[0] - k1 * self.vel[0]) / k2_stable;
        self.vel[1] = self.vel[1] + t * (x[1] + k3 * xd[1] - self.pos[1] - k1 * self.vel[1]) / k2_stable;
    }

    pub fn set_vals(&mut self, f: f32, z: f32, r: f32) {
        self.vals = Parametres { f, z, r };
        self.ks = Constants {
            k1: z / (PI * f),
            k2: 1.0 / ((2.0 * PI * f) * (2.0 * PI * f)),
            k3: (r * z) / (2.0 * PI * f),
        }
    }

    pub fn get_pos(&self) -> &[f32; 2] {
        &self.pos
    }

    pub fn get_vel(&self) -> &[f32; 2] {
        &self.vel
    }

    pub fn get_vals(&self) -> &Parametres {
        &self.vals
    }
}

fn main() {
    let fps: f32 = 60.0;
    let frame_duration = Duration::from_secs_f32(1.0 / fps);

    let mut start_co = [0.0, 0.0];
    if let Mouse::Position { x, y } = Mouse::get_mouse_position() {
        start_co[0] = x as f32;
        start_co[1] = y as f32;
    };

    let mut mouse = Tracked::new(start_co);

    let f = 1.0;
    let z = 0.5;
    let r = -1.0;
    let mut body = Body::new(f, z, r, start_co);

    let mut prev_t = Instant::now();

    loop {
        let start = Instant::now();
        let dt = (start - prev_t).as_secs_f32();

        mouse.update(dt);
        body.follow(mouse.get_pos(), mouse.get_vel(), dt);

        prev_t = start;

        let co = body.get_pos();
        println!("coordinate: [{:.0}, {:.0}]", co[0], co[1]);

        let elapsed = start.elapsed();
        if elapsed < frame_duration {
            sleep(frame_duration - elapsed);
        }
    }
}
