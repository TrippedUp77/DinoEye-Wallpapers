use std::{
    f64::consts::PI,
    time::{SystemTime, UNIX_EPOCH},
};

pub struct Motion {
    limits: [(f64, f64); 71],
    seed: u64,
    pub time: f64,
    x: f64,
    y: f64,
    tx: f64,
    ty: f64,
    pointer: Option<(f64, f64)>,
    last: f64,
    travel: f64,
    amount: f64,
    release: f64,
    blink: f64,
    duration: f64,
    next: f64,
    hit: f64,
}

fn limits(i: usize) -> (f64, f64) {
    let mut lo: f64 = -100.;
    let mut hi: f64 = 100.;
    for j in -16i32..=16 {
        let u = (i as f64 - 35. + j as f64) / 81.;
        let h = (1. - u.abs().powf(2.38)).max(0.).powf(0.59);
        let m = 5. * u + 2. * (2.2 * u).sin();
        let height = 1.8 + 20.5 * (1. - ((j.abs() - 1).max(0) as f64) / 13.5).max(0.).sqrt();
        lo = lo.max(m - (34. - 2. * u) * h + height);
        hi = hi.min(m + (33. + u) * h - height);
    }
    (lo, hi)
}
impl Motion {
    pub fn new() -> Self {
        let mut s = Self {
            limits: std::array::from_fn(limits),
            seed: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64,
            time: 0.,
            x: 0.,
            y: 0.,
            tx: 0.,
            ty: 0.,
            pointer: None,
            last: 0.,
            travel: 0.,
            amount: 0.,
            release: 0.,
            blink: 0.,
            duration: 0.22,
            next: 5.,
            hit: -10.,
        };
        s.blink = 4. + 4. * s.rand();
        s
    }
    fn rand(&mut self) -> f64 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.seed >> 32) as f64 / 4294967296.
    }
    fn target(&mut self, u: f64, v: f64) {
        self.tx = u.clamp(-1., 1.) * 35.;
        let (a, b) = self.limits[(self.tx + 35.).round() as usize];
        self.ty = (a + b + v.clamp(-1., 1.) * (b - a)) * 0.5;
    }
    pub fn point(&mut self, x: f64, y: f64, w: f64, h: f64) {
        if let Some((a, b)) = self.pointer {
            let d = (x - a).hypot(y - b);
            if d < 2. {
                return;
            }
            self.travel = (self.travel + d / w.min(h * 1.6)).min(0.22);
        }
        self.pointer = Some((x, y));
        self.last = self.time;
        self.next = self.time + 5.;
        self.target(2. * x / w - 1., 2. * y / h - 1.)
    }
    pub fn click(&mut self) {
        self.hit = self.time
    }
    pub fn resume(&mut self) {
        self.pointer = None;
        self.amount = 0.;
        self.release = 0.;
        self.travel = 0.;
        self.hit = -10.;
        self.blink = self.time + 4. + 4. * self.rand();
    }
    pub fn tick(&mut self, dt: f64) -> [f32; 8] {
        self.time += dt;
        let now = self.time;
        let idle = now - self.last;
        if now >= self.next {
            let (u, v) = if self.rand() < 0.32 {
                (0., 0.)
            } else {
                (1.88 * self.rand() - 0.94, 1.9 * self.rand() - 0.95)
            };
            self.target(u, v);
            self.next = now + 1.25 + 1.95 * self.rand();
        }
        if self.x != self.tx || self.y != self.ty {
            let speed = 1. - (-dt / if idle >= 5. { 0.053 } else { 0.084 }).exp();
            self.x += (self.tx - self.x) * speed;
            let (a, b) = self.limits[(self.x + 35.).round() as usize];
            self.y = (self.y + (self.ty - self.y) * speed).clamp(a, b);
            if (self.x - self.tx).hypot(self.y - self.ty) < 0.08 {
                self.x = self.tx;
                self.y = self.ty
            }
        }
        if self.travel > 0. || self.release > 0. {
            if idle < 0.135 {
                self.amount +=
                    (1. - (-self.travel * 24.).exp() - self.amount) * (1. - (-dt / 0.095).exp());
                self.release = self.amount;
            } else {
                let t = ((idle - 0.135) / 0.95).min(1.);
                self.amount = self.release * (1. - t) * (1. - t) * (1. + 2. * t);
                if t == 1. {
                    self.travel = 0.;
                    self.release = 0.
                }
            }
            self.travel *= (-dt / 0.195).exp();
        }
        let t = (now - self.blink) / self.duration;
        let open = if t < 0. {
            1.
        } else if t >= 1. {
            self.blink = now + 4. + 4. * self.rand();
            self.duration = 0.178 + 0.075 * self.rand();
            1.
        } else if t < 0.38 {
            0.5 + 0.5 * (PI * t / 0.38).cos()
        } else if t < 0.49 {
            0.
        } else {
            0.5 - 0.5 * (PI * (t - 0.49) / 0.51).cos()
        };
        let age = ((now - self.hit) / 0.62).min(1.);
        [
            now % 256.,
            self.x,
            self.y,
            open,
            13.5 - 9.6 * self.amount,
            19. + 25. * age,
            if age < 1. { (PI * age).sin() } else { 0. },
            (now / 256.).floor(),
        ]
        .map(|x| x as f32)
    }
}
#[test]
fn interactions() {
    let mut m = Motion::new();
    m.point(0., 0., 3840., 2400.);
    m.point(3840., 2400., 3840., 2400.);
    m.click();
    let p = m.tick(0.1);
    assert!(p[1] > 0. && p[4] < 9. && p[6] > 0.4);
    for _ in 0..120 {
        m.tick(1. / 60.);
    }
    let p = m.tick(0.01);
    assert_eq!(p[4], 13.5);
    assert_eq!(p[6], 0.);
    m.blink = m.time;
    assert_eq!(m.tick(0.1)[3], 0.);
    for _ in 0..2000 {
        let p = m.tick(1. / 60.);
        assert_eq!(p[4], 13.5);
        let (a, b) = m.limits[(m.x + 35.).round() as usize];
        assert!((a..=b).contains(&m.y));
    }
}
