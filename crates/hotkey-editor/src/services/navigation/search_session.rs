use dioxus::prelude::Signal;

#[derive(Clone, Copy, PartialEq)]
pub struct SearchSession {
    active: Signal<bool>,
    generation: Signal<u32>,
}

impl From<(Signal<bool>, Signal<u32>)> for SearchSession {
    fn from((active, generation): (Signal<bool>, Signal<u32>)) -> Self {
        Self { active, generation }
    }
}

impl SearchSession {
    pub fn active(&self) -> Signal<bool> {
        self.active
    }

    pub fn generation(&self) -> Signal<u32> {
        self.generation
    }
}
