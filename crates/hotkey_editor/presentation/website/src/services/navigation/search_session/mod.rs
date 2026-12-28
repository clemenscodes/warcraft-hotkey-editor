use dioxus::prelude::Signal;

#[derive(Clone, Copy, PartialEq)]
pub struct SearchSession {
    activity: Signal<bool>,
    generation: Signal<u32>,
}

impl From<(Signal<bool>, Signal<u32>)> for SearchSession {
    fn from((activity, generation): (Signal<bool>, Signal<u32>)) -> Self {
        Self {
            activity,
            generation,
        }
    }
}

impl SearchSession {
    pub fn activity(&self) -> Signal<bool> {
        self.activity
    }

    pub fn generation(&self) -> Signal<u32> {
        self.generation
    }
}
