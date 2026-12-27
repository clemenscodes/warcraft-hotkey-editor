use super::view::ApplyButtonView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ApplyButtonModel {
    pub running: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ApplyButtonView> for ApplyButtonModel {
    fn from(view: &ApplyButtonView) -> Self {
        let ApplyButtonView { running, onclick } = view.clone();
        Self { running, onclick }
    }
}

impl Layer for ApplyButtonModel {
    type Layer = PresentationLayer;
}

impl Model for ApplyButtonModel {
    type View = ApplyButtonView;
}
