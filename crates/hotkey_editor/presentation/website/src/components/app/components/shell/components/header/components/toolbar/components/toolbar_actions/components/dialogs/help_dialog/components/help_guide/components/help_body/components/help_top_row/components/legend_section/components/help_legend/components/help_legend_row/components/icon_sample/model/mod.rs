use super::view::IconSampleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
