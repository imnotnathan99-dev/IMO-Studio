// Estimated Android Play budgets. Preserve editor and manual rendering.
#[derive(Debug)]
pub(crate) struct PlayScale {
    level: usize,
    frames: u32,
    elapsed: f32,
    good_windows: u32,
}

impl Default for PlayScale {
    fn default() -> Self {
        Self { level: 1, frames: 0, elapsed: 0.0, good_windows: 0 }
    }
}

impl PlayScale {
    pub(crate) fn observe(&mut self, ms: f32, fps: f32) {
        if !ms.is_finite() || !(1.0..=250.0).contains(&ms) {
            self.frames = 0;
            self.elapsed = 0.0;
            self.good_windows = 0;
            return;
        }
        self.frames += 1;
        self.elapsed += ms;
        if self.frames < 15 { return; }
        let average = self.elapsed / self.frames as f32;
        self.frames = 0;
        self.elapsed = 0.0;
        let budget = 1000.0 / fps.clamp(10.0, 60.0);
        if average > budget * 1.18 {
            self.level = (self.level + 1).min(3);
            self.good_windows = 0;
        } else if average <= budget * 1.04 {
            self.good_windows += 1;
            if self.good_windows >= 8 {
                self.level = self.level.saturating_sub(1);
                self.good_windows = 0;
            }
        } else {
            self.good_windows = 0;
        }
    }

    pub(crate) fn scale(&self, requested: f32) -> f32 {
        requested.min([0.50, 0.42, 0.33, 0.25][self.level])
    }
}

#[test]
fn slow_frames_reduce_pixels_and_stable_frames_recover() {
    let mut s = PlayScale::default();
    assert_eq!(s.scale(0.5), 0.42);
    for _ in 0..30 { s.observe(50.0, 30.0); }
    assert_eq!(s.scale(0.5), 0.25);
    for _ in 0..119 { s.observe(33.3, 30.0); }
    assert_eq!(s.scale(0.5), 0.25);
    s.observe(33.3, 30.0);
    assert_eq!(s.scale(0.5), 0.33);
    for _ in 0..300 { s.observe(33.3, 30.0); }
    assert_eq!(s.scale(1.0), 0.5);
    assert_eq!(s.scale(0.25), 0.25);
}

#[test]
fn pauses_and_intentional_low_fps_do_not_trigger_drops() {
    let mut s = PlayScale::default();
    for _ in 0..60 { s.observe(50.0, 20.0); }
    s.observe(900.0, 20.0);
    for _ in 0..14 { s.observe(80.0, 20.0); }
    assert_eq!(s.scale(0.5), 0.42);
}
