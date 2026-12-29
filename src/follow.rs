//! Coming and going with the bar of Smooth, any Smooth: it only looks whether one is there. It waits for the next one
//! without the cat, for next to nothing.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Say {
    Stay,
    Come,
    Go,
}
/// Smooth starts itself again now and then, and is back in a moment.
const PATIENCE: f32 = 3.0;

#[derive(Debug, Default)]
pub struct Watch {
    /// Seconds without Smooth.
    gone: f32,
    /// You called the cat while there was no Smooth. Then it stays, until one has come and gone.
    pub asked: bool,
}
impl Watch {
    /// `there`: Smooth runs. `out`: so does the cat.
    pub fn step(&mut self, there: bool, out: bool, dt: f32) -> Say {
        if there {
            *self = Watch::default();
            return if out { Say::Stay } else { Say::Come };
        }
        self.gone += dt;
        if out && !self.asked && self.gone > PATIENCE {
            Say::Go
        } else {
            Say::Stay
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_comes_and_goes_with_the_bar() {
        let mut w = Watch::default();
        assert_eq!(w.step(false, false, 60.0), Say::Stay);
        assert_eq!(w.step(true, false, 1.0), Say::Come);
        assert_eq!(w.step(true, true, 0.4), Say::Stay);
        // Smooth starts itself again.
        for _ in 0..5 {
            assert_eq!(w.step(false, true, 0.4), Say::Stay);
        }
        assert_eq!(w.step(true, true, 0.4), Say::Stay);
        assert_eq!(w.step(false, true, 2.0), Say::Stay);
        assert_eq!(w.step(false, true, 2.0), Say::Go);
    }
    #[test]
    fn a_cat_you_called_stays() {
        let mut w = Watch { asked: true, ..Watch::default() };
        assert_eq!(w.step(false, true, 600.0), Say::Stay);
        // From now on it is with Smooth again.
        assert_eq!(w.step(true, true, 0.4), Say::Stay);
        assert_eq!(w.step(false, true, 5.0), Say::Go);
    }
}
