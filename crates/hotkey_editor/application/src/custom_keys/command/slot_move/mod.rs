use crate::game_reference::GameReference;
use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_application::grid::GridBehavior;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;
use keybind_core_modification::hotkey::HotkeyPolicy;
use keybind_core_modification::movement;
use keybind_core_modification::movement::DisplacementPolicy;
use keybind_core_slot::SlotIdentity;
use std::sync::Arc;
use warcraft_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SlotMove {
    game_reference: GameReference,
    grid_layout: GridLayout,
    slot_identities: Arc<[SlotIdentity]>,
    source_slot: SlotIdentity,
    target: Coordinate,
    grid_behavior: GridBehavior,
    displacement_policy: DisplacementPolicy,
    hotkey_policy: HotkeyPolicy,
}

impl
    From<(
        GameReference,
        GridLayout,
        Arc<[SlotIdentity]>,
        SlotIdentity,
        Coordinate,
        GridBehavior,
    )> for SlotMove
{
    fn from(
        (game_reference, grid_layout, slot_identities, source_slot, target, grid_behavior): (
            GameReference,
            GridLayout,
            Arc<[SlotIdentity]>,
            SlotIdentity,
            Coordinate,
            GridBehavior,
        ),
    ) -> Self {
        Self {
            game_reference,
            grid_layout,
            slot_identities,
            source_slot,
            target,
            grid_behavior,
            displacement_policy: DisplacementPolicy::default(),
            hotkey_policy: HotkeyPolicy::default(),
        }
    }
}

impl SlotMove {
    pub fn set_displacement_policy(self, displacement_policy: DisplacementPolicy) -> Self {
        Self {
            displacement_policy,
            ..self
        }
    }

    pub fn set_hotkey_policy(self, hotkey_policy: HotkeyPolicy) -> Self {
        Self {
            hotkey_policy,
            ..self
        }
    }
}

impl Layer for SlotMove {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for SlotMove {
    type Outcome = ();

    fn change_aggregate(self, custom_keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let slot_move = movement::SlotMove::from((
            self.grid_layout,
            &*self.slot_identities,
            self.source_slot,
            self.target,
        ));
        let slot_move = self.grid_behavior.configure_move(slot_move);
        let slot_move = slot_move.set_displacement_policy(self.displacement_policy);
        let slot_move = slot_move.set_hotkey_policy(self.hotkey_policy);
        let catalog = self.game_reference.catalog();
        let custom_keys = slot_move.change_keys(catalog, custom_keys);
        Change::from((custom_keys, ()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn a_move_changes_the_slot_of_its_ability() {
        let game_reference = fixture::game_reference_factory();
        let slot_identities = fixture::slot_identities_factory(&game_reference);
        let source_slot = *slot_identities
            .first()
            .expect("the command card has a slot");
        let grid_behavior = GridBehavior::default();
        let card_context = grid_behavior.card_context();
        let custom_keys = game_reference.parse_keys("");
        let source = custom_keys.maybe_position(source_slot, card_context);
        let mut coordinates = GridLayout::coordinates();
        let target = coordinates.find(|coordinate| Some(*coordinate) != source);
        let target = target.expect("the command card has a second slot");
        let slot_move = SlotMove::from((
            game_reference,
            GridLayout::default(),
            slot_identities,
            source_slot,
            target,
            grid_behavior,
        ));
        let slot_move = slot_move.set_displacement_policy(DisplacementPolicy::Swap);
        let slot_move = slot_move.set_hotkey_policy(HotkeyPolicy::Constancy);

        let change = slot_move.change_aggregate(custom_keys);

        let position = change.aggregate().maybe_position(source_slot, card_context);
        assert_eq!(position, Some(target));
    }
}
