use super::view::CategoryTriggerLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryTriggerLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&CategoryTriggerLabelView> for CategoryTriggerLabelModel {
    fn from(view: &CategoryTriggerLabelView) -> Self {
        let CategoryTriggerLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for CategoryTriggerLabelModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryTriggerLabelModel {
    type View = CategoryTriggerLabelView;
}
