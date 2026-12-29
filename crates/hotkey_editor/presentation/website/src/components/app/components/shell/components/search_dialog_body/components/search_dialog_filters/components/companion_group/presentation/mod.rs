use super::data;
use crate::services::editor::state::context::use_editor_state;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, WritableExt};

pub(super) struct InclusionSwitch {
    pub(super) key: &'static str,
    pub(super) label: &'static str,
    pub(super) popover_text: &'static str,
    pub(super) switch_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_companion_group() -> Vec<InclusionSwitch> {
    let editor = use_editor_state();
    let mut abilityless_visibility = editor.abilityless_unit_visibility();
    let mut variant_expansion = editor.variant_expansion();
    let abilityless_state = *abilityless_visibility.read();
    let variant_state = *variant_expansion.read();
    let abilityless_handler = EventHandler::new(move |_event: MouseEvent| {
        let next_state = !*abilityless_visibility.peek();
        abilityless_visibility.set(next_state);
    });
    let variants_handler = EventHandler::new(move |_event: MouseEvent| {
        let next_state = !*variant_expansion.peek();
        variant_expansion.set(next_state);
    });
    let abilityless_switch = InclusionSwitch {
        key: "abilityless",
        label: data::ABILITYLESS_LABEL,
        popover_text: data::ABILITYLESS_POPOVER,
        switch_state: abilityless_state,
        click_handler: abilityless_handler,
    };
    let variants = InclusionSwitch {
        key: "variants",
        label: data::VARIANTS_LABEL,
        popover_text: data::VARIANTS_POPOVER,
        switch_state: variant_state,
        click_handler: variants_handler,
    };
    vec![abilityless_switch, variants]
}
