use super::view::CollisionKindTabView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionKindTabModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&CollisionKindTabView> for CollisionKindTabModel {
    fn from(view: &CollisionKindTabView) -> Self {
        let CollisionKindTabView {
            label,
            count,
            active,
            onclick,
        } = view.clone();
        Self {
            label,
            count,
            active,
            onclick,
        }
    }
}

impl Layer for CollisionKindTabModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionKindTabModel {
    type View = CollisionKindTabView;
}
