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
use keybind_core_custom_keys::CustomKeys;
use keybind_core_custom_keys::CustomKeysIdentity;
use std::convert::Infallible;

use crate::custom_keys::persistence::CustomKeysPersistence;

#[derive(Clone, Copy)]
pub struct CustomKeysRepository {
    keys: Signal<CustomKeys>,
}

impl From<Signal<CustomKeys>> for CustomKeysRepository {
    fn from(keys: Signal<CustomKeys>) -> Self {
        Self { keys }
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
        _identity: &CustomKeysIdentity,
    ) -> Result<CustomKeys, RepositoryError<CustomKeysIdentity, Infallible>> {
        Ok(self.keys.peek().clone())
    }

    fn try_read_aggregates(
        &self,
        identities: &Identities<CustomKeysIdentity>,
    ) -> Result<Aggregates<CustomKeys>, Infallible> {
        let aggregates = identities
            .into_iter()
            .flat_map(|identity| self.try_read_aggregate(identity));
        Ok(aggregates.collect())
    }

    fn try_add_aggregate(&self, _aggregate: &CustomKeys) -> Result<Addition, Infallible> {
        Ok(Addition::Collision)
    }

    fn try_save_aggregate(&self, aggregate: &CustomKeys) -> Result<(), Infallible> {
        let canonical_text = aggregate.to_string();
        CustomKeysPersistence::save(&canonical_text);
        let mut keys_signal = self.keys;
        let saved_keys = aggregate.clone();
        keys_signal.set(saved_keys);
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
        let keys = self.keys.peek().clone();
        let command = dispatch.command();
        let change = command.change_aggregate(keys);
        let changed_keys = change.aggregate();
        let Ok(()) = self.try_save_aggregate(changed_keys);
        let outcome = change.outcome();
        Ok(outcome)
    }

    fn try_delete_aggregate(
        &self,
        _identity: &CustomKeysIdentity,
    ) -> Result<CustomKeys, RepositoryError<CustomKeysIdentity, Infallible>> {
        CustomKeysPersistence::remove();
        let mut keys_signal = self.keys;
        Ok(keys_signal.replace(CustomKeys::default()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::{ScopeId, VNode, VirtualDom};
    use domain_driven_design_core::service::SynchronousService;
    use hotkey_editor_application::aggregate_service::AggregateService;
    use hotkey_editor_application::custom_keys::command::system_hotkey_assignment::SystemHotkeyAssignment;
    use hotkey_editor_application::game_reference::GameReference;
    use warcraft_core_catalog::tests::fixture::catalog_factory;
    use warcraft_core_identity::ObjectIdentity;
    use warcraft_core_key::KeyCode;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    mod fixture {
        use super::*;

        pub(super) fn application_factory() -> VirtualDom {
            VirtualDom::new(|| VNode::empty())
        }

        pub(super) fn game_reference_factory() -> GameReference {
            GameReference::from((catalog_factory(), ""))
        }

        pub(super) fn repository_factory() -> CustomKeysRepository {
            CustomKeysPersistence::remove();
            CustomKeysRepository::from(Signal::new(CustomKeys::default()))
        }

        pub(super) fn keys_factory() -> CustomKeys {
            game_reference_factory().parse_keys("[Ctr1]\nHotkey=9")
        }
    }

    #[wasm_bindgen_test]
    fn the_keys_are_present_before_anybody_stores_them() {
        fixture::application_factory().in_scope(ScopeId::ROOT, || {
            let repository = fixture::repository_factory();

            let keys = repository.try_read_aggregate(&CustomKeysIdentity);
            let addition = repository.try_add_aggregate(&fixture::keys_factory());

            assert!(matches!(keys, Ok(keys) if keys == CustomKeys::default()));
            assert_eq!(addition, Ok(Addition::Collision));
        });
    }

    #[wasm_bindgen_test]
    fn a_command_stores_the_keys_it_changes() {
        fixture::application_factory().in_scope(ScopeId::ROOT, || {
            let repository = fixture::repository_factory();
            let service = AggregateService::from(repository);
            let section = ObjectIdentity::new("Ctr1");
            let assignment = SystemHotkeyAssignment::from((section, KeyCode::SpaceKey));
            let storage = repository.try_save_aggregate(&fixture::keys_factory());

            let outcome = service
                .try_dispatch_command(Dispatch::from((CustomKeysIdentity, assignment)));

            let changed_keys = fixture::keys_factory()
                .set_system_hotkey(section, KeyCode::SpaceKey);
            assert_ne!(changed_keys, fixture::keys_factory());
            assert_eq!(storage, Ok(()));
            assert!(outcome.is_ok());
            assert_eq!(*repository.keys.peek(), changed_keys);
            assert_eq!(
                CustomKeysPersistence::load(),
                Some(changed_keys.to_string())
            );
        });
    }

    #[wasm_bindgen_test]
    fn a_deletion_removes_the_keys_from_the_signal_and_the_storage() {
        fixture::application_factory().in_scope(ScopeId::ROOT, || {
            let repository = fixture::repository_factory();
            let storage = repository.try_save_aggregate(&fixture::keys_factory());

            let keys = repository.try_delete_aggregate(&CustomKeysIdentity);

            assert_eq!(storage, Ok(()));
            assert!(matches!(keys, Ok(keys) if keys == fixture::keys_factory()));
            assert_eq!(*repository.keys.peek(), CustomKeys::default());
            assert_eq!(CustomKeysPersistence::load(), None);
        });
    }

    #[wasm_bindgen_test]
    fn every_identity_yields_the_present_keys() {
        fixture::application_factory().in_scope(ScopeId::ROOT, || {
            let repository = fixture::repository_factory();
            let keys = fixture::keys_factory();
            let storage = repository.try_save_aggregate(&keys);
            let identities = Identities::from_iter([CustomKeysIdentity]);

            let aggregates = repository.try_read_aggregates(&identities);

            assert_eq!(storage, Ok(()));
            assert_eq!(aggregates, Ok(Aggregates::from_iter([keys])));
        });
    }
}
