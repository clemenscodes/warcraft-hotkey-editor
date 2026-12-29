use super::view::SourceLinkView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SourceLinkModel {
    pub label: &'static str,
    pub address: &'static str,
    pub icon: Option<&'static str>,
}

impl From<&SourceLinkView> for SourceLinkModel {
    fn from(view: &SourceLinkView) -> Self {
        let SourceLinkView {
            label,
            address,
            icon,
        } = view.clone();
        Self {
            label,
            address,
            icon,
        }
    }
}

impl Layer for SourceLinkModel {
    type Layer = PresentationLayer;
}

impl Model for SourceLinkModel {
    type View = SourceLinkView;
}
