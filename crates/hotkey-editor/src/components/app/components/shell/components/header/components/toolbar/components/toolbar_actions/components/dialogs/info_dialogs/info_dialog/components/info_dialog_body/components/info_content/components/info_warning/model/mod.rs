use super::view::InfoWarningView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoWarningModel {
    pub caution: Option<&'static str>,
}

impl From<&InfoWarningView> for InfoWarningModel {
    fn from(view: &InfoWarningView) -> Self {
        let InfoWarningView { caution } = view.clone();
        Self { caution }
    }
}

impl Layer for InfoWarningModel {
    type Layer = PresentationLayer;
}

impl Model for InfoWarningModel {
    type View = InfoWarningView;
}
