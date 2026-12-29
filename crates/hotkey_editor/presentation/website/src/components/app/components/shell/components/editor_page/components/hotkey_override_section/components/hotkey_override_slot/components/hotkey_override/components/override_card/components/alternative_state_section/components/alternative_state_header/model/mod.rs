use super::view::AlternativeStateHeaderView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AlternativeStateHeaderModel {
    pub alternative_name_text: Option<String>,
    pub hotkey_label: String,
    pub edit_state: bool,
    pub special_state: bool,
    pub position_click_handler: EventHandler<()>,
    pub hotkey_activate_handler: EventHandler<()>,
}

impl From<&AlternativeStateHeaderView> for AlternativeStateHeaderModel {
    fn from(view: &AlternativeStateHeaderView) -> Self {
        let AlternativeStateHeaderView {
            alternative_name_text,
            hotkey_label,
            edit_state,
            special_state,
            position_click_handler,
            hotkey_activate_handler,
        } = view.clone();
        Self {
            alternative_name_text,
            hotkey_label,
            edit_state,
            special_state,
            position_click_handler,
            hotkey_activate_handler,
        }
    }
}

impl Layer for AlternativeStateHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for AlternativeStateHeaderModel {
    type View = AlternativeStateHeaderView;
}
