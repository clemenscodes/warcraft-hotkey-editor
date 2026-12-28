use crate::components::app::components::shell::components::icons::IconAddress;
use crate::services::browser_page::resolve_event_element;
use crate::services::custom_keys::context::use_loaded_keys;
use crate::services::editor_state::context::use_editor_state;
use crate::services::editor_state::resolve_slots;
use crate::services::game_reference::use_game_reference;
use dioxus::prelude::{
    EventHandler, ReadableExt, ScrollEvent, WritableExt, use_hook, use_memo, use_signal,
};
use dioxus::web::WebEventExt;
use hotkey_editor_application::custom_keys::query::override_target::{
    OverrideTargetQuery, OverrideTargetView,
};
use keybind_core_command_card::GridRole;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

use super::model::PagerCardModel;

#[derive(Clone, PartialEq)]
struct PagerCardIdentity {
    name: String,
    icon_address: Option<String>,
}

pub(super) struct PagerCardPresentation {
    pub(super) icon_address: Option<String>,
    pub(super) name: String,
    pub(super) unit_identity: ObjectIdentity,
    pub(super) command_card_slots: Rc<[SlotIdentity]>,
    pub(super) build_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) uprooted_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) research_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) grid_count: usize,
    pub(super) active_grid_index: usize,
    pub(super) scroll_handler: EventHandler<ScrollEvent>,
    pub(super) override_target: OverrideTargetView,
}

pub(super) fn use_pager_card(props: &PagerCardModel) -> PagerCardPresentation {
    let unit_identity = props.unit_identity;
    let game_reference = use_game_reference();
    let editor = use_editor_state();
    let selected_slot = editor.selected_slot();
    let selected_unit = editor.selected_unit();
    let loaded_keys = use_loaded_keys();
    let override_target_memo = use_memo(move || {
        let inspector_slot = if *selected_unit.read() == Some(unit_identity) {
            *selected_slot.read()
        } else {
            None
        };
        let grid_role = editor.selected_grid_role();
        let keys_guard = loaded_keys.read();
        let override_query = OverrideTargetQuery::from((unit_identity, inspector_slot, grid_role));
        override_query.answer(&game_reference.read(), &keys_guard)
    });
    let slot_data = use_memo(move || game_reference.read().resolve_unit_grids(unit_identity));
    let identity = use_memo(move || {
        let reference_guard = game_reference.read();
        let object = reference_guard.catalog().maybe_object(unit_identity);
        let display_name = object.and_then(|object| object.names().first().cloned());
        let display_name = display_name.unwrap_or_default();
        let object_icon = object.and_then(|object| object.icons().first());
        let icon_address = object_icon
            .map(|icon| IconAddress::parse_database_path(icon).to_string());
        PagerCardIdentity {
            name: display_name,
            icon_address,
        }
    });

    let active_grid_index_signal = use_signal::<usize>(|| 0);
    let scroll_handler = use_hook(|| {
        let mut active_grid_index_writer = active_grid_index_signal;
        EventHandler::new(move |event: ScrollEvent| {
            let web_event = event.data().as_web_event();
            let carousel_element = resolve_event_element(&web_event);
            let carousel_client_width = carousel_element.client_width();
            let scroll_center = carousel_element.scroll_left() + carousel_client_width / 2;
            let raw_index = scroll_center.checked_div(carousel_client_width);
            let grid_index = raw_index.map(|raw_index| usize::try_from(raw_index).unwrap_or(0));
            active_grid_index_writer.set(grid_index.unwrap_or(0));
        })
    });

    let slot_containers = slot_data.read();
    let command_card_slots = resolve_slots(&slot_containers, GridRole::MainCommand)
        .unwrap_or_default();
    let build_menu_slots = resolve_slots(&slot_containers, GridRole::BuildMenu);
    let uprooted_menu_slots = resolve_slots(&slot_containers, GridRole::UprootedForm);
    let research_menu_slots = resolve_slots(&slot_containers, GridRole::HeroSkillTree);

    let resolved_identity = identity.read();
    let name = resolved_identity.name.clone();
    let icon_address = resolved_identity.icon_address.clone();

    let optional_grid_presence = [
        build_menu_slots.is_some(),
        uprooted_menu_slots.is_some(),
        research_menu_slots.is_some(),
    ];
    let additional_grid_count = optional_grid_presence
        .into_iter()
        .filter(|presence| *presence)
        .count();
    let grid_count = 1 + additional_grid_count;
    let active_grid_index = *active_grid_index_signal.read();

    let override_target = override_target_memo.read().clone();

    PagerCardPresentation {
        icon_address,
        name,
        unit_identity,
        command_card_slots,
        build_menu_slots,
        uprooted_menu_slots,
        research_menu_slots,
        grid_count,
        active_grid_index,
        scroll_handler,
        override_target,
    }
}
