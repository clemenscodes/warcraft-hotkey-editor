use super::view::UpgradeSectionHeaderView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UpgradeSectionHeaderModel {
    pub hotkey_label: String,
    pub edit_state: bool,
    pub is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl From<&UpgradeSectionHeaderView> for UpgradeSectionHeaderModel {
    fn from(view: &UpgradeSectionHeaderView) -> Self {
        let UpgradeSectionHeaderView {
            hotkey_label,
            edit_state,
            is_special,
            on_position_click,
            on_hotkey_activate,
        } = view.clone();
        Self {
            hotkey_label,
            edit_state,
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
