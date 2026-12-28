use super::model::UnitDetailInputs;
use super::state::{DetailViewModel, DetailViewView};
use crate::components::app::components::shell::components::icons::IconAddress;
use crate::services::custom_keys::context::use_loaded_keys;
use crate::services::editor_state::context::use_editor_state;
use crate::services::editor_state::resolve_slots;
use crate::services::game_reference::use_game_reference;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{ReadableExt, Signal, WritableExt, use_effect, use_memo};
use hotkey_editor_application::custom_keys::query::override_target::OverrideTargetQuery;
use keybind_core_command_card::GridRole;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_application::unit::UnitView;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::HeroAttributes;

#[derive(Clone, PartialEq)]
pub(crate) struct UnitCommandGridSlots {
    pub(super) unit_identity: ObjectIdentity,
    pub(super) command_card_slots: Rc<[SlotIdentity]>,
    pub(super) build_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) uprooted_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) research_menu_slots: Option<Rc<[SlotIdentity]>>,
}

#[derive(Clone, PartialEq)]
pub(super) struct ResolvedUnit {
    pub(super) unit_name: String,
    pub(super) portrait_address: Option<String>,
    pub(super) hero_attributes: Option<HeroAttributes>,
}

impl TryFrom<(&Catalog, ObjectIdentity)> for ResolvedUnit {
    type Error = &'static str;

    fn try_from((catalog, unit_identity): (&Catalog, ObjectIdentity)) -> Result<Self, Self::Error> {
        let unit_object = catalog.maybe_object(unit_identity);
        let definition = unit_object.and_then(|object| object.definition().maybe_unit());
        let (unit_object, definition) = unit_object
            .zip(definition)
            .ok_or("Selected object is not a unit.")?;
        let unit_view = UnitView::from((unit_object, definition));
        let unit_name = unit_view.maybe_name().unwrap_or("(unnamed)").to_owned();
        let portrait_address = unit_view
            .maybe_icon()
            .map(|icon| IconAddress::parse_database_path(icon).to_string());
        let hero_attributes = definition.maybe_hero_attributes();
        Ok(Self {
            unit_name,
            portrait_address,
            hero_attributes,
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
    let game_reference = use_game_reference();
    let navigation = use_view_navigation();
    let selected_unit_identity = navigation.selected_unit_identity();
    let editor = use_editor_state();
    let selected_slot = editor.selected_slot();
    let selected_unit = editor.selected_unit();
    let loaded_keys = use_loaded_keys();
    use_hero_level_reset(selected_unit_identity);
    let slot_data_memo = use_memo(move || {
        let unit_identity_option = *selected_unit_identity.read();
        let unit_identity = unit_identity_option.unwrap_or_default();
        game_reference.read().resolve_unit_grids(unit_identity)
    });
    let unit_identity_option = *selected_unit_identity.read();
    let Some(unit_identity) = unit_identity_option else {
        return DetailViewView::Vacancy("Select a unit to view its command card.");
    };
    let resolved_unit = match ResolvedUnit::try_from((
        game_reference.read().catalog(),
        unit_identity,
    )) {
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
    let keys_guard = loaded_keys.read();
    let override_query = OverrideTargetQuery::from((unit_identity, inspector_slot, grid_role));
    let override_target = override_query.answer(&game_reference.read(), &keys_guard);
    drop(keys_guard);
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
