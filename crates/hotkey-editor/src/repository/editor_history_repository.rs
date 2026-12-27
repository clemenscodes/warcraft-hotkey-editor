use dioxus::prelude::*;
use stack_domain_driven_design_core::adapter::Adapter;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::dispatch::Dispatch;
use stack_domain_driven_design_core::layer::InfrastructureLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::repository::Addition;
use stack_domain_driven_design_core::repository::Aggregates;
use stack_domain_driven_design_core::repository::Error as RepositoryError;
use stack_domain_driven_design_core::repository::Identities;
use stack_domain_driven_design_core::repository::SynchronousRepository;
use std::convert::Infallible;
use std::str::FromStr;
use warcraft_keybinds::EditorHistory;
use warcraft_keybinds::EditorHistoryIdentity;

use crate::persistence::editor_history_persistence::EditorHistoryPersistence;

/// The undo timeline: the signal the renderer reads holds it, and its
/// compressed text reaches localStorage a second after the last change, so a
/// burst of edits deflates the whole history once rather than once per edit.
#[derive(Clone, Copy)]
pub struct EditorHistoryRepository {
    history: Signal<EditorHistory>,
    persist_generation: Signal<u32>,
}

impl EditorHistoryRepository {
    pub fn new(history: Signal<EditorHistory>, persist_generation: Signal<u32>) -> Self {
        Self {
            history,
            persist_generation,
        }
    }

    pub fn stored_history() -> Option<EditorHistory> {
        let stored_text = EditorHistoryPersistence::load()?;
        EditorHistory::from_str(stored_text.as_str()).ok()
    }

    fn schedule_persist(&self) {
        let mut persist_generation = self.persist_generation;
        let next_generation = persist_generation.peek().wrapping_add(1);
        persist_generation.set(next_generation);
        let repository = *self;
        spawn(async move {
            gloo_timers::future::TimeoutFuture::new(1000).await;
            if *repository.persist_generation.peek() == next_generation {
                repository.persist();
            }
        });
    }

    fn persist(&self) {
        let canonical_text = self.history.peek().to_string();
        EditorHistoryPersistence::save(&canonical_text);
    }
}

impl Layer for EditorHistoryRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for EditorHistoryRepository {}

impl SynchronousRepository<EditorHistory> for EditorHistoryRepository {
    type Error = Infallible;

    fn try_read_aggregate(
        &self,
        _identity: &EditorHistoryIdentity,
    ) -> Result<EditorHistory, RepositoryError<EditorHistoryIdentity, Infallible>> {
        let cached_history = self.history.peek().clone();
        Ok(cached_history)
    }

    fn try_read_aggregates(
        &self,
        identities: &Identities<EditorHistoryIdentity>,
    ) -> Result<Aggregates<EditorHistory>, Infallible> {
        let mut found_histories = Vec::new();
        for identity in identities {
            let read = self.try_read_aggregate(identity);
            if let Ok(history) = read {
                found_histories.push(history);
            }
        }
        let aggregates = Aggregates::from_iter(found_histories);
        Ok(aggregates)
    }

    fn try_add_aggregate(&self, aggregate: &EditorHistory) -> Result<Addition, Infallible> {
        let stored_history = Self::stored_history();
        if stored_history.is_some() {
            return Ok(Addition::Collision);
        }
        let Ok(()) = self.try_save_aggregate(aggregate);
        Ok(Addition::Insertion)
    }

    fn try_save_aggregate(&self, aggregate: &EditorHistory) -> Result<(), Infallible> {
        let unchanged = *self.history.peek() == *aggregate;
        if unchanged {
            return Ok(());
        }
        let mut history_signal = self.history;
        let saved_history = aggregate.clone();
        history_signal.set(saved_history);
        self.schedule_persist();
        Ok(())
    }

    fn try_change_aggregate<CommandType>(
        &self,
        dispatch: Dispatch<EditorHistoryIdentity, CommandType>,
    ) -> Result<CommandType::Outcome, RepositoryError<EditorHistoryIdentity, Infallible>>
    where
        CommandType: Command<EditorHistory> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        let identity = dispatch.identity();
        let history = self.try_read_aggregate(&identity)?;
        let command = dispatch.command();
        let change = command.change_aggregate(history);
        let changed_history = change.aggregate();
        let Ok(()) = self.try_save_aggregate(changed_history);
        let outcome = change.outcome();
        Ok(outcome)
    }

    fn try_delete_aggregate(
        &self,
        identity: &EditorHistoryIdentity,
    ) -> Result<EditorHistory, RepositoryError<EditorHistoryIdentity, Infallible>> {
        let stored_history = self.try_read_aggregate(identity)?;
        EditorHistoryPersistence::remove();
        Ok(stored_history)
    }
}
