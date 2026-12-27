use super::view::CategoryHeadingView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryHeadingModel {
    #[props(into)]
    pub label: String,
    pub collapse_state: bool,
    pub on_toggle: EventHandler<MouseEvent>,
}

impl From<&CategoryHeadingView> for CategoryHeadingModel {
    fn from(view: &CategoryHeadingView) -> Self {
        let CategoryHeadingView {
            label,
            collapse_state,
            on_toggle,
        } = view.clone();
        Self {
            label,
            collapse_state,
            on_toggle,
        }
    }
}

impl Layer for CategoryHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryHeadingModel {
    type View = CategoryHeadingView;
}
