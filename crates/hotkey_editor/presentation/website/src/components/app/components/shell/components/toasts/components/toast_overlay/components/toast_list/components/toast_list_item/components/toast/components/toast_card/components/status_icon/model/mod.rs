use super::view::StatusIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct StatusIconModel {
    pub icon: &'static str,
}

impl From<&StatusIconView> for StatusIconModel {
    fn from(view: &StatusIconView) -> Self {
        let StatusIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for StatusIconModel {
    type Layer = PresentationLayer;
}

impl Model for StatusIconModel {
    type View = StatusIconView;
}
