use super::view::IdleSearchScopeOptionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IdleSearchScopeOptionModel {
    #[props(into)]
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&IdleSearchScopeOptionView> for IdleSearchScopeOptionModel {
    fn from(view: &IdleSearchScopeOptionView) -> Self {
        let IdleSearchScopeOptionView { label, onclick } = view.clone();
        Self { label, onclick }
    }
}

impl Layer for IdleSearchScopeOptionModel {
    type Layer = PresentationLayer;
}

impl Model for IdleSearchScopeOptionModel {
    type View = IdleSearchScopeOptionView;
}
