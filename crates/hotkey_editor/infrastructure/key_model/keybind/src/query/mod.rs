mod override_target;

use crate::model::KeyModel;
use crate::translation::Translation;
use domain_driven_design_application::query::Query;
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::custom_keys::model::KeyQueryModel;
use hotkey_editor_application::custom_keys::query::slot_binding::SlotBinding;
use hotkey_editor_application::custom_keys::query::{
    CollisionSummaryQuery, CrossUnitCollisionQuery, DropQuery, GridQuery, HotkeyConflictQuery,
    NormalFormQuery, OccupantQuery, OverrideTargetQuery, ResolutionPreviewQuery, SlotBindingQuery,
    TemplateGalleryQuery, UnitCollisionQuery,
};
use hotkey_editor_application::game::model::GameModel;
use hotkey_editor_application::game::query::unit::UnitGridsQuery;
use hotkey_editor_application::game::query::{SlotNameQuery, SystemHotkeysQuery};
use hotkey_editor_application::grid::DropDecision;
use hotkey_editor_application::grid::layout::GridLayout;
use keybind_application::collision::CollisionSummary;
use keybind_application::collision::cross_unit_report::CrossUnitCollisionReport;
use keybind_application::collision::unit_report::UnitCollisionReport;
use keybind_application::command_card::SlotName;
use keybind_application::custom_keys::CustomKeys;
use keybind_application::grid::{self, Grid, drop};
use keybind_application::modification::hotkey::CardHotkeys;
use keybind_application::modification::resolution::ConflictResolution;
use keybind_application::system_hotkey::{SystemHotkeyOverview, SystemHotkeyQuery};
use keybind_application::template::TemplatePreview;

impl KeyModel {
    fn resolve_cross_unit_report(&self, custom_keys: &CustomKeys) -> CrossUnitCollisionReport {
        let catalog = self.game_reference.catalog();
        let catalog_grids = self.game_reference.catalog_grids();
        CrossUnitCollisionReport::from((catalog, catalog_grids, custom_keys))
    }

    fn resolve_unit_report(
        &self,
        custom_keys: &CustomKeys,
        grid_layout: &GridLayout,
    ) -> UnitCollisionReport {
        let catalog = self.game_reference.catalog();
        let catalog_grids = self.game_reference.catalog_grids();
        let grid_layout = grid_layout.resolve_counterpart();
        UnitCollisionReport::from((catalog, catalog_grids, custom_keys, &grid_layout))
    }
}

impl KeyQueryModel<CollisionSummaryQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &CollisionSummaryQuery,
    ) -> <CollisionSummaryQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        let cross_unit_report = self.resolve_cross_unit_report(&custom_keys);
        let unit_report = self.resolve_unit_report(&custom_keys, &query.grid_layout);
        CollisionSummary::from((&cross_unit_report, &unit_report)).resolve_counterpart()
    }
}

impl KeyQueryModel<CrossUnitCollisionQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        _: &CrossUnitCollisionQuery,
    ) -> <CrossUnitCollisionQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        self.resolve_cross_unit_report(&custom_keys)
            .resolve_counterpart()
    }
}

impl KeyQueryModel<UnitCollisionQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &UnitCollisionQuery,
    ) -> <UnitCollisionQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        let unit_report = self.resolve_unit_report(&custom_keys, &query.grid_layout);
        unit_report.resolve_counterpart()
    }
}

impl KeyQueryModel<DropQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &DropQuery,
    ) -> <DropQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        let slot_identities: Vec<_> = query.slot_identities.resolve_counterpart();
        let drop_query = drop::DropQuery::from((
            &custom_keys,
            slot_identities.as_slice(),
            query.grid_behavior.resolve_counterpart(),
            query.source.resolve_counterpart(),
            query.target.resolve_counterpart(),
        ));
        let catalog = self.game_reference.catalog();
        match drop::DropDecision::from((catalog, drop_query)) {
            drop::DropDecision::Permission => DropDecision::Permission,
            drop::DropDecision::Obstruction { ability_name } => {
                DropDecision::Obstruction { ability_name }
            }
        }
    }
}

impl KeyQueryModel<GridQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &GridQuery,
    ) -> <GridQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        let slot_identities: Vec<_> = query.slot_identities.resolve_counterpart();
        let draggable_slots: Vec<_> = query.draggable_slots.resolve_counterpart();
        let grid_layout = query.grid_layout.resolve_counterpart();
        let grid_query = grid::GridQuery::from((
            &custom_keys,
            slot_identities.as_slice(),
            grid_layout,
        ));
        let grid_query = grid_query
            .set_grid_behavior(query.grid_behavior.resolve_counterpart())
            .set_selection(query.selection.resolve_counterpart())
            .set_tier_selection(query.tier_selection.resolve_counterpart())
            .set_draggable_slots(&draggable_slots);
        let grid = Grid::from((self.game_reference.catalog(), grid_query));
        grid.tiles().resolve_counterpart()
    }
}

impl KeyQueryModel<HotkeyConflictQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &HotkeyConflictQuery,
    ) -> <HotkeyConflictQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        let slot_identities: Vec<_> = query.slot_identities.resolve_counterpart();
        let grid_layout = query.grid_layout.resolve_counterpart();
        let card_hotkeys = CardHotkeys::from((
            grid_layout,
            query.card_context.resolve_counterpart(),
        ));
        let hotkey_conflict = card_hotkeys.maybe_conflict(
            self.game_reference.catalog(),
            &custom_keys,
            &slot_identities,
            query.object_identity.resolve_counterpart(),
            query.hotkey_token.resolve_counterpart(),
        );
        hotkey_conflict.map(|conflict| conflict.slot_name().to_string())
    }
}

impl KeyQueryModel<OccupantQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &OccupantQuery,
    ) -> <OccupantQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        let slot_identities: Vec<_> = query.slot_identities.resolve_counterpart();
        let card_context = query.grid_behavior.card_context().resolve_counterpart();
        let coordinate = query.coordinate.resolve_counterpart();
        let occupant = custom_keys.maybe_slot(&slot_identities, card_context, coordinate);
        occupant.resolve_counterpart()
    }
}

impl KeyQueryModel<NormalFormQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        _: &NormalFormQuery,
    ) -> <NormalFormQuery as Query>::Output {
        self.resolve_normal_form(keys_text)
    }
}

impl KeyQueryModel<ResolutionPreviewQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        _: &ResolutionPreviewQuery,
    ) -> <ResolutionPreviewQuery as Query>::Output {
        let resolution = ConflictResolution::from((
            self.game_reference.catalog(),
            self.game_reference.catalog_grids(),
            self.resolve_keys(keys_text),
        ));
        resolution.plan().resolve_counterpart()
    }
}

impl KeyQueryModel<SlotBindingQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &SlotBindingQuery,
    ) -> <SlotBindingQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        let hotkey_query = SystemHotkeyQuery::from(&custom_keys);
        let catalog = self.game_reference.catalog();
        let overview = SystemHotkeyOverview::from((catalog, hotkey_query));
        let section = query.section.resolve_counterpart();
        let effective_hotkey = overview.maybe_view(section)?.effective_hotkey();
        let collisions = overview.list_collisions(section, effective_hotkey);
        let colliding_names = collisions.map(|collision| String::from(collision.comment()));
        let key_conflicts = overview.resolve_conflicts(section, effective_hotkey.modifier());
        let key_codes = catalog.system_hotkeys().iter();
        let key_codes = key_codes
            .flat_map(|system_hotkey| overview.maybe_view(system_hotkey.section()))
            .map(|view| view.effective_hotkey().key_code());
        let key_comments = key_codes
            .map(|key_code| (key_code, key_conflicts.comments(key_code).to_vec()))
            .filter(|(_, comments)| !comments.is_empty())
            .map(|(key_code, comments)| (key_code.resolve_counterpart(), comments));
        Some(SlotBinding {
            label: effective_hotkey.to_string(),
            key_code: effective_hotkey.key_code().resolve_counterpart(),
            colliding_names: colliding_names.collect(),
            key_conflicts: key_comments.collect(),
        })
    }
}

impl KeyQueryModel<TemplateGalleryQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &TemplateGalleryQuery,
    ) -> <TemplateGalleryQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        let unit_grids = self
            .game_reference
            .resolve_unit_grids(query.unit_identity.resolve_counterpart());
        let catalog = self.game_reference.catalog();
        let previews = self.templates.templates().map(|template| {
            TemplatePreview::from((catalog, &unit_grids, &custom_keys, template))
                .resolve_counterpart()
        });
        previews.collect()
    }
}

impl KeyQueryModel<OverrideTargetQuery> for KeyModel {
    fn answer_query(
        &self,
        keys_text: &KeysText,
        query: &OverrideTargetQuery,
    ) -> <OverrideTargetQuery as Query>::Output {
        let custom_keys = self.resolve_keys(keys_text);
        self.resolve_target(&custom_keys, query)
    }
}

impl GameModel<UnitGridsQuery> for KeyModel {
    fn answer_query(&self, query: &UnitGridsQuery) -> <UnitGridsQuery as Query>::Output {
        let unit_identity = query.unit_identity.resolve_counterpart();
        self.game_reference
            .resolve_unit_grids(unit_identity)
            .resolve_counterpart()
    }
}

impl GameModel<SystemHotkeysQuery> for KeyModel {
    fn answer_query(&self, _: &SystemHotkeysQuery) -> <SystemHotkeysQuery as Query>::Output {
        self.game_reference
            .catalog()
            .system_hotkeys()
            .resolve_counterpart()
    }
}

impl GameModel<SlotNameQuery> for KeyModel {
    fn answer_query(&self, query: &SlotNameQuery) -> <SlotNameQuery as Query>::Output {
        let slot_identity = query.slot_identity.resolve_counterpart();
        SlotName::from((self.game_reference.catalog(), slot_identity)).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tests::fixture::{
        ability_factory, answer, change, model_factory, object_model_factory,
    };
    use hotkey_editor_application::command_card::GridRole;
    use hotkey_editor_application::coordinate::{Column, Coordinate, Row};
    use hotkey_editor_application::custom_keys::command::{ConflictResolution, HotkeyAssignment};
    use hotkey_editor_application::grid::tile::TileMark;
    use hotkey_editor_application::grid::{GridBehavior, SlotSelection, TierSelection};
    use hotkey_editor_application::hotkey::{
        AbilityIdentity, ButtonRole, HotkeyTarget, HotkeyToken,
    };
    use hotkey_editor_application::identity::ObjectIdentity;
    use hotkey_editor_application::slot::{CardContext, SlotIdentity};
    use std::sync::Arc;
    use warcraft_application::catalog::record::object::definition::DefinitionRecord;

    fn hero_slots() -> Arc<[SlotIdentity]> {
        Arc::from(["AHbz", "AHwe", "AHab", "AHmt"].map(ability_factory))
    }

    #[test]
    fn the_default_keys_have_the_collisions_they_count() {
        let key_model = model_factory();
        let keys_text = KeysText::default();
        let grid_layout = GridLayout::default();

        let summary = answer(
            &key_model,
            &keys_text,
            &CollisionSummaryQuery { grid_layout },
        );
        let cross_unit_report = answer(&key_model, &keys_text, &CrossUnitCollisionQuery);
        let unit_report = answer(&key_model, &keys_text, &UnitCollisionQuery { grid_layout });

        assert_eq!(summary.group_count, cross_unit_report.position_groups.len());
        assert_eq!(
            summary.count_collisions() > 0,
            !unit_report.conflicts.is_empty() || summary.group_count > 0
        );
    }

    #[test]
    fn a_normal_form_is_its_own_normal_form() {
        let key_model = model_factory();

        let normal_form = answer(&key_model, &KeysText::default(), &NormalFormQuery);

        assert_eq!(
            answer(&key_model, &normal_form, &NormalFormQuery),
            normal_form
        );
    }

    #[test]
    fn a_grid_shows_the_slots_of_a_unit() {
        let key_model = model_factory();
        let slot_identity = ability_factory("AHbz");
        for (grid_behavior, card_context) in [
            (GridBehavior::CommandCard, CardContext::CommandCard),
            (GridBehavior::ResearchMenu, CardContext::ResearchMenu),
            (GridBehavior::AlternateForm, CardContext::CommandCard),
        ] {
            let object_identity = slot_identity.object_identity();
            let grid_query = GridQuery {
                slot_identities: hero_slots(),
                grid_layout: GridLayout::default(),
                grid_behavior,
                selection: Some(SlotSelection::from((slot_identity, card_context))),
                tier_selection: TierSelection::default().set_tier_index(object_identity, 1),
                draggable_slots: hero_slots(),
            };

            let tiles = answer(&key_model, &KeysText::default(), &grid_query);

            let mut slot_tiles = tiles.iter();
            let tile = slot_tiles.find(|tile| tile.slot_identity == Some(slot_identity));
            let tile = tile.expect("the grid shows the ability");
            assert_eq!(tiles.len(), GridLayout::CELL_COUNT);
            assert!(tile.icon.is_some());
            assert!(tile.has_mark(TileMark::Selection));
        }
    }

    #[test]
    fn an_occupant_is_the_slot_of_its_coordinate() {
        let key_model = model_factory();
        let coordinates = GridLayout::resolve_coordinates().map(|coordinate| {
            answer(
                &key_model,
                &KeysText::default(),
                &OccupantQuery {
                    slot_identities: hero_slots(),
                    grid_behavior: GridBehavior::CommandCard,
                    coordinate,
                },
            )
        });

        let occupants: Vec<SlotIdentity> = coordinates.flatten().collect();

        assert_eq!(occupants.len(), hero_slots().len());
    }

    #[test]
    fn a_key_of_another_slot_is_a_conflict() {
        let key_model = model_factory();
        let ability_identity = AbilityIdentity::from(ObjectIdentity::from("AHwe"));
        let assignment = HotkeyAssignment {
            target: HotkeyTarget::from((ability_identity, ButtonRole::OnButton)),
            hotkey_token: Some(HotkeyToken::EscapeKey),
        };
        let keys_text = KeysText::default();
        let (keys_text, ()) = change(&key_model, &keys_text, assignment);
        let conflict_query = HotkeyConflictQuery {
            slot_identities: hero_slots(),
            card_context: CardContext::CommandCard,
            grid_layout: GridLayout::default(),
            object_identity: ObjectIdentity::from("AHbz"),
            hotkey_token: HotkeyToken::EscapeKey,
        };
        let slot_query = HotkeyConflictQuery {
            object_identity: ObjectIdentity::from("AHwe"),
            ..conflict_query.clone()
        };

        let conflict = answer(&key_model, &keys_text, &conflict_query);
        let slot_conflict = answer(&key_model, &keys_text, &slot_query);

        let slot_identity = ability_factory("AHwe");
        let slot_name = GameModel::answer_query(&key_model, &SlotNameQuery { slot_identity });
        assert_eq!(conflict, Some(slot_name));
        assert_eq!(slot_conflict, None);
    }

    #[test]
    fn a_drop_on_the_off_state_of_an_ability_is_obstructed() {
        let key_model = model_factory();
        let slot_identities: Arc<[SlotIdentity]> = Arc::from(["AHds", "Amil"].map(ability_factory));
        let text = "[AHds]\nButtonpos=0,0\n[Amil]\nButtonpos=1,2\nUnbuttonpos=2,2";
        let targets = [
            (Column::RightCenter, Row::Bottom),
            (Column::RightEdge, Row::Top),
        ];

        let decisions = targets.map(|target| {
            let drop_query = DropQuery {
                slot_identities: slot_identities.clone(),
                grid_behavior: GridBehavior::CommandCard,
                source: Coordinate::from((Column::LeftEdge, Row::Top)),
                target: Coordinate::from(target),
            };
            answer(&key_model, &KeysText::from(text), &drop_query)
        });

        let slot_identity = ability_factory("Amil");
        let ability_name = GameModel::answer_query(&key_model, &SlotNameQuery { slot_identity });
        let obstruction = DropDecision::Obstruction { ability_name };
        assert_eq!(decisions, [obstruction, DropDecision::Permission]);
    }

    #[test]
    fn a_binding_names_the_sections_of_its_key() {
        let key_model = model_factory();
        let keys_text = KeysText::from("[Ctr1]\nHotkey=9\n[Ctr2]\nHotkey=9");
        let sections = ["Ctr1", "zzzz"].map(ObjectIdentity::from);

        let bindings = sections
            .map(|section| answer(&key_model, &keys_text, &SlotBindingQuery { section }));

        let [Some(binding), None] = bindings else {
            panic!("only the first section has a hotkey");
        };
        let key_conflicts = binding.key_conflicts.get(&binding.key_code);
        assert!(!binding.label.is_empty());
        assert!(
            binding
                .colliding_names
                .contains(&String::from("Ctrl group 2"))
        );
        assert_eq!(key_conflicts, Some(&binding.colliding_names));
    }

    #[test]
    fn a_gallery_shows_every_template_with_its_grids() {
        let key_model = model_factory();
        let unit_identity = ObjectIdentity::from("Hamg");

        let previews = answer(
            &key_model,
            &KeysText::default(),
            &TemplateGalleryQuery { unit_identity },
        );

        let tile_counts = previews
            .iter()
            .map(|preview| [preview.command_tiles.len(), preview.research_tiles.len()]);
        assert!(!previews.is_empty());
        assert!(
            tile_counts
                .into_iter()
                .all(|counts| counts == [GridLayout::CELL_COUNT; 2])
        );
    }

    #[test]
    fn a_resolution_without_a_change_previews_the_same_plan_again() {
        let key_model = model_factory();
        let (keys_text, _) = change(&key_model, &KeysText::default(), ConflictResolution);

        let plans = [&keys_text, &keys_text]
            .map(|keys_text| answer(&key_model, keys_text, &ResolutionPreviewQuery));

        let [plan, next_plan] = plans;
        assert_eq!(plan, next_plan);
    }

    #[test]
    fn a_unit_has_the_grids_of_its_roles() {
        let key_model = model_factory();
        let units = ["hpea", "Hamg", "etol", "zzzz"].map(ObjectIdentity::from);

        let roles = units.map(|unit_identity| {
            let unit_grids = GameModel::answer_query(&key_model, &UnitGridsQuery { unit_identity });
            assert_eq!(unit_grids.unit_identity, unit_identity);
            let command_grids = unit_grids.command_grids.into_iter();
            command_grids
                .map(|command_grid| command_grid.grid_role)
                .collect::<Vec<_>>()
        });

        let [worker_roles, hero_roles, structure_roles, object_roles] = roles;
        assert!(worker_roles.contains(&GridRole::BuildMenu));
        assert!(hero_roles.contains(&GridRole::HeroSkillTree));
        assert!(structure_roles.contains(&GridRole::UprootedForm));
        assert_eq!(object_roles, [GridRole::MainCommand]);
    }

    #[test]
    fn the_game_has_system_hotkeys() {
        let key_model = model_factory();

        let system_hotkeys = GameModel::answer_query(&key_model, &SystemHotkeysQuery);

        let section = ObjectIdentity::from("Ctr1");
        let mut sections = system_hotkeys.iter();
        assert!(sections.any(|system_hotkey| system_hotkey.section == section));
    }

    #[test]
    fn a_plan_names_the_slots_no_cell_is_left_for() {
        let abilities = [
            "AHbz", "AHwe", "AHab", "AHhb", "AHds", "AHad", "AHtc", "AHtb", "AHbh", "AHfs", "AHbn",
            "AHdr", "AOwk", "AOcr", "AOmi", "AUdc", "AUau",
        ];
        let key_model = object_model_factory(|object| {
            if let DefinitionRecord::Unit { unit } = &mut object.definition
                && !unit.hero_abilities.is_empty()
            {
                unit.hero_abilities = Vec::from(abilities);
            }
        });

        let plan = answer(&key_model, &KeysText::default(), &ResolutionPreviewQuery);

        let unresolved_slot = plan.unresolved_slots.first();
        let unresolved_slot = unresolved_slot.expect("the plan leaves a slot in a conflict");
        assert!(
            unresolved_slot
                .carriers
                .contains(&ObjectIdentity::from("Hamg"))
        );
    }
}
