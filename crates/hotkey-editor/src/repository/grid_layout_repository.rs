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
use warcraft_keybinds::GridLayout;
use warcraft_keybinds::GridLayoutIdentity;

use crate::persistence::grid_layout_persistence::GridLayoutPersistence;

/// The chosen grid layout in localStorage and the signal the renderer reads as
/// its read cache, written in that order on every save.
#[derive(Clone, Copy)]
pub struct GridLayoutRepository {
    layout: Signal<GridLayout>,
}

impl GridLayoutRepository {
    pub fn new(layout: Signal<GridLayout>) -> Self {
        Self { layout }
    }
}

impl Layer for GridLayoutRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for GridLayoutRepository {}

impl SynchronousRepository<GridLayout> for GridLayoutRepository {
    type Error = Infallible;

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
        let mut found_layouts = Vec::new();
        for identity in identities {
            let read = self.try_read_aggregate(identity);
            if let Ok(layout) = read {
                found_layouts.push(layout);
            }
        }
        let aggregates = Aggregates::from_iter(found_layouts);
        Ok(aggregates)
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
        let layout = self.try_read_aggregate(&identity)?;
        let command = dispatch.command();
        let change = command.change_aggregate(layout);
        let changed_layout = change.aggregate();
        let Ok(()) = self.try_save_aggregate(changed_layout);
        let outcome = change.outcome();
        Ok(outcome)
    }

    fn try_delete_aggregate(
        &self,
        identity: &GridLayoutIdentity,
    ) -> Result<GridLayout, RepositoryError<GridLayoutIdentity, Infallible>> {
        let stored_layout = self.try_read_aggregate(identity)?;
        GridLayoutPersistence::remove();
        Ok(stored_layout)
    }
}
