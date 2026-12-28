const FOOTER_HIDE_DISTANCE: f64 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default)]
pub(crate) struct FooterIntent {
    accumulated_distance: f64,
}

impl FooterIntent {
    pub(crate) fn observe(&mut self, distance: f64) -> Option<bool> {
        let changed_direction = (distance > 0.0 && self.accumulated_distance < 0.0)
            || (distance < 0.0 && self.accumulated_distance > 0.0);
        if changed_direction {
            self.accumulated_distance = 0.0;
        }
        self.accumulated_distance += distance;
        if self.accumulated_distance > FOOTER_HIDE_DISTANCE {
            self.accumulated_distance = 0.0;
            return Some(true);
        }
        None
    }
}
