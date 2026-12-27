use super::view::CurrentHotkeySlotView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CurrentHotkeySlotModel {
    pub show_hotkey_field: bool,
    pub hotkey_label: String,
    pub hotkey_edit_state: bool,
    pub hotkey_is_special: bool,
    pub on_hotkey_activate: EventHandler<()>,
    pub show_research_field: bool,
    pub research_label: String,
    pub research_edit_state: bool,
    pub research_is_special: bool,
    pub on_research_activate: EventHandler<()>,
    pub is_info_only: bool,
}

impl From<&CurrentHotkeySlotView> for CurrentHotkeySlotModel {
    fn from(view: &CurrentHotkeySlotView) -> Self {
        let CurrentHotkeySlotView {
            show_hotkey_field,
            hotkey_label,
            hotkey_edit_state,
            hotkey_is_special,
            on_hotkey_activate,
            show_research_field,
            research_label,
            research_edit_state,
            research_is_special,
            on_research_activate,
            is_info_only,
        } = view.clone();
        Self {
            show_hotkey_field,
            hotkey_label,
            hotkey_edit_state,
            hotkey_is_special,
            on_hotkey_activate,
            show_research_field,
            research_label,
            research_edit_state,
            research_is_special,
            on_research_activate,
            is_info_only,
        }
    }
}

impl Layer for CurrentHotkeySlotModel {
    type Layer = PresentationLayer;
}

impl Model for CurrentHotkeySlotModel {
    type View = CurrentHotkeySlotView;
}
