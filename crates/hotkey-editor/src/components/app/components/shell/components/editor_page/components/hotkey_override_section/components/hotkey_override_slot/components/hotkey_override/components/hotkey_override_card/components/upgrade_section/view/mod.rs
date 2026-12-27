use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UpgradeSectionView {
    pub show: bool,
    pub upgrade_hotkey_label: String,
    pub upgrade_edit_state: bool,
    pub upgrade_hotkey_is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl Layer for UpgradeSectionView {
    type Layer = PresentationLayer;
}

impl View for UpgradeSectionView {}
