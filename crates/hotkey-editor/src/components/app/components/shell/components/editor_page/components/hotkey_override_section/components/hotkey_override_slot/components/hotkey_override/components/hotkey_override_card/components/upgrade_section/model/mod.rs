use super::view::UpgradeSectionView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UpgradeSectionModel {
    pub show: bool,
    pub upgrade_hotkey_label: String,
    pub upgrade_edit_state: bool,
    pub upgrade_hotkey_is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl From<&UpgradeSectionView> for UpgradeSectionModel {
    fn from(view: &UpgradeSectionView) -> Self {
        let UpgradeSectionView {
            show,
            upgrade_hotkey_label,
            upgrade_edit_state,
            upgrade_hotkey_is_special,
            on_position_click,
            on_hotkey_activate,
        } = view.clone();
        Self {
            show,
            upgrade_hotkey_label,
            upgrade_edit_state,
            upgrade_hotkey_is_special,
            on_position_click,
            on_hotkey_activate,
        }
    }
}

impl Layer for UpgradeSectionModel {
    type Layer = PresentationLayer;
}

impl Model for UpgradeSectionModel {
    type View = UpgradeSectionView;
}
