use super::view::UpgradeSectionView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UpgradeSectionModel {
    pub visibility: bool,
    pub upgrade_hotkey_label: String,
    pub upgrade_edit_state: bool,
    pub upgrade_token_specialty: bool,
    pub position_click_handler: EventHandler<()>,
    pub hotkey_activate_handler: EventHandler<()>,
}

impl From<&UpgradeSectionView> for UpgradeSectionModel {
    fn from(view: &UpgradeSectionView) -> Self {
        let UpgradeSectionView {
            visibility,
            upgrade_hotkey_label,
            upgrade_edit_state,
            upgrade_token_specialty,
            position_click_handler,
            hotkey_activate_handler,
        } = view.clone();
        Self {
            visibility,
            upgrade_hotkey_label,
            upgrade_edit_state,
            upgrade_token_specialty,
            position_click_handler,
            hotkey_activate_handler,
        }
    }
}

impl Layer for UpgradeSectionModel {
    type Layer = PresentationLayer;
}

impl Model for UpgradeSectionModel {
    type View = UpgradeSectionView;
}
