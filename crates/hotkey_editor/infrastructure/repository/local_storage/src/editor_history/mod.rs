pub mod persistence;

use dioxus::prelude::{ReadableExt, Signal, WritableExt, spawn};
use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::dispatch::Dispatch;
use domain_driven_design_core::layer::InfrastructureLayer;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::repository::Addition;
use domain_driven_design_core::repository::Aggregates;
use domain_driven_design_core::repository::Identities;
use domain_driven_design_core::repository::RepositoryError;
use domain_driven_design_core::repository::SynchronousRepository;
use keybind_core_editor_history::EditorHistory;
use keybind_core_editor_history::identity::EditorHistoryIdentity;
use std::convert::Infallible;

use crate::editor_history::persistence::EditorHistoryPersistence;

#[derive(Clone, Copy)]
pub struct EditorHistoryRepository {
    history: Signal<EditorHistory>,
    persist_generation: Signal<u32>,
}

impl From<(Signal<EditorHistory>, Signal<u32>)> for EditorHistoryRepository {
    fn from((history, persist_generation): (Signal<EditorHistory>, Signal<u32>)) -> Self {
        Self {
            history,
            persist_generation,
        }
    }
}

impl EditorHistoryRepository {
    pub fn stored_history() -> Option<EditorHistory> {
        let stored_text = EditorHistoryPersistence::load()?;
        Some(EditorHistory::from(stored_text.as_str()))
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
    type RepositoryError = Infallible;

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
        let aggregates = identities
            .into_iter()
            .flat_map(|identity| self.try_read_aggregate(identity));
        Ok(aggregates.collect())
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
        let equality = *self.history.peek() == *aggregate;
        if equality {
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
        self.try_read_aggregate(&identity).map(|history| {
            let command = dispatch.command();
            let change = command.change_aggregate(history);
            let changed_history = change.aggregate();
            let Ok(()) = self.try_save_aggregate(changed_history);
            change.outcome()
        })
    }

    fn try_delete_aggregate(
        &self,
        identity: &EditorHistoryIdentity,
    ) -> Result<EditorHistory, RepositoryError<EditorHistoryIdentity, Infallible>> {
        EditorHistoryPersistence::remove();
        self.try_read_aggregate(identity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::{ScopeId, VNode, VirtualDom};
    use domain_driven_design_core::service::SynchronousService;
    use gloo_timers::future::TimeoutFuture;
    use hotkey_editor_application::aggregate_service::AggregateService;
    use hotkey_editor_application::editor_history::snapshot_record::SnapshotRecord;
    use keybind_core_editor_history::snapshot::EditorSnapshot;
    use wasm_bindgen_futures::spawn_local;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    mod fixture {
        use super::*;

        pub(super) fn application_factory() -> VirtualDom {
            VirtualDom::new(|| VNode::empty())
        }

        pub(super) fn history_factory(text: &str) -> EditorHistory {
            EditorHistory::from(EditorSnapshot::from((text, "QWERASDFZXCV")))
        }

        pub(super) fn repository_factory(application: &VirtualDom) -> EditorHistoryRepository {
            application.in_scope(ScopeId::ROOT, || {
                let history = Signal::new(history_factory("first keys"));
                let persist_generation = Signal::new(0);
                EditorHistoryRepository::from((history, persist_generation))
            })
        }
    }

    #[wasm_bindgen_test]
    async fn the_last_of_several_records_is_stored_after_a_delay() {
        EditorHistoryPersistence::remove();
        let mut application = fixture::application_factory();
        let repository = fixture::repository_factory(&application);
        let outcomes = application.in_scope(ScopeId::ROOT, || {
            let service = AggregateService::from(repository);
            ["second keys", "third keys"].map(|text| {
                let snapshot = EditorSnapshot::from((text, "QWERASDFZXCV"));
                let record = SnapshotRecord::from(snapshot);
                service.try_dispatch_command(Dispatch::from((EditorHistoryIdentity, record)))
            })
        });
        let cached_history = application
            .in_scope(ScopeId::ROOT, || repository.history.peek().clone());
        spawn_local(async move { application.wait_for_work().await });
        TimeoutFuture::new(1500).await;

        assert!(outcomes.iter().all(Result::is_ok));
        assert_eq!(
            EditorHistoryRepository::stored_history(),
            Some(cached_history)
        );
    }

    #[wasm_bindgen_test]
    fn an_equal_history_starts_no_delay() {
        let application = fixture::application_factory();
        let repository = fixture::repository_factory(&application);
        application.in_scope(ScopeId::ROOT, || {
            let outcome = repository.try_save_aggregate(&fixture::history_factory("first keys"));

            assert_eq!(outcome, Ok(()));
            assert_eq!(*repository.persist_generation.peek(), 0);
        });
    }

    #[wasm_bindgen_test]
    fn an_addition_collides_with_a_stored_history() {
        EditorHistoryPersistence::remove();
        let application = fixture::application_factory();
        let repository = fixture::repository_factory(&application);
        application.in_scope(ScopeId::ROOT, || {
            let history = fixture::history_factory("second keys");

            let insertion = repository.try_add_aggregate(&history);
            repository.persist();
            let collision = repository.try_add_aggregate(&history);

            assert_eq!(insertion, Ok(Addition::Insertion));
            assert_eq!(collision, Ok(Addition::Collision));
        });
    }

    #[wasm_bindgen_test]
    fn a_deletion_removes_the_stored_history() {
        let application = fixture::application_factory();
        let repository = fixture::repository_factory(&application);
        application.in_scope(ScopeId::ROOT, || {
            repository.persist();

            let stored_history = repository.try_delete_aggregate(&EditorHistoryIdentity);

            assert!(matches!(stored_history, Ok(history) if history == fixture::history_factory("first keys")));
            assert_eq!(EditorHistoryRepository::stored_history(), None);
        });
    }

    #[wasm_bindgen_test]
    fn every_identity_yields_the_present_history() {
        let application = fixture::application_factory();
        let repository = fixture::repository_factory(&application);
        application.in_scope(ScopeId::ROOT, || {
            let identities = Identities::from_iter([EditorHistoryIdentity]);

            let histories = repository.try_read_aggregates(&identities);

            let cached_history = fixture::history_factory("first keys");
            assert_eq!(histories, Ok(Aggregates::from_iter([cached_history])));
        });
    }
}
