use super::view::SearchClearView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchClearModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SearchClearView> for SearchClearModel {
    fn from(view: &SearchClearView) -> Self {
        let SearchClearView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for SearchClearModel {
    type Layer = PresentationLayer;
}

impl Model for SearchClearModel {
    type View = SearchClearView;
}
