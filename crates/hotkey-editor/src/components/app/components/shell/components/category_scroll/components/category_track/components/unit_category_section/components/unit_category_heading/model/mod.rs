use super::view::UnitCategoryHeadingView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCategoryHeadingModel {
    #[props(into)]
    pub label: String,
    pub collapse_state: bool,
    pub on_toggle: EventHandler<MouseEvent>,
}

impl From<&UnitCategoryHeadingView> for UnitCategoryHeadingModel {
    fn from(view: &UnitCategoryHeadingView) -> Self {
        let UnitCategoryHeadingView {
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

impl Layer for UnitCategoryHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCategoryHeadingModel {
    type View = UnitCategoryHeadingView;
}
