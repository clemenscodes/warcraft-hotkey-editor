use super::view::UpgradeSectionHeaderView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UpgradeSectionHeaderModel {
    pub hotkey_label: String,
    pub is_editing: bool,
    pub is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl From<&UpgradeSectionHeaderView> for UpgradeSectionHeaderModel {
    fn from(view: &UpgradeSectionHeaderView) -> Self {
        let UpgradeSectionHeaderView {
            hotkey_label,
            is_editing,
            is_special,
            on_position_click,
            on_hotkey_activate,
        } = view.clone();
        Self {
            hotkey_label,
            is_editing,
            is_special,
            on_position_click,
            on_hotkey_activate,
        }
    }
}

impl Layer for UpgradeSectionHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for UpgradeSectionHeaderModel {
    type View = UpgradeSectionHeaderView;
}
