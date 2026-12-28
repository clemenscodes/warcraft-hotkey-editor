use crate::game_reference::GameReference;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use keybind_application::slot::detail::{SlotDetail, SlotDetailQuery};
use keybind_core_command_card::{GridRole, ReplacementUnits, UnitGrids};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct OverrideTargetView {
    detail: Option<SlotDetail>,
    active_slots: Rc<[SlotIdentity]>,
}

impl Layer for OverrideTargetView {
    type Layer = ApplicationLayer;
}

impl OverrideTargetView {
    pub fn maybe_detail(&self) -> Option<&SlotDetail> {
        self.detail.as_ref()
    }

    pub fn active_slots(&self) -> &Rc<[SlotIdentity]> {
        &self.active_slots
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OverrideTargetQuery {
    unit: ObjectIdentity,
    selected_slot: Option<SlotIdentity>,
    grid_role: GridRole,
}

impl From<(ObjectIdentity, Option<SlotIdentity>, GridRole)> for OverrideTargetQuery {
    fn from(
        (unit, selected_slot, grid_role): (ObjectIdentity, Option<SlotIdentity>, GridRole),
    ) -> Self {
        Self {
            unit,
            selected_slot,
            grid_role,
        }
    }
}

impl OverrideTargetQuery {
    pub fn answer(
        &self,
        game_reference: &GameReference,
        custom_keys: &CustomKeys,
    ) -> OverrideTargetView {
        let unit_grids = game_reference.resolve_unit_grids(self.unit);
        let owned_slot = self.maybe_owned_slot(&unit_grids);
        let grid_role = self.resolve_grid_role(&unit_grids, owned_slot);
        let command_card = unit_grids.maybe_command_card(grid_role);
        let slot_identities = command_card
            .into_iter()
            .flat_map(|command_card| command_card.slot_identities());
        OverrideTargetView {
            detail: owned_slot.map(|slot_identity| {
                self.resolve_detail(game_reference, custom_keys, slot_identity)
            }),
            active_slots: slot_identities.collect(),
        }
    }

    fn maybe_owned_slot(&self, unit_grids: &UnitGrids) -> Option<SlotIdentity> {
        self.selected_slot.filter(|selected_slot| {
            let mut slot_identities = unit_grids
                .command_grids()
                .iter()
                .flat_map(|command_grid| command_grid.slot_identities());
            slot_identities.any(|slot_identity| slot_identity == *selected_slot)
        })
    }

    fn resolve_grid_role(
        &self,
        unit_grids: &UnitGrids,
        owned_slot: Option<SlotIdentity>,
    ) -> GridRole {
        let build_menu = unit_grids.maybe_command_card(GridRole::BuildMenu);
        let mut construction_slots = build_menu
            .into_iter()
            .flat_map(|command_card| command_card.slot_identities());
        let has_construction_slot = construction_slots
            .any(|slot_identity| Some(slot_identity) == owned_slot);
        if self.grid_role == GridRole::MainCommand && has_construction_slot {
            GridRole::BuildMenu
        } else {
            self.grid_role
        }
    }

    fn resolve_detail(
        &self,
        game_reference: &GameReference,
        custom_keys: &CustomKeys,
        slot_identity: SlotIdentity,
    ) -> SlotDetail {
        let catalog = game_reference.catalog();
        let replacement_units = ReplacementUnits::from((catalog, self.unit));
        let replacement_unit = match slot_identity {
            SlotIdentity::Ability { ability_identity } => {
                replacement_units.maybe_replacement_unit(ability_identity.object_identity())
            }
            SlotIdentity::OffState { .. } | SlotIdentity::Command { .. } => None,
        };
        let detail_query = SlotDetailQuery::from((custom_keys, slot_identity))
            .set_grid_role(self.grid_role)
            .set_host_unit(Some(self.unit))
            .set_replacement_unit(replacement_unit);
        SlotDetail::from((catalog, detail_query))
    }
}

impl Layer for OverrideTargetQuery {
    type Layer = ApplicationLayer;
}

impl Query for OverrideTargetQuery {
    type Output = OverrideTargetView;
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

        pub(super) fn unit_slot_factory(
            game_reference: &GameReference,
        ) -> (ObjectIdentity, SlotIdentity) {
            let units = game_reference.catalog_grids().units().iter();
            let mut unit_slots = units.filter_map(|unit_grids| {
                let main_grid = unit_grids.command_grids().first()?;
                let slot_identity = main_grid.slot_identities().next()?;
                Some((unit_grids.unit_identity(), slot_identity))
            });
            unit_slots.next().expect("a unit has a command card")
        }
    }

    #[test]
    fn a_missing_selection_has_no_detail() {
        let game_reference = fixture::game_reference_factory();
        let (unit, _) = fixture::unit_slot_factory(&game_reference);
        let query = OverrideTargetQuery::from((unit, None, GridRole::MainCommand));

        let view = query.answer(&game_reference, &CustomKeys::default());

        assert_eq!(view.maybe_detail(), None);
        assert!(!view.active_slots().is_empty());
    }

    #[test]
    fn a_slot_of_the_unit_has_a_detail() {
        let game_reference = fixture::game_reference_factory();
        let (unit, slot_identity) = fixture::unit_slot_factory(&game_reference);
        let query = OverrideTargetQuery::from((unit, Some(slot_identity), GridRole::MainCommand));

        let view = query.answer(&game_reference, &CustomKeys::default());

        let detail = view.maybe_detail().map(|detail| detail.slot_identity());
        assert_eq!(detail, Some(slot_identity));
    }

    #[test]
    fn a_slot_of_a_command_identity_has_no_detail() {
        let game_reference = fixture::game_reference_factory();
        let (unit, _) = fixture::unit_slot_factory(&game_reference);
        let command_identity = ObjectIdentity::new("zzzz");
        let command_slot = SlotIdentity::Command { command_identity };
        let query = OverrideTargetQuery::from((unit, Some(command_slot), GridRole::MainCommand));

        let view = query.answer(&game_reference, &CustomKeys::default());

        assert_eq!(view.maybe_detail(), None);
    }

    #[test]
    fn a_slot_of_the_build_menu_shows_the_slots_of_that_menu() {
        let game_reference = fixture::game_reference_factory();
        let unit = ObjectIdentity::new("hpea");
        let unit_grids = game_reference.resolve_unit_grids(unit);
        let build_menu = unit_grids.maybe_command_card(GridRole::BuildMenu);
        let slot_identities = build_menu.map(|command_card| command_card.slot_identities());
        let active_slots: Vec<SlotIdentity> = slot_identities.into_iter().flatten().collect();
        let construction_slot = active_slots.first().copied();
        let query = OverrideTargetQuery::from((unit, construction_slot, GridRole::MainCommand));

        let view = query.answer(&game_reference, &CustomKeys::default());

        assert!(view.maybe_detail().is_some());
        assert_eq!(view.active_slots().as_ref(), active_slots);
    }

    #[test]
    fn an_ability_of_the_unit_has_a_detail() {
        let game_reference = fixture::game_reference_factory();
        let unit = ObjectIdentity::new("hpea");
        let unit_grids = game_reference.resolve_unit_grids(unit);
        let main_command = unit_grids.maybe_command_card(GridRole::MainCommand);
        let slot_identities = main_command.map(|command_card| command_card.slot_identities());
        let mut slot_identities = slot_identities.into_iter().flatten();
        let ability_slot = slot_identities
            .find(|slot| matches!(slot, SlotIdentity::Ability { .. }));
        let query = OverrideTargetQuery::from((unit, ability_slot, GridRole::MainCommand));

        let view = query.answer(&game_reference, &CustomKeys::default());

        let detail_slot = view.maybe_detail().map(|detail| detail.slot_identity());
        assert!(ability_slot.is_some());
        assert_eq!(detail_slot, ability_slot);
    }
}
