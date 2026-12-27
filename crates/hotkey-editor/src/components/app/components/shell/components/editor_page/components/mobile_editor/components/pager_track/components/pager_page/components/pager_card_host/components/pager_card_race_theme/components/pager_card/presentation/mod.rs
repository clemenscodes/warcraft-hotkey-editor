use crate::components::app::components::shell::components::icons::IconUrl;
use crate::services::customkeys::context::use_loaded_keys;
use crate::services::editor_state::collect_slots;
use crate::services::editor_state::context::use_editor_state;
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
use wasm_bindgen::JsCast;

use super::model::PagerCardModel;

#[derive(Clone, PartialEq)]
struct PagerCardIdentity {
    name: String,
    icon_url: Option<String>,
}

pub(super) struct PagerCardPresentation {
    pub(super) icon_url: Option<String>,
    pub(super) name: String,
    pub(super) unit_id: ObjectIdentity,
    pub(super) command_card_slots: Rc<[SlotIdentity]>,
    pub(super) build_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) uprooted_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) research_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) grid_count: usize,
    pub(super) active_grid_index: usize,
    pub(super) onscroll: EventHandler<ScrollEvent>,
    pub(super) override_target: OverrideTargetView,
}

pub(super) fn use_pager_card(props: &PagerCardModel) -> PagerCardPresentation {
    let unit_id = props.unit_id;
    let game_reference = use_game_reference();
    let editor = use_editor_state();
    let selected_slot = editor.selected_slot();
    let selected_unit = editor.selected_unit();
    let loaded_keys = use_loaded_keys();
    let override_target_memo = use_memo(move || {
        let inspector_slot = if *selected_unit.read() == Some(unit_id) {
            *selected_slot.read()
        } else {
            None
        };
        let grid_role = editor.selected_grid_role();
        let keys_guard = loaded_keys.read();
        let override_query = OverrideTargetQuery::from((unit_id, inspector_slot, grid_role));
        override_query.answer(&game_reference.read(), keys_guard.as_ref())
    });
    let slot_data = use_memo(move || game_reference.read().resolve_unit_grids(unit_id));
    let identity = use_memo(move || {
        let reference_guard = game_reference.read();
        let object = reference_guard.catalog().maybe_object(unit_id);
        let object_name = object.and_then(|object| object.names().first().cloned());
        let display_name = object_name.unwrap_or_else(|| String::from("(unnamed)"));
        let object_icon = object.and_then(|object| object.icons().first());
        let icon_url = object_icon.map(|icon| IconUrl::from_database_path(icon).to_string());
        PagerCardIdentity {
            name: display_name,
            icon_url,
        }
    });

    let active_grid_index_signal = use_signal::<usize>(|| 0);
    let onscroll = use_hook(|| {
        let mut active_grid_index_writer = active_grid_index_signal;
        EventHandler::new(move |event: ScrollEvent| {
            let Some(web_event) = event.data().try_as_web_event() else {
                return;
            };
            let Some(scroll_target) = web_event.target() else {
                return;
            };
            let Ok(carousel_element) = scroll_target.dyn_into::<web_sys::Element>() else {
                return;
            };
            let carousel_client_width = carousel_element.client_width();
            if carousel_client_width <= 0 {
                return;
            }
            let carousel_scroll_left = carousel_element.scroll_left();
            let half_pane_width = carousel_client_width / 2;
            let raw_index = (carousel_scroll_left + half_pane_width) / carousel_client_width;
            let next_index = usize::try_from(raw_index).unwrap_or(0);
            if *active_grid_index_writer.peek() != next_index {
                active_grid_index_writer.set(next_index);
            }
        })
    });

    let slot_containers = slot_data.read();
    let command_card_slots =
        collect_slots(&slot_containers, GridRole::MainCommand).unwrap_or_default();
    let build_menu_slots = collect_slots(&slot_containers, GridRole::BuildMenu);
    let uprooted_menu_slots = collect_slots(&slot_containers, GridRole::UprootedForm);
    let research_menu_slots = collect_slots(&slot_containers, GridRole::HeroSkillTree);

    let resolved_identity = identity.read();
    let name = resolved_identity.name.clone();
    let icon_url = resolved_identity.icon_url.clone();

    let optional_grid_presence = [
        build_menu_slots.is_some(),
        uprooted_menu_slots.is_some(),
        research_menu_slots.is_some(),
    ];
    let additional_grid_count = optional_grid_presence
        .into_iter()
        .filter(|is_present| *is_present)
        .count();
    let grid_count = 1 + additional_grid_count;
    let active_grid_index = *active_grid_index_signal.read();

    let override_target = override_target_memo.read().clone();

    PagerCardPresentation {
        icon_url,
        name,
        unit_id,
        command_card_slots,
        build_menu_slots,
        uprooted_menu_slots,
        research_menu_slots,
        grid_count,
        active_grid_index,
        onscroll,
        override_target,
    }
}
