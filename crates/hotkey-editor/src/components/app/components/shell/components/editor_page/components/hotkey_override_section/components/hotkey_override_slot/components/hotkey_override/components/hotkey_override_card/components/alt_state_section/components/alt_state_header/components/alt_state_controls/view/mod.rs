use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct AltStateControlsView {
    pub show: bool,
    pub hotkey_label: String,
    pub edit_state: bool,
    pub is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl Layer for AltStateControlsView {
    type Layer = PresentationLayer;
}

impl View for AltStateControlsView {}
