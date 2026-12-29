use super::view::SearchClearView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SearchClearModel {
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&SearchClearView> for SearchClearModel {
    fn from(view: &SearchClearView) -> Self {
        let SearchClearView { click_handler } = view.clone();
        Self { click_handler }
    }
}

impl Layer for SearchClearModel {
    type Layer = PresentationLayer;
}

impl Model for SearchClearModel {
    type View = SearchClearView;
}
