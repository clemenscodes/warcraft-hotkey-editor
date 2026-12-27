use super::view::InfoWarningView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoWarningModel {
    pub warning: Option<&'static str>,
}

impl From<&InfoWarningView> for InfoWarningModel {
    fn from(view: &InfoWarningView) -> Self {
        let InfoWarningView { warning } = view.clone();
        Self { warning }
    }
}

impl Layer for InfoWarningModel {
    type Layer = PresentationLayer;
}

impl Model for InfoWarningModel {
    type View = InfoWarningView;
}
