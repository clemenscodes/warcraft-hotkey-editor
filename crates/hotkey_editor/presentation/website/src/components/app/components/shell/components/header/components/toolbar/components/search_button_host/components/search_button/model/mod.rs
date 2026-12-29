use super::view::SearchButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SearchButtonModel {
    pub expansion_state: Option<bool>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&SearchButtonView> for SearchButtonModel {
    fn from(view: &SearchButtonView) -> Self {
        let SearchButtonView {
            expansion_state,
            click_handler,
        } = view.clone();
        Self {
            expansion_state,
            click_handler,
        }
    }
}

impl Layer for SearchButtonModel {
    type Layer = PresentationLayer;
}

impl Model for SearchButtonModel {
    type View = SearchButtonView;
}
