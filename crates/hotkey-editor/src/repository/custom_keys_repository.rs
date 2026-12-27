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
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::CustomKeysIdentity;

use crate::persistence::custom_keys_persistence::CustomKeysPersistence;

/// The `CustomKeys.txt` text in localStorage, which is the source of truth
/// (R1), and the signal the renderer reads, which is only its read cache: every
/// save writes the text first and then rebuilds the cache from the very
/// aggregate that was written, in the same tick.
#[derive(Clone, Copy)]
pub struct CustomKeysRepository {
    keys: Signal<Option<CustomKeys>>,
}

impl CustomKeysRepository {
    pub fn new(keys: Signal<Option<CustomKeys>>) -> Self {
        Self { keys }
    }
}

impl Layer for CustomKeysRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for CustomKeysRepository {}

impl SynchronousRepository<CustomKeys> for CustomKeysRepository {
    type Error = Infallible;

    fn try_read_aggregate(
        &self,
        identity: &CustomKeysIdentity,
    ) -> Result<CustomKeys, RepositoryError<CustomKeysIdentity, Infallible>> {
        let cached_keys = self.keys.peek().clone();
        if let Some(keys) = cached_keys {
            return Ok(keys);
        }
        let Some(stored_text) = CustomKeysPersistence::load() else {
            let identity = *identity;
            let absence = RepositoryError::Absence { identity };
            return Err(absence);
        };
        let parsed_keys = CustomKeys::from_text(stored_text.as_str());
        Ok(parsed_keys)
    }

    fn try_read_aggregates(
        &self,
        identities: &Identities<CustomKeysIdentity>,
    ) -> Result<Aggregates<CustomKeys>, Infallible> {
        let mut found_keys = Vec::new();
        for identity in identities {
            let read = self.try_read_aggregate(identity);
            if let Ok(keys) = read {
                found_keys.push(keys);
            }
        }
        let aggregates = Aggregates::from_iter(found_keys);
        Ok(aggregates)
    }

    fn try_add_aggregate(&self, aggregate: &CustomKeys) -> Result<Addition, Infallible> {
        let identity = CustomKeysIdentity;
        let read = self.try_read_aggregate(&identity);
        if read.is_ok() {
            return Ok(Addition::Collision);
        }
        let Ok(()) = self.try_save_aggregate(aggregate);
        Ok(Addition::Insertion)
    }

    fn try_save_aggregate(&self, aggregate: &CustomKeys) -> Result<(), Infallible> {
        let canonical_text = aggregate.to_string();
        CustomKeysPersistence::save(&canonical_text);
        let mut keys_signal = self.keys;
        let saved_keys = aggregate.clone();
        keys_signal.set(Some(saved_keys));
        Ok(())
    }

    fn try_change_aggregate<CommandType>(
        &self,
        dispatch: Dispatch<CustomKeysIdentity, CommandType>,
    ) -> Result<CommandType::Outcome, RepositoryError<CustomKeysIdentity, Infallible>>
    where
        CommandType: Command<CustomKeys> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        let identity = dispatch.identity();
        let keys = self.try_read_aggregate(&identity)?;
        let command = dispatch.command();
        let change = command.change_aggregate(keys);
        let changed_keys = change.aggregate();
        let Ok(()) = self.try_save_aggregate(changed_keys);
        let outcome = change.outcome();
        Ok(outcome)
    }

    fn try_delete_aggregate(
        &self,
        identity: &CustomKeysIdentity,
    ) -> Result<CustomKeys, RepositoryError<CustomKeysIdentity, Infallible>> {
        let stored_keys = self.try_read_aggregate(identity)?;
        CustomKeysPersistence::remove();
        let mut keys_signal = self.keys;
        keys_signal.set(None);
        Ok(stored_keys)
    }
}
