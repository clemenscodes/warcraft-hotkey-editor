use super::view::CollisionCountView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionCountModel {
    pub count: usize,
}

impl From<&CollisionCountView> for CollisionCountModel {
    fn from(view: &CollisionCountView) -> Self {
        let CollisionCountView { count } = view.clone();
        Self { count }
    }
}

impl Layer for CollisionCountModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionCountModel {
    type View = CollisionCountView;
}
