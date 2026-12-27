use super::view::ActiveSearchScopeOptionView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveSearchScopeOptionModel {
    #[props(into)]
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ActiveSearchScopeOptionView> for ActiveSearchScopeOptionModel {
    fn from(view: &ActiveSearchScopeOptionView) -> Self {
        let ActiveSearchScopeOptionView { label, onclick } = view.clone();
        Self { label, onclick }
    }
}

impl Layer for ActiveSearchScopeOptionModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveSearchScopeOptionModel {
    type View = ActiveSearchScopeOptionView;
}
