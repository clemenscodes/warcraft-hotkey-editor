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
use hotkey_editor_application::game_reference::GameReference;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_custom_keys::CustomKeysIdentity;
use std::convert::Infallible;

use crate::persistence::custom_keys_persistence::CustomKeysPersistence;

#[derive(Clone, Copy)]
pub struct CustomKeysRepository {
    keys: Signal<Option<CustomKeys>>,
    game_reference: Signal<GameReference>,
}

impl From<(Signal<Option<CustomKeys>>, Signal<GameReference>)> for CustomKeysRepository {
    fn from((keys, game_reference): (Signal<Option<CustomKeys>>, Signal<GameReference>)) -> Self {
        Self {
            keys,
            game_reference,
        }
    }
}

impl Layer for CustomKeysRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for CustomKeysRepository {}

impl SynchronousRepository<CustomKeys> for CustomKeysRepository {
    type RepositoryError = Infallible;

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
        let parsed_keys = self.game_reference.peek().parse_keys(stored_text.as_str());
        Ok(parsed_keys)
    }

    fn try_read_aggregates(
        &self,
        identities: &Identities<CustomKeysIdentity>,
    ) -> Result<Aggregates<CustomKeys>, Infallible> {
        let mut key_list = Vec::new();
        for identity in identities {
            let outcome = self.try_read_aggregate(identity);
            if let Ok(keys) = outcome {
                key_list.push(keys);
            }
        }
        let aggregates = Aggregates::from_iter(key_list);
        Ok(aggregates)
    }

    fn try_add_aggregate(&self, aggregate: &CustomKeys) -> Result<Addition, Infallible> {
        let identity = CustomKeysIdentity;
        let outcome = self.try_read_aggregate(&identity);
        if outcome.is_ok() {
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
