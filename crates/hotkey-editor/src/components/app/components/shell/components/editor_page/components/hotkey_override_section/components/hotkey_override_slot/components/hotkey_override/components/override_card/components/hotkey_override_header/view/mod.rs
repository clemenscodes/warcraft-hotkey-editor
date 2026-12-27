use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideHeaderView {
    pub name_text: String,
    pub object_id: ObjectIdentity,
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

impl Layer for HotkeyOverrideHeaderView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideHeaderView {}
