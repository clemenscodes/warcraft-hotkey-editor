use super::view::CollisionKindTabCountView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionKindTabCountModel {
    pub count: usize,
}

impl From<&CollisionKindTabCountView> for CollisionKindTabCountModel {
    fn from(view: &CollisionKindTabCountView) -> Self {
        let CollisionKindTabCountView { count } = view.clone();
        Self { count }
    }
}

impl Layer for CollisionKindTabCountModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionKindTabCountModel {
    type View = CollisionKindTabCountView;
}
