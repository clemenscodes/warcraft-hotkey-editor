pub mod persistence;

use crate::editor_history::persistence::EditorHistoryPersistence;
use dioxus::prelude::{ReadableExt, Signal, WritableExt, spawn};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hotkey_editor_application::editor_history::{EditorHistory, HistoryRepository};
use std::convert::Infallible;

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

impl Port for EditorHistoryRepository {}

impl DrivenPort for EditorHistoryRepository {}

impl HistoryRepository for EditorHistoryRepository {
    type RepositoryError = Infallible;

    fn try_read_history(&self) -> Result<EditorHistory, Infallible> {
        Ok(self.history.peek().clone())
    }

    fn try_save_history(&self, editor_history: EditorHistory) -> Result<(), Infallible> {
        let equality = *self.history.peek() == editor_history;
        if equality {
            return Ok(());
        }
        let mut history_signal = self.history;
        history_signal.set(editor_history);
        self.schedule_persist();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use dioxus::prelude::{ScopeId, VNode, VirtualDom};
    use gloo_timers::future::TimeoutFuture;
    use hotkey_editor_application::custom_keys::KeysText;
    use hotkey_editor_application::editor_history::EditorSnapshot;
    use hotkey_editor_application::grid::layout::GridLayout;
    use wasm_bindgen_futures::spawn_local;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    fn application_factory() -> VirtualDom {
        VirtualDom::new(VNode::empty)
    }

    fn history_factory(text: &str) -> EditorHistory {
        EditorHistory::default().replace_present_snapshot(EditorSnapshot {
            keys_text: KeysText::from(text),
            grid_layout: GridLayout::default(),
        })
    }

    fn repository_factory(application: &VirtualDom) -> EditorHistoryRepository {
        application.in_scope(ScopeId::ROOT, || {
            let history = Signal::new(history_factory("first keys"));
            let persist_generation = Signal::new(0);
            EditorHistoryRepository::from((history, persist_generation))
        })
    }

    #[wasm_bindgen_test]
    async fn the_last_of_several_histories_is_stored_after_a_delay() {
        EditorHistoryPersistence::remove();
        let mut application = application_factory();
        let repository = repository_factory(&application);
        let outcomes = application.in_scope(ScopeId::ROOT, || {
            ["second keys", "third keys"]
                .map(|text| repository.try_save_history(history_factory(text)))
        });
        let history_expectation = application
            .in_scope(ScopeId::ROOT, || repository.try_read_history());
        spawn_local(async move { application.wait_for_work().await });
        TimeoutFuture::new(1500).await;

        let stored_history = EditorHistoryRepository::stored_history();

        let editor_history = history_factory("third keys");
        assert_eq!(outcomes, [Ok(()), Ok(())]);
        assert_eq!(history_expectation, Ok(editor_history.clone()));
        assert_eq!(stored_history, Some(editor_history));
    }

    #[wasm_bindgen_test]
    fn an_equal_history_starts_no_delay() {
        let application = application_factory();
        let repository = repository_factory(&application);
        application.in_scope(ScopeId::ROOT, || {
            let outcome = repository.try_save_history(history_factory("first keys"));

            assert_eq!(outcome, Ok(()));
            assert_eq!(*repository.persist_generation.peek(), 0);
        });
    }

    #[wasm_bindgen_test]
    fn an_absent_text_is_no_history() {
        EditorHistoryPersistence::remove();

        let stored_history = EditorHistoryRepository::stored_history();

        assert_eq!(stored_history, None);
    }
}
