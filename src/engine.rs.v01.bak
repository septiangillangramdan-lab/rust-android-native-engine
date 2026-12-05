pub struct Engine {
    running: bool,
    frame: u64,
    screen_width: f32,
    screen_height: f32,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            running: false,
            frame: 0,
            screen_width: 0.0,
            screen_height: 0.0,
        }
    }

    pub fn initialize(&mut self) {
        self.running = true;
        self.screen_width = 1080.0;
        self.screen_height = 2400.0;

        println!("[ENGINE] Initialized");
        println!(
            "[SCREEN] {} x {}",
            self.screen_width,
            self.screen_height
        );
    }

    pub fn update(&mut self, delta_time: f32) {
        if !self.running {
            return;
        }

        self.frame += 1;

        println!(
            "[UPDATE] Frame: {} | Delta: {:.3}",
            self.frame,
            delta_time
        );
    }

    pub fn handle_touch(&self, x: f32, y: f32) {
        if self.running {
            println!("[INPUT] Touch: x={}, y={}", x, y);
        }
    }

    pub fn render(&self) {
        if self.running {
            println!("[RENDER] Frame {}", self.frame);
        }
    }

    pub fn shutdown(&mut self) {
        self.running = false;
        println!("[ENGINE] Shutdown");
    }
}
