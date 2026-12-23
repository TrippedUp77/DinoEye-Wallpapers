#![windows_subsystem = "windows"]
mod gpu;
mod input;
mod motion;
mod visibility;
use motion::Motion;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

const FRAME: Duration = Duration::from_nanos(16_666_667);
struct App {
    window: Option<Arc<Window>>,
    gpu: Option<gpu::Gpu>,
    motion: Motion,
    size: PhysicalSize<u32>,
    hidden: bool,
    check: Instant,
    covered: bool,
    due: Instant,
    last: Instant,
    probe: Option<std::io::BufWriter<std::fs::File>>,
    still: bool,
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let mut attr = Window::default_attributes()
            .with_title("Red Iris Raptor")
            .with_decorations(false)
            .with_active(false);
        if self.still {
            attr = attr.with_inner_size(PhysicalSize::new(3840, 2400));
        }
        let win = Arc::new(el.create_window(attr).unwrap());
        assert!(
            input::install(&win),
            "could not install wallpaper mouse handler"
        );
        self.size = win.inner_size();
        self.gpu = Some(pollster::block_on(gpu::Gpu::new(win.clone())));
        self.window = Some(win);
        self.last = Instant::now();
        self.due = self.last;
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => el.exit(),
            WindowEvent::Resized(s) => {
                if self.size != s {
                    self.size = s;
                    self.gpu.as_mut().unwrap().resize(s.width, s.height);
                    self.motion.resume();
                }
            }
            WindowEvent::Occluded(h) => {
                self.hidden = h;
                if !h {
                    self.motion.resume();
                    self.due = Instant::now()
                }
            }
            WindowEvent::CursorMoved { position: p, .. }
                if !self.hidden && !self.covered && self.size.width > 0 && self.size.height > 0 =>
            {
                self.motion
                    .point(p.x, p.y, self.size.width as f64, self.size.height as f64)
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } if !self.hidden && !self.covered => self.motion.click(),
            _ => {}
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(win) = &self.window else { return };
        if self.hidden || self.size.width == 0 || self.size.height == 0 {
            el.set_control_flow(ControlFlow::Wait);
            return;
        }
        let now = Instant::now();
        if now >= self.due {
            if now >= self.check && !self.still {
                self.check = now + Duration::from_millis(350);
                self.covered = visibility::covered(win);
            }
            if self.covered {
                input::take_click();
                self.due = self.check;
                el.set_control_flow(ControlFlow::WaitUntil(self.check));
                return;
            }
            let delta = now.duration_since(self.last);
            if delta > Duration::from_millis(250) {
                self.motion.resume()
            }
            self.last = now;
            if input::take_click() && !self.still {
                self.motion.click();
            }
            let p = if self.still {
                [0., 0., 0., 1., 13.5, 19., 0., 0.]
            } else {
                self.motion.tick(delta.as_secs_f64().min(0.05))
            };
            let gpu = self.gpu.as_mut().unwrap();
            match gpu.draw(p) {
                Ok(()) => {
                    if let Some(f) = self.probe.as_mut() {
                        use std::io::Write;
                        let _ = writeln!(
                            f,
                            "{},{},{},{},{},{},{},{},{}",
                            delta.as_micros(),
                            self.size.width,
                            self.size.height,
                            p[0],
                            p[1],
                            p[2],
                            p[3],
                            p[4],
                            p[6]
                        );
                    }
                }
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    gpu.resize(self.size.width, self.size.height)
                }
                Err(wgpu::SurfaceError::OutOfMemory) => el.exit(),
                Err(_) => {
                    self.due = now + Duration::from_millis(100);
                }
            }
            self.due += FRAME;
            if self.due <= now {
                self.due = now + FRAME
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.due));
    }
}
fn main() {
    std::panic::set_hook(Box::new(|err| {
        let _ = std::fs::write(
            std::env::temp_dir().join("RedRaptor-error.txt"),
            err.to_string(),
        );
    }));
    let t = Instant::now();
    let probe = std::env::args().any(|s| s == "--probe").then(|| {
        std::io::BufWriter::new(
            std::fs::File::create(std::env::temp_dir().join("RedRaptor-frames.csv")).unwrap(),
        )
    });
    let still = std::env::args().any(|s| s == "--still");
    let mut app = App {
        window: None,
        gpu: None,
        motion: Motion::new(),
        size: PhysicalSize::new(0, 0),
        hidden: false,
        check: t + Duration::from_secs(1),
        covered: false,
        due: t,
        last: t,
        probe,
        still,
    };
    EventLoop::new().unwrap().run_app(&mut app).unwrap()
}
