// Keep the low correction separate until the group closes. This is
// Neumaier's variant of compensated summation, with dynamic rescaling.
#[derive(Default, Clone, Copy)]
struct Corrected {
    largest: f64,
    high: f64,
    low: f64,
}
impl Corrected {
    fn add(&mut self, x: f64, w: f64) {
        if w == 0. || x == 0. {
            return;
        }
        if x.abs() > self.largest {
            let scale = self.largest / x.abs();
            self.high *= scale;
            self.low *= scale;
            self.largest = x.abs();
        }
        let term = (x / self.largest) * w;
        let next = self.high + term;
        let error = if self.high.abs() >= term.abs() {
            (self.high - next) + term
        } else {
            (term - next) + self.high
        };
        self.low += error;
        self.high = next;
    }
    fn mean(&self, mass: f64) -> f64 {
        ((self.high + self.low) / mass).abs().min(1.) * self.largest
    }
}
