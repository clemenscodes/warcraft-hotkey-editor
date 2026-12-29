use super::model::UnitDetailInputs;
use super::state::{DetailViewModel, DetailViewView};
use crate::components::app::components::shell::components::icons::IconAddress;
use crate::services::custom_keys::context::use_custom_keys_service;
use crate::services::editor::model::EditorModel;
use crate::services::editor::model::use_editor_model;
use crate::services::editor::state::context::use_editor_state;
use crate::services::editor::state::resolve_slots;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{ReadableExt, Signal, WritableExt, use_effect, use_memo};
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::command_card::GridRole;
use hotkey_editor_application::custom_keys::query::OverrideTargetQuery;
use hotkey_editor_application::game::query::unit::UnitGridsQuery;
use hotkey_editor_application::game::query::unit::UnitProfileQuery;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
pub(crate) struct UnitCommandGridSlots {
    pub(super) unit_identity: ObjectIdentity,
    pub(super) command_card_slots: Arc<[SlotIdentity]>,
    pub(super) build_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) uprooted_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) research_menu_slots: Option<Arc<[SlotIdentity]>>,
}

#[derive(Clone, PartialEq)]
pub(super) struct ResolvedUnit {
    pub(super) unit_name: String,
    pub(super) portrait_address: Option<String>,
    pub(super) has_hero_attributes: bool,
}

impl TryFrom<(&EditorModel, ObjectIdentity)> for ResolvedUnit {
    type Error = &'static str;

    fn try_from(
        (editor_model, unit_identity): (&EditorModel, ObjectIdentity),
    ) -> Result<Self, Self::Error> {
        let unit_query = UnitProfileQuery { unit_identity };
        let unit_profile = editor_model.game_guide().resolve_query(unit_query);
        let unit_profile = unit_profile.ok_or("Selected object is not a unit.")?;
        let icon = unit_profile.icon.as_ref();
        let portrait_address = icon.map(|icon| IconAddress::parse_icon_path(icon).to_string());
        Ok(Self {
            unit_name: unit_profile.name,
            portrait_address,
            has_hero_attributes: unit_profile.has_hero_attributes,
        })
    }
}

fn use_hero_level_reset(selected_unit_identity: Signal<Option<ObjectIdentity>>) {
    let mut selected_hero_level = use_editor_state().selected_hero_level();
    use_effect(move || {
        selected_unit_identity.read();
        selected_hero_level.set(1);
    });
}

pub(super) fn use_unit_detail_panel() -> DetailViewView {
    let editor_model = use_editor_model();
    let navigation = use_view_navigation();
    let selected_unit_identity = navigation.selected_unit_identity();
    let editor = use_editor_state();
    let selected_slot = editor.selected_slot();
    let selected_unit = editor.selected_unit();
    let custom_keys_service = use_custom_keys_service();
    use_hero_level_reset(selected_unit_identity);
    let slot_data_memo = use_memo(move || {
        let unit_identity_option = *selected_unit_identity.read();
        let unit_identity = unit_identity_option.unwrap_or_default();
        let key_guide = editor_model.read().key_guide();
        key_guide.resolve_query(UnitGridsQuery { unit_identity })
    });
    let unit_identity_option = *selected_unit_identity.read();
    let Some(unit_identity) = unit_identity_option else {
        return DetailViewView::Vacancy("Select a unit to view its command card.");
    };
    let resolved_unit = match ResolvedUnit::try_from((&*editor_model.read(), unit_identity)) {
        Ok(icon) => icon,
        Err(message) => return DetailViewView::Vacancy(message),
    };
    let slot_containers = slot_data_memo.read();
    let command_card_slots = resolve_slots(&slot_containers, GridRole::MainCommand)
        .unwrap_or_default();
    let build_menu_slots = resolve_slots(&slot_containers, GridRole::BuildMenu);
    let uprooted_menu_slots = resolve_slots(&slot_containers, GridRole::UprootedForm);
    let research_menu_slots = resolve_slots(&slot_containers, GridRole::HeroSkillTree);
    let inspector_slot = if *selected_unit.read() == Some(unit_identity) {
        *selected_slot.read()
    } else {
        None
    };
    let grid_role = editor.selected_grid_role();
    let override_target = custom_keys_service.resolve_query(OverrideTargetQuery {
        unit_identity,
        selected_slot: inspector_slot,
        grid_role,
    });
    let inputs = UnitDetailInputs {
        unit_identity,
        resolved_unit,
        command_card_slots,
        build_menu_slots,
        uprooted_menu_slots,
        research_menu_slots,
        override_target,
    };
    let model = DetailViewModel::from(inputs);
    let boxed_model = Box::new(model);
    DetailViewView::Content(boxed_model)
}
