use super::view::InfoDialogBodyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoDialogBodyModel {
    pub intro: &'static str,
    pub warning: Option<&'static str>,
}

impl From<&InfoDialogBodyView> for InfoDialogBodyModel {
    fn from(view: &InfoDialogBodyView) -> Self {
        let InfoDialogBodyView { intro, warning } = view.clone();
        Self { intro, warning }
    }
}

impl Layer for InfoDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for InfoDialogBodyModel {
    type View = InfoDialogBodyView;
}

impl ddd::Layered for InfoDialogBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for InfoDialogBodyModel {
    type View = InfoDialogBodyView;
}
