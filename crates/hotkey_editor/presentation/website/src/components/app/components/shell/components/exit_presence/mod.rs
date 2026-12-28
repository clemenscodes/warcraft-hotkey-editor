use dioxus::prelude::{ReadableExt, Signal, WritableExt, spawn, use_signal};
use std::time::Duration;

const EXIT_DURATION: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub(crate) enum Presence {
    #[default]
    Concealment,
    Visibility,
    Departure,
}

impl Presence {
    pub(crate) fn mount_state(self) -> bool {
        self != Self::Concealment
    }

    pub(crate) fn visibility(self) -> bool {
        self == Self::Visibility
    }

    pub(crate) fn departure_state(self) -> bool {
        self == Self::Departure
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ExitPresence {
    presence: Signal<Presence>,
    generation: Signal<u32>,
}

impl ExitPresence {
    pub(crate) fn presence(&self) -> Presence {
        *self.presence.read()
    }

    pub(crate) fn show_element(&mut self) {
        let next_generation = self.generation.peek().wrapping_add(1);
        self.generation.set(next_generation);
        self.presence.set(Presence::Visibility);
    }

    pub(crate) fn hide_element(&mut self) {
        if !self.presence.peek().visibility() {
            return;
        }
        let next_generation = self.generation.peek().wrapping_add(1);
        self.generation.set(next_generation);
        self.presence.set(Presence::Departure);
        let mut presence = self.presence;
        let generation = self.generation;
        spawn(async move {
            gloo_timers::future::sleep(EXIT_DURATION).await;
            if *generation.peek() == next_generation {
                presence.set(Presence::Concealment);
            }
        });
    }

    pub(crate) fn toggle(&mut self) {
        if self.presence.peek().visibility() {
            self.hide_element();
        } else {
            self.show_element();
        }
    }
}

pub(crate) fn use_exit_presence() -> ExitPresence {
    let presence = use_signal(Presence::default);
    let generation = use_signal::<u32>(|| 0);
    ExitPresence {
        presence,
        generation,
    }
}
