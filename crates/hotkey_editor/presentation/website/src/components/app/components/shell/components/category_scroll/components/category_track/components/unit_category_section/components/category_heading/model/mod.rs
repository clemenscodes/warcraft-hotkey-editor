use super::view::CategoryHeadingView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CategoryHeadingModel {
    pub label: String,
    pub collapse_state: bool,
    pub toggle_handler: EventHandler<MouseEvent>,
}

impl From<&CategoryHeadingView> for CategoryHeadingModel {
    fn from(view: &CategoryHeadingView) -> Self {
        let CategoryHeadingView {
            label,
            collapse_state,
            toggle_handler,
        } = view.clone();
        Self {
            label,
            collapse_state,
            toggle_handler,
        }
    }
}

impl Layer for CategoryHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryHeadingModel {
    type View = CategoryHeadingView;
}
