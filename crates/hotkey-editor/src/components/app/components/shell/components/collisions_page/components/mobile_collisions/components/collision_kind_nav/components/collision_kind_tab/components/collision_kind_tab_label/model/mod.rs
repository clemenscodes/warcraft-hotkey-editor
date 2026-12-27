use super::view::CollisionKindTabLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionKindTabLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&CollisionKindTabLabelView> for CollisionKindTabLabelModel {
    fn from(view: &CollisionKindTabLabelView) -> Self {
        let CollisionKindTabLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for CollisionKindTabLabelModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionKindTabLabelModel {
    type View = CollisionKindTabLabelView;
}
