use crate::model::KeyModel;
use crate::translation::Translation;
use domain_driven_design_application::change::Change;
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::custom_keys::command::keys_import::BindingCount;
use hotkey_editor_application::custom_keys::command::{
    BindingSwap, ConflictResolution, HotkeyAssignment, KeysCommand, KeysImport, LayoutAdoption,
    SlotMove, SystemHotkeyAssignment,
};
use hotkey_editor_application::custom_keys::model::KeyChangeModel;
use keybind_application::grid::GridBehavior;
use keybind_application::modification::hotkey::HotkeyPolicy;
use keybind_application::modification::layout::LayoutAssignment;
use keybind_application::modification::movement::DisplacementPolicy;
use keybind_application::modification::{hotkey, movement, resolution};

impl KeyChangeModel<BindingSwap> for KeyModel {
    fn change_text(
        &self,
        keys_text: &KeysText,
        command: BindingSwap,
    ) -> Change<KeysText, <BindingSwap as KeysCommand>::Outcome> {
        let custom_keys = self.resolve_keys(keys_text);
        let source = command.source.resolve_counterpart();
        let custom_keys = custom_keys
            .swap_system_hotkeys(source, command.target.resolve_counterpart());
        Change::from((self.resolve_text(custom_keys), ()))
    }
}

impl KeyChangeModel<ConflictResolution> for KeyModel {
    fn change_text(
        &self,
        keys_text: &KeysText,
        _: ConflictResolution,
    ) -> Change<KeysText, <ConflictResolution as KeysCommand>::Outcome> {
        let custom_keys = self.resolve_keys(keys_text);
        let resolution = resolution::ConflictResolution::from((
            self.game_reference.catalog(),
            self.game_reference.catalog_grids(),
            custom_keys,
        ));
        let keys_text = self.resolve_text(resolution.custom_keys().clone());
        Change::from((keys_text, resolution.plan().resolve_counterpart()))
    }
}

impl KeyChangeModel<HotkeyAssignment> for KeyModel {
    fn change_text(
        &self,
        keys_text: &KeysText,
        command: HotkeyAssignment,
    ) -> Change<KeysText, <HotkeyAssignment as KeysCommand>::Outcome> {
        let custom_keys = self.resolve_keys(keys_text);
        let hotkey_target = command.target.resolve_counterpart();
        let assignment = hotkey::HotkeyAssignment::from((
            hotkey_target,
            command.hotkey_token.resolve_counterpart(),
        ));
        let custom_keys = assignment.change_keys(self.game_reference.catalog(), custom_keys);
        Change::from((self.resolve_text(custom_keys), ()))
    }
}

impl KeyChangeModel<KeysImport> for KeyModel {
    fn change_text(
        &self,
        _: &KeysText,
        command: KeysImport,
    ) -> Change<KeysText, <KeysImport as KeysCommand>::Outcome> {
        let keys_import = self.game_reference.import_text(&command.text);
        let binding_count = BindingCount {
            ability_count: keys_import.ability_count(),
            command_count: keys_import.command_count(),
        };
        let keys_text = self.resolve_text(keys_import.custom_keys().clone());
        Change::from((keys_text, binding_count))
    }
}

impl KeyChangeModel<LayoutAdoption> for KeyModel {
    fn change_text(
        &self,
        keys_text: &KeysText,
        command: LayoutAdoption,
    ) -> Change<KeysText, <LayoutAdoption as KeysCommand>::Outcome> {
        let custom_keys = self.resolve_keys(keys_text);
        let assignment = LayoutAssignment::from(command.grid_layout.resolve_counterpart());
        let layout_change = assignment.change_keys(self.game_reference.catalog(), custom_keys);
        let keys_text = self.resolve_text(layout_change.custom_keys().clone());
        Change::from((keys_text, layout_change.change_count()))
    }
}

impl KeyChangeModel<SlotMove> for KeyModel {
    fn change_text(
        &self,
        keys_text: &KeysText,
        command: SlotMove,
    ) -> Change<KeysText, <SlotMove as KeysCommand>::Outcome> {
        let custom_keys = self.resolve_keys(keys_text);
        let slot_identities: Vec<_> = command.slot_identities.resolve_counterpart();
        let slot_move = movement::SlotMove::from((
            command.grid_layout.resolve_counterpart(),
            slot_identities.as_slice(),
            command.source_slot.resolve_counterpart(),
            command.target.resolve_counterpart(),
        ));
        let grid_behavior: GridBehavior = command.grid_behavior.resolve_counterpart();
        let slot_move = grid_behavior.configure_move(slot_move);
        let slot_move = slot_move.set_displacement_policy(if command.has_displacement {
            DisplacementPolicy::Swap
        } else {
            DisplacementPolicy::Obstruction
        });
        let slot_move = slot_move.set_hotkey_policy(if command.has_hotkey_update {
            HotkeyPolicy::GridLetter
        } else {
            HotkeyPolicy::Constancy
        });
        let custom_keys = slot_move.change_keys(self.game_reference.catalog(), custom_keys);
        Change::from((self.resolve_text(custom_keys), ()))
    }
}

impl KeyChangeModel<SystemHotkeyAssignment> for KeyModel {
    fn change_text(
        &self,
        keys_text: &KeysText,
        command: SystemHotkeyAssignment,
    ) -> Change<KeysText, <SystemHotkeyAssignment as KeysCommand>::Outcome> {
        let custom_keys = self.resolve_keys(keys_text);
        let section = command.section.resolve_counterpart();
        let custom_keys = custom_keys
            .set_system_hotkey(section, command.key_code.resolve_counterpart());
        Change::from((self.resolve_text(custom_keys), ()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tests::fixture::{ability_factory, change, model_factory};
    use hotkey_editor_application::coordinate::{Column, Coordinate, Row};
    use hotkey_editor_application::custom_keys::model::KeyQueryModel;
    use hotkey_editor_application::custom_keys::query::{
        CollisionSummaryQuery, NormalFormQuery, OccupantQuery, OverrideTargetQuery,
        ResolutionPreviewQuery, SlotBindingQuery,
    };
    use hotkey_editor_application::grid;
    use hotkey_editor_application::grid::layout::GridLayout;
    use hotkey_editor_application::hotkey::{
        AbilityIdentity, ButtonRole, HotkeyTarget, HotkeyToken,
    };
    use hotkey_editor_application::identity::ObjectIdentity;
    use hotkey_editor_application::key::KeyCode;
    use std::sync::Arc;

    fn key_code(key_model: &KeyModel, keys_text: &KeysText, text: &'static str) -> KeyCode {
        let section = ObjectIdentity::from(text);
        let binding = key_model.answer_query(keys_text, &SlotBindingQuery { section });
        binding.expect("the section has a hotkey").key_code
    }

    fn ability_token(key_model: &KeyModel, keys_text: &KeysText) -> Option<HotkeyToken> {
        let target_query = OverrideTargetQuery {
            unit_identity: ObjectIdentity::from("Hamg"),
            selected_slot: Some(ability_factory("AHbz")),
            grid_role: Default::default(),
        };
        let target = key_model.answer_query(keys_text, &target_query);
        target.detail.and_then(|detail| detail.hotkey_token)
    }

    #[test]
    fn a_swap_exchanges_the_keys_of_two_sections() {
        let key_model = model_factory();
        let keys_text = KeysText::from("[Ctr1]\nHotkey=9\n[Ctr2]\nHotkey=32");
        let binding_swap = BindingSwap {
            source: ObjectIdentity::from("Ctr1"),
            target: ObjectIdentity::from("Ctr2"),
        };

        let (keys_text, ()) = change(&key_model, &keys_text, binding_swap);

        let key_codes = ["Ctr1", "Ctr2"].map(|text| key_code(&key_model, &keys_text, text));
        assert_eq!(key_codes, [KeyCode::SpaceKey, KeyCode::TabKey]);
    }

    #[test]
    fn an_assignment_changes_the_key_of_its_section() {
        let key_model = model_factory();
        let assignment = SystemHotkeyAssignment {
            section: ObjectIdentity::from("Ctr1"),
            key_code: KeyCode::SpaceKey,
        };

        let (keys_text, ()) = change(&key_model, &KeysText::default(), assignment);

        assert_eq!(key_code(&key_model, &keys_text, "Ctr1"), KeyCode::SpaceKey);
        assert!(keys_text.text().contains("[Ctr1]\nHotkey=32\n"));
    }

    #[test]
    fn an_assignment_changes_the_key_of_its_ability() {
        let key_model = model_factory();
        let ability_identity = AbilityIdentity::from(ObjectIdentity::from("AHbz"));
        let assignment = HotkeyAssignment {
            target: HotkeyTarget::from((ability_identity, ButtonRole::OnButton)),
            hotkey_token: Some(HotkeyToken::EscapeKey),
        };

        let (keys_text, ()) = change(&key_model, &KeysText::default(), assignment);

        let hotkey_token = ability_token(&key_model, &keys_text);
        assert_eq!(hotkey_token, Some(HotkeyToken::EscapeKey));
    }

    #[test]
    fn a_resolution_adopts_the_plan_it_reports() {
        let key_model = model_factory();
        let keys_text = KeysText::default();
        let grid_layout = GridLayout::default();
        let summary_query = CollisionSummaryQuery { grid_layout };
        let preview = key_model.answer_query(&keys_text, &ResolutionPreviewQuery);
        let default_summary = key_model.answer_query(&keys_text, &summary_query);

        let (keys_text, plan) = change(&key_model, &keys_text, ConflictResolution);

        let summary = key_model.answer_query(&keys_text, &summary_query);
        assert!(!plan.moves.is_empty());
        assert_eq!(plan, preview);
        assert!(summary.group_count < default_summary.group_count);
    }

    #[test]
    fn an_import_counts_the_bindings_of_its_text() {
        let key_model = model_factory();
        let text = String::from("[AHbz]\nHotkey=Q\n[CmdMove]\nHotkey=W");

        let (keys_text, count) = change(&key_model, &KeysText::default(), KeysImport { text });

        let normal_form = key_model.answer_query(&keys_text, &NormalFormQuery);
        assert!(count.ability_count >= 1);
        assert!(count.command_count >= 1);
        assert_eq!(normal_form, keys_text);
    }

    #[test]
    fn a_second_adoption_of_a_layout_changes_no_hotkey() {
        let key_model = model_factory();
        let grid_layout = "WQERASDFZXCV".parse().expect("the text is a layout");
        let adoption = LayoutAdoption { grid_layout };

        let (keys_text, change_count) = change(&key_model, &KeysText::default(), adoption.clone());
        let (next_text, next_count) = change(&key_model, &keys_text, adoption);

        assert!(change_count > 0);
        assert_eq!(next_count, 0);
        assert_eq!(next_text, keys_text);
    }

    #[test]
    fn a_move_changes_the_slot_of_its_ability() {
        let key_model = model_factory();
        let slot_identities: Arc<[_]> = Arc::from(["AHbz", "AHwe"].map(ability_factory));
        let target = Coordinate::from((Column::RightEdge, Row::Top));
        for (has_displacement, has_hotkey_update) in [(true, true), (false, false)] {
            let slot_move = SlotMove {
                grid_layout: GridLayout::default(),
                slot_identities: slot_identities.clone(),
                source_slot: ability_factory("AHbz"),
                target,
                grid_behavior: grid::GridBehavior::CommandCard,
                has_displacement,
                has_hotkey_update,
            };

            let (keys_text, ()) = change(&key_model, &KeysText::default(), slot_move);

            let occupant_query = OccupantQuery {
                slot_identities: slot_identities.clone(),
                grid_behavior: grid::GridBehavior::CommandCard,
                coordinate: target,
            };
            let occupant = key_model.answer_query(&keys_text, &occupant_query);
            let letter = GridLayout::default().letter(target);
            let hotkey_token = ability_token(&key_model, &keys_text);
            assert_eq!(occupant, Some(ability_factory("AHbz")));
            assert_eq!(
                hotkey_token == Some(HotkeyToken::from(letter)),
                has_hotkey_update
            );
        }
    }
}
