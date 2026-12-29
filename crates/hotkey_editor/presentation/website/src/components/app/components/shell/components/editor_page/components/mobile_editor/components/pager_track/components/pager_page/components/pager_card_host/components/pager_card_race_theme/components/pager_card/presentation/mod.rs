use crate::components::app::components::shell::components::icons::IconAddress;
use crate::services::browser_page::resolve_event_element;
use crate::services::custom_keys::context::use_custom_keys_service;
use crate::services::editor::model::use_editor_model;
use crate::services::editor::state::context::use_editor_state;
use crate::services::editor::state::resolve_slots;
use dioxus::prelude::{
    EventHandler, ReadableExt, ScrollEvent, WritableExt, use_hook, use_memo, use_signal,
};
use dioxus::web::WebEventExt;
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::command_card::GridRole;
use hotkey_editor_application::custom_keys::query::OverrideTargetQuery;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTarget;
use hotkey_editor_application::game::query::unit::UnitGridsQuery;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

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
    pub(super) command_card_slots: Arc<[SlotIdentity]>,
    pub(super) build_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) uprooted_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) research_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) grid_count: usize,
    pub(super) active_grid_index: usize,
    pub(super) scroll_handler: EventHandler<ScrollEvent>,
    pub(super) override_target: OverrideTarget,
}

pub(super) fn use_pager_card(props: &PagerCardModel) -> PagerCardPresentation {
    let unit_identity = props.unit_identity;
    let editor_model = use_editor_model();
    let editor = use_editor_state();
    let selected_slot = editor.selected_slot();
    let selected_unit = editor.selected_unit();
    let custom_keys_service = use_custom_keys_service();
    let override_target_memo = use_memo(move || {
        let inspector_slot = if *selected_unit.read() == Some(unit_identity) {
            *selected_slot.read()
        } else {
            None
        };
        let grid_role = editor.selected_grid_role();
        custom_keys_service.resolve_query(OverrideTargetQuery {
            unit_identity,
            selected_slot: inspector_slot,
            grid_role,
        })
    });
    let slot_data = use_memo(move || {
        let key_guide = editor_model.read().key_guide();
        key_guide.resolve_query(UnitGridsQuery { unit_identity })
    });
    let identity = use_memo(move || {
        let object = editor_model.read().maybe_object(unit_identity);
        let object_icon = object.as_ref().and_then(|object| object.icon.as_ref());
        let icon_address = object_icon.map(|icon| IconAddress::parse_icon_path(icon).to_string());
        let display_name = object.and_then(|object| object.name);
        PagerCardIdentity {
            name: display_name.unwrap_or_default(),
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
