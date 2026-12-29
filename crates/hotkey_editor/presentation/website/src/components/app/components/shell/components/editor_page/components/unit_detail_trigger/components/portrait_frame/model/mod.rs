use super::view::PortraitFrameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PortraitFrameModel {
    pub source: Option<String>,
}

impl From<&PortraitFrameView> for PortraitFrameModel {
    fn from(view: &PortraitFrameView) -> Self {
        let PortraitFrameView { source } = view.clone();
        Self { source }
    }
}

impl Layer for PortraitFrameModel {
    type Layer = PresentationLayer;
}

impl Model for PortraitFrameModel {
    type View = PortraitFrameView;
}
