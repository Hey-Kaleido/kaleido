//! Springs with the same numbers as the macOS app.

/// How a spring moves: seconds of one swing, and how soon it rests. 1 never overshoots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feel {
    /// Seconds of one swing.
    pub response: f64,
    /// Fraction of critical damping.
    pub damping: f64,
}

include!(concat!(env!("OUT_DIR"), "/motion.rs"));

const STEP: f64 = 1.0 / 480.0;
const LONGEST_FRAME: f64 = 0.05;
const REST: f64 = 0.05;

/// A value that follows its target.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    value: f64,
    velocity: f64,
    target: f64,
    feel: Feel,
}

impl Spring {
    /// At rest.
    pub fn new(value: f64) -> Self {
        Self { value, velocity: 0.0, target: value, feel: EXPAND }
    }

    /// Where it is now.
    pub fn value(&self) -> f64 {
        self.value
    }

    /// Goes to `target`, keeping the speed it has.
    pub fn go(&mut self, target: f64, feel: Feel) {
        (self.target, self.feel) = (target, feel);
    }

    /// Gets there at once, for people who prefer no motion.
    pub fn jump(&mut self) {
        (self.value, self.velocity) = (self.target, 0.0);
    }

    /// Moves on. Returns whether it still moves.
    pub fn advance(&mut self, seconds: f64) -> bool {
        let speed = std::f64::consts::TAU / self.feel.response;
        let mut left = seconds.min(LONGEST_FRAME);
        while left > 0.0 {
            let step = left.min(STEP);
            self.velocity += (speed * speed * (self.target - self.value) - 2.0 * self.feel.damping * speed * self.velocity) * step;
            self.value += self.velocity * step;
            left -= step;
        }
        let moves = (self.target - self.value).abs() > REST || self.velocity.abs() > REST * speed;
        if !moves {
            self.jump();
        }
        moves
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(feel: Feel) -> (f64, f64) {
        let mut spring = Spring::new(0.0);
        spring.go(100.0, feel);
        let (mut highest, mut seconds) = (0.0_f64, 0.0);
        while spring.advance(1.0 / 60.0) && seconds < 5.0 {
            highest = highest.max(spring.value());
            seconds += 1.0 / 60.0;
        }
        assert_eq!(spring.value(), 100.0);
        (highest, seconds)
    }

    #[test]
    fn springs_arrive_and_only_soft_ones_overshoot() {
        let (highest, seconds) = play(EXPAND);
        assert!(highest > 100.5 && highest < 110.0 && seconds < 1.2, "{highest} {seconds}");
        let (highest, seconds) = play(COLLAPSE);
        assert!(highest <= 100.01 && seconds < 1.0, "{highest} {seconds}");
    }
}
