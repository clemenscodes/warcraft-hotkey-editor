use crate::game_reference::GameReference;
use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::{HotkeyTarget, HotkeyToken};
use keybind_core_modification::hotkey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyAssignment {
    game_reference: GameReference,
    target: HotkeyTarget,
    token: Option<HotkeyToken>,
}

impl From<(GameReference, HotkeyTarget, Option<HotkeyToken>)> for HotkeyAssignment {
    fn from(
        (game_reference, target, token): (GameReference, HotkeyTarget, Option<HotkeyToken>),
    ) -> Self {
        Self {
            game_reference,
            target,
            token,
        }
    }
}

impl Layer for HotkeyAssignment {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for HotkeyAssignment {
    type Outcome = ();

    fn change_aggregate(self, custom_keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let assignment = hotkey::HotkeyAssignment::from((self.target, self.token));
        let catalog = self.game_reference.catalog();
        let custom_keys = assignment.change_keys(catalog, custom_keys);
        Change::from((custom_keys, ()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_core_hotkey::{AbilityIdentity, ButtonRole};
    use keybind_core_layout::GridLayout;
    use keybind_core_slot::{CardContext, SlotIdentity};
    use std::sync::Arc;
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    mod fixture {
        use super::*;

        pub(super) fn game_reference_factory() -> GameReference {
            GameReference::from((catalog_factory(), ""))
        }

        pub(super) fn slot_identities_factory(
            game_reference: &GameReference,
        ) -> Arc<[SlotIdentity]> {
            let units = game_reference.catalog_grids().units().iter();
            let mut command_cards = units.filter_map(|unit_grids| {
                let command_grid = unit_grids.command_grids().first()?;
                let slot_identities: Arc<[SlotIdentity]> = command_grid.slot_identities().collect();
                let has_ability = matches!(
                    slot_identities.first(),
                    Some(SlotIdentity::Ability { .. })
                );
                has_ability.then_some(slot_identities)
            });
            command_cards
                .next()
                .expect("a unit has a command card that begins with an ability")
        }
    }

    #[test]
    fn an_assignment_changes_the_key_of_its_ability() {
        let game_reference = fixture::game_reference_factory();
        let slot_identities = fixture::slot_identities_factory(&game_reference);
        let slot_identity = slot_identities
            .first()
            .expect("the command card has a slot");
        let ability_identity = AbilityIdentity::from(slot_identity.object_identity());
        let target = HotkeyTarget::from((ability_identity, ButtonRole::default()));
        let token: HotkeyToken = "Q".parse().expect("the letter is a hotkey");
        let custom_keys = game_reference.parse_keys("");
        let assignment = HotkeyAssignment::from((game_reference, target, Some(token)));

        let change = assignment.change_aggregate(custom_keys);

        let changed_keys = change.aggregate();
        let grid_layout = GridLayout::default();
        let card_context = CardContext::default();
        let maybe_token = changed_keys.maybe_token(*slot_identity, card_context, &grid_layout);
        assert_eq!(maybe_token, Some(token));
    }
}
