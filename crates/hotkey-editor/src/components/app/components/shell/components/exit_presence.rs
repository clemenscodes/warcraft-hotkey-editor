use dioxus::prelude::{ReadableExt, Signal, WritableExt, spawn, use_signal};
use std::time::Duration;

const EXIT_DURATION: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub(crate) enum Presence {
    #[default]
    Hidden,
    Shown,
    Leaving,
}

impl Presence {
    pub(crate) fn mount_state(self) -> bool {
        self != Self::Hidden
    }

    pub(crate) fn is_shown(self) -> bool {
        self == Self::Shown
    }

    pub(crate) fn departure_state(self) -> bool {
        self == Self::Leaving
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

    pub(crate) fn open(&mut self) {
        let next_generation = self.generation.peek().wrapping_add(1);
        self.generation.set(next_generation);
        self.presence.set(Presence::Shown);
    }

    pub(crate) fn close(&mut self) {
        if !self.presence.peek().is_shown() {
            return;
        }
        let next_generation = self.generation.peek().wrapping_add(1);
        self.generation.set(next_generation);
        self.presence.set(Presence::Leaving);
        let mut presence = self.presence;
        let generation = self.generation;
        spawn(async move {
            gloo_timers::future::sleep(EXIT_DURATION).await;
            if *generation.peek() == next_generation {
                presence.set(Presence::Hidden);
            }
        });
    }

    pub(crate) fn toggle(&mut self) {
        if self.presence.peek().is_shown() {
            self.close();
        } else {
            self.open();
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
