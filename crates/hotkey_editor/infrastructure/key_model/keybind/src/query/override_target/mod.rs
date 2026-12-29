use crate::model::KeyModel;
use crate::translation::Translation;
use hotkey_editor_application::custom_keys::query::OverrideTargetQuery;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTarget;
use keybind_application::command_card::{GridRole, ReplacementUnits, UnitGrids};
use keybind_application::custom_keys::CustomKeys;
use keybind_application::identity::ObjectIdentity;
use keybind_application::slot::SlotIdentity;
use keybind_application::slot::detail::{SlotDetail, SlotDetailQuery};

impl KeyModel {
    pub(super) fn resolve_target(
        &self,
        custom_keys: &CustomKeys,
        query: &OverrideTargetQuery,
    ) -> OverrideTarget {
        let unit_identity = query.unit_identity.resolve_counterpart();
        let grid_role = query.grid_role.resolve_counterpart();
        let unit_grids = self.game_reference.resolve_unit_grids(unit_identity);
        let selected_slot = query.selected_slot.resolve_counterpart();
        let selected_slot = selected_slot.filter(|selected_slot| {
            let mut command_grids = unit_grids.command_grids().iter();
            command_grids.any(|command_grid| {
                let mut slot_identities = command_grid.slot_identities();
                slot_identities.any(|slot_identity| slot_identity == *selected_slot)
            })
        });
        let slot_role = resolve_role(&unit_grids, selected_slot, grid_role);
        let active_slots = list_slots(&unit_grids, slot_role);
        let detail = selected_slot.map(|slot_identity| {
            let replacement_unit = self.maybe_replacement_unit(unit_identity, slot_identity);
            let detail_query = SlotDetailQuery::from((custom_keys, slot_identity))
                .set_grid_role(grid_role)
                .set_host_unit(Some(unit_identity))
                .set_replacement_unit(replacement_unit);
            SlotDetail::from((self.game_reference.catalog(), detail_query)).resolve_counterpart()
        });
        OverrideTarget {
            detail,
            active_slots: active_slots
                .map(|slot_identity| slot_identity.resolve_counterpart())
                .collect(),
        }
    }

    fn maybe_replacement_unit(
        &self,
        unit_identity: ObjectIdentity,
        slot_identity: SlotIdentity,
    ) -> Option<ObjectIdentity> {
        let SlotIdentity::Ability { ability_identity } = slot_identity else {
            return None;
        };
        let catalog = self.game_reference.catalog();
        let replacement_units = ReplacementUnits::from((catalog, unit_identity));
        replacement_units.maybe_replacement_unit(ability_identity.object_identity())
    }
}

fn list_slots(unit_grids: &UnitGrids, grid_role: GridRole) -> impl Iterator<Item = SlotIdentity> {
    let command_card = unit_grids.maybe_command_card(grid_role).into_iter();
    command_card.flat_map(|command_card| command_card.slot_identities())
}

fn resolve_role(
    unit_grids: &UnitGrids,
    selected_slot: Option<SlotIdentity>,
    grid_role: GridRole,
) -> GridRole {
    let mut construction_slots = list_slots(unit_grids, GridRole::BuildMenu);
    let has_construction_slot = construction_slots
        .any(|slot_identity| Some(slot_identity) == selected_slot);
    if grid_role == GridRole::MainCommand && has_construction_slot {
        GridRole::BuildMenu
    } else {
        grid_role
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tests::fixture::{
        ability_factory, answer, command_factory, model_factory, object_model_factory,
    };
    use hotkey_editor_application::custom_keys::KeysText;
    use hotkey_editor_application::game::model::GameModel;
    use hotkey_editor_application::game::query::unit::UnitGridsQuery;
    use hotkey_editor_application::slot::detail::DetailMark;
    use hotkey_editor_application::{command_card, identity, slot};
    use warcraft_application::ability::AbilityClass;
    use warcraft_application::catalog::record::object::definition::DefinitionRecord;

    fn target_factory(
        key_model: &KeyModel,
        text: &'static str,
        selected_slot: Option<slot::SlotIdentity>,
    ) -> OverrideTarget {
        let target_query = OverrideTargetQuery {
            unit_identity: identity::ObjectIdentity::from(text),
            selected_slot,
            grid_role: command_card::GridRole::MainCommand,
        };
        answer(key_model, &KeysText::default(), &target_query)
    }

    fn slots_factory(
        key_model: &KeyModel,
        text: &'static str,
        grid_role: command_card::GridRole,
    ) -> Vec<slot::SlotIdentity> {
        let unit_identity = identity::ObjectIdentity::from(text);
        let unit_grids = GameModel::answer_query(key_model, &UnitGridsQuery { unit_identity });
        unit_grids.select_slots(grid_role).to_vec()
    }

    #[test]
    fn a_missing_or_foreign_selection_has_no_detail() {
        let key_model = model_factory();
        let selections = [
            None,
            Some(ability_factory("AHbz")),
            Some(command_factory("zzzz")),
        ];
        let slot_identities = slots_factory(
            &key_model,
            "hfoo",
            command_card::GridRole::MainCommand,
        );

        for selected_slot in selections {
            let target = target_factory(&key_model, "hfoo", selected_slot);

            assert_eq!(target.detail, None);
            assert_eq!(target.active_slots.as_ref(), slot_identities);
        }
    }

    #[test]
    fn a_slot_of_the_build_menu_shows_the_slots_of_that_menu() {
        let key_model = model_factory();
        let slot_identities = slots_factory(&key_model, "hpea", command_card::GridRole::BuildMenu);
        let selected_slot = slot_identities.first().copied();

        let target = target_factory(&key_model, "hpea", selected_slot);

        let detail_slot = target.detail.map(|detail| detail.slot_identity);
        assert!(selected_slot.is_some());
        assert_eq!(detail_slot, selected_slot);
        assert_eq!(target.active_slots.as_ref(), slot_identities);
    }

    #[test]
    fn every_slot_of_a_unit_has_a_detail() {
        let key_model = model_factory();
        for text in ["hfoo", "hpea", "Hamg", "hkee", "obar", "ofrt", "hgry"] {
            let slot_identities = slots_factory(
                &key_model,
                text,
                command_card::GridRole::MainCommand,
            );
            for slot_identity in slot_identities {
                let target = target_factory(&key_model, text, Some(slot_identity));

                let detail_slot = target.detail.map(|detail| detail.slot_identity);
                assert_eq!(detail_slot, Some(slot_identity));
            }
        }
    }

    #[test]
    fn an_ability_with_an_off_state_describes_it_in_lines() {
        let key_model = model_factory();
        let target = target_factory(&key_model, "hfoo", Some(ability_factory("Adef")));

        let off_state = target.detail.and_then(|detail| detail.off_state);

        let off_state = off_state.expect("the ability has an off state");
        assert!(off_state.name.is_some());
        assert!(!off_state.description_lines.is_empty());
    }

    #[test]
    fn a_unit_of_a_barracks_has_a_replacement() {
        let key_model = model_factory();
        let details = slots_factory(&key_model, "obar", command_card::GridRole::MainCommand)
            .into_iter()
            .map(|slot_identity| target_factory(&key_model, "obar", Some(slot_identity)).detail);

        let mut replacements = details.flatten().flat_map(|detail| detail.replacement);

        assert!(replacements.any(|replacement| replacement.unit.text() == "otbk"));
    }

    #[test]
    fn a_plain_ability_in_a_skill_tree_only_informs() {
        let key_model = object_model_factory(|object| {
            if let DefinitionRecord::Ability { ability } = &mut object.definition {
                ability.maximum_level = 1;
                ability.class = AbilityClass::default();
            }
        });
        let target_query = OverrideTargetQuery {
            unit_identity: identity::ObjectIdentity::from("Hamg"),
            selected_slot: Some(ability_factory("AHbz")),
            grid_role: command_card::GridRole::HeroSkillTree,
        };

        let target = answer(&key_model, &KeysText::default(), &target_query);

        let detail = target.detail.expect("the hero has the ability");
        assert!(detail.has_mark(DetailMark::InformationPurpose),);
    }
}
