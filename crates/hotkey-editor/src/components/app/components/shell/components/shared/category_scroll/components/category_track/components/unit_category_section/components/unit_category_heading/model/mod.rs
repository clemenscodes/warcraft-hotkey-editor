use super::view::UnitCategoryHeadingView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCategoryHeadingModel {
    #[props(into)]
    pub label: String,
    pub is_collapsed: bool,
    pub on_toggle: EventHandler<MouseEvent>,
}

impl From<&UnitCategoryHeadingView> for UnitCategoryHeadingModel {
    fn from(view: &UnitCategoryHeadingView) -> Self {
        let UnitCategoryHeadingView {
            label,
            is_collapsed,
            on_toggle,
        } = view.clone();
        Self {
            label,
            is_collapsed,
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
