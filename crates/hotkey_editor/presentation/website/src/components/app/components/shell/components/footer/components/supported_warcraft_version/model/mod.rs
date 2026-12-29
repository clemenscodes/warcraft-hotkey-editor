use super::view::SupportedWarcraftVersionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SupportedWarcraftVersionModel {
    pub label: &'static str,
    pub version: String,
}

impl From<&SupportedWarcraftVersionView> for SupportedWarcraftVersionModel {
    fn from(view: &SupportedWarcraftVersionView) -> Self {
        let SupportedWarcraftVersionView { label, version } = view.clone();
        Self { label, version }
    }
}

impl Layer for SupportedWarcraftVersionModel {
    type Layer = PresentationLayer;
}

impl Model for SupportedWarcraftVersionModel {
    type View = SupportedWarcraftVersionView;
}
