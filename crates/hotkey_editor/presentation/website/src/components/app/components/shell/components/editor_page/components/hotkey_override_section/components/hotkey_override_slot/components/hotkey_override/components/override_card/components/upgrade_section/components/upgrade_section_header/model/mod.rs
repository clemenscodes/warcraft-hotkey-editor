use super::view::UpgradeSectionHeaderView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UpgradeSectionHeaderModel {
    pub hotkey_label: String,
    pub edit_state: bool,
    pub special_state: bool,
    pub position_click_handler: EventHandler<()>,
    pub hotkey_activate_handler: EventHandler<()>,
}

impl From<&UpgradeSectionHeaderView> for UpgradeSectionHeaderModel {
    fn from(view: &UpgradeSectionHeaderView) -> Self {
        let UpgradeSectionHeaderView {
            hotkey_label,
            edit_state,
            special_state,
            position_click_handler,
            hotkey_activate_handler,
        } = view.clone();
        Self {
            hotkey_label,
            edit_state,
            special_state,
            position_click_handler,
            hotkey_activate_handler,
        }
    }
}

impl Layer for UpgradeSectionHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for UpgradeSectionHeaderModel {
    type View = UpgradeSectionHeaderView;
}
