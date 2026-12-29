use super::view::UpgradeSectionHeaderLabelColumnView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UpgradeSectionHeaderLabelColumnModel {
    pub text: Option<String>,
}

impl From<&UpgradeSectionHeaderLabelColumnView> for UpgradeSectionHeaderLabelColumnModel {
    fn from(view: &UpgradeSectionHeaderLabelColumnView) -> Self {
        let UpgradeSectionHeaderLabelColumnView { text } = view.clone();
        Self { text }
    }
}

impl Layer for UpgradeSectionHeaderLabelColumnModel {
    type Layer = PresentationLayer;
}

impl Model for UpgradeSectionHeaderLabelColumnModel {
    type View = UpgradeSectionHeaderLabelColumnView;
}
