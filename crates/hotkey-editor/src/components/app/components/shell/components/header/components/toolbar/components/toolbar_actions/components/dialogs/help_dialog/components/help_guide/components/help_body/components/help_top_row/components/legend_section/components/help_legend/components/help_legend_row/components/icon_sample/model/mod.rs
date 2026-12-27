use super::view::IconSampleView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IconSampleModel {
    pub icon: &'static str,
}

impl From<&IconSampleView> for IconSampleModel {
    fn from(view: &IconSampleView) -> Self {
        let IconSampleView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for IconSampleModel {
    type Layer = PresentationLayer;
}

impl Model for IconSampleModel {
    type View = IconSampleView;
}
