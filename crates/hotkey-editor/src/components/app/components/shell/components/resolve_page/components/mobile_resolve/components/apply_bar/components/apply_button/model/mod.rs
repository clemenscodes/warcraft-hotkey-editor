use super::view::ApplyButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ApplyButtonModel {
    pub run_state: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ApplyButtonView> for ApplyButtonModel {
    fn from(view: &ApplyButtonView) -> Self {
        let ApplyButtonView { run_state, onclick } = view.clone();
        Self { run_state, onclick }
    }
}

impl Layer for ApplyButtonModel {
    type Layer = PresentationLayer;
}

impl Model for ApplyButtonModel {
    type View = ApplyButtonView;
}
