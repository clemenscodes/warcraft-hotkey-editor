pub mod persistence;

use dioxus::prelude::{ReadableExt, Signal, WritableExt};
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
use keybind_core_layout::GridLayout;
use keybind_core_layout::GridLayoutIdentity;
use std::convert::Infallible;

use crate::grid_layout::persistence::GridLayoutPersistence;

#[derive(Clone, Copy)]
pub struct GridLayoutRepository {
    layout: Signal<GridLayout>,
}

impl From<Signal<GridLayout>> for GridLayoutRepository {
    fn from(layout: Signal<GridLayout>) -> Self {
        Self { layout }
    }
}

impl Layer for GridLayoutRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for GridLayoutRepository {}

impl SynchronousRepository<GridLayout> for GridLayoutRepository {
    type RepositoryError = Infallible;

    fn try_read_aggregate(
        &self,
        _identity: &GridLayoutIdentity,
    ) -> Result<GridLayout, RepositoryError<GridLayoutIdentity, Infallible>> {
        let cached_layout = *self.layout.peek();
        Ok(cached_layout)
    }

    fn try_read_aggregates(
        &self,
        identities: &Identities<GridLayoutIdentity>,
    ) -> Result<Aggregates<GridLayout>, Infallible> {
        let aggregates = identities
            .into_iter()
            .flat_map(|identity| self.try_read_aggregate(identity));
        Ok(aggregates.collect())
    }

    fn try_add_aggregate(&self, aggregate: &GridLayout) -> Result<Addition, Infallible> {
        let stored_layout = GridLayoutPersistence::load();
        if stored_layout.is_some() {
            return Ok(Addition::Collision);
        }
        let Ok(()) = self.try_save_aggregate(aggregate);
        Ok(Addition::Insertion)
    }

    fn try_save_aggregate(&self, aggregate: &GridLayout) -> Result<(), Infallible> {
        let layout = *aggregate;
        GridLayoutPersistence::save(layout);
        let mut layout_signal = self.layout;
        layout_signal.set(layout);
        Ok(())
    }

    fn try_change_aggregate<CommandType>(
        &self,
        dispatch: Dispatch<GridLayoutIdentity, CommandType>,
    ) -> Result<CommandType::Outcome, RepositoryError<GridLayoutIdentity, Infallible>>
    where
        CommandType: Command<GridLayout> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        let identity = dispatch.identity();
        self.try_read_aggregate(&identity).map(|layout| {
            let command = dispatch.command();
            let change = command.change_aggregate(layout);
            let changed_layout = change.aggregate();
            let Ok(()) = self.try_save_aggregate(changed_layout);
            change.outcome()
        })
    }

    fn try_delete_aggregate(
        &self,
        identity: &GridLayoutIdentity,
    ) -> Result<GridLayout, RepositoryError<GridLayoutIdentity, Infallible>> {
        GridLayoutPersistence::remove();
        self.try_read_aggregate(identity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::{ScopeId, VNode, VirtualDom};
    use domain_driven_design_core::service::SynchronousService;
    use hotkey_editor_application::aggregate_service::AggregateService;
    use hotkey_editor_application::grid_layout::selection::GridLayoutSelection;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    mod fixture {
        use super::*;

        pub(super) fn application_factory() -> VirtualDom {
            VirtualDom::new(|| VNode::empty())
        }

        pub(super) fn layout_factory() -> GridLayout {
            let mut coordinates = GridLayout::coordinates();
            let source = coordinates.next().expect("the grid has a slot");
            let target = coordinates.next().expect("the grid has a second slot");
            GridLayout::default().swap_letters(source, target)
        }
    }

    #[wasm_bindgen_test]
    fn a_selection_reaches_the_signal_and_the_storage() {
        fixture::application_factory().in_scope(ScopeId::ROOT, || {
            let layout = fixture::layout_factory();
            let signal = Signal::new(GridLayout::default());
            let service = AggregateService::from(GridLayoutRepository::from(signal));
            let selection = GridLayoutSelection::from(layout);

            let outcome = service
                .try_dispatch_command(Dispatch::from((GridLayoutIdentity, selection)));

            assert!(outcome.is_ok());
            assert_eq!(*signal.peek(), layout);
            assert_eq!(GridLayoutPersistence::load(), Some(layout));
        });
    }

    #[wasm_bindgen_test]
    fn an_addition_collides_with_a_stored_layout() {
        fixture::application_factory().in_scope(ScopeId::ROOT, || {
            let layout = fixture::layout_factory();
            let repository = GridLayoutRepository::from(Signal::new(GridLayout::default()));
            GridLayoutPersistence::remove();

            let insertion = repository.try_add_aggregate(&layout);
            let collision = repository.try_add_aggregate(&layout);

            assert_eq!(insertion, Ok(Addition::Insertion));
            assert_eq!(collision, Ok(Addition::Collision));
        });
    }

    #[wasm_bindgen_test]
    fn a_deletion_removes_the_stored_layout() {
        fixture::application_factory().in_scope(ScopeId::ROOT, || {
            let layout = fixture::layout_factory();
            let repository = GridLayoutRepository::from(Signal::new(layout));
            GridLayoutPersistence::save(layout);

            let stored_layout = repository.try_delete_aggregate(&GridLayoutIdentity);

            assert_eq!(stored_layout, Ok(layout));
            assert_eq!(GridLayoutPersistence::load(), None);
        });
    }

    #[wasm_bindgen_test]
    fn every_identity_yields_the_present_layout() {
        fixture::application_factory().in_scope(ScopeId::ROOT, || {
            let layout = fixture::layout_factory();
            let repository = GridLayoutRepository::from(Signal::new(layout));
            let identities = Identities::from_iter([GridLayoutIdentity]);

            let layouts = repository.try_read_aggregates(&identities);

            assert_eq!(layouts, Ok(Aggregates::from_iter([layout])));
        });
    }
}
