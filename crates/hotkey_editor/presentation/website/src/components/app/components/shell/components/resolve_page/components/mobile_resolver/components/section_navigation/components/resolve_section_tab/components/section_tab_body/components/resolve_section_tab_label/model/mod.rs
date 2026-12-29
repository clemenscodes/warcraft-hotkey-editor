use super::view::ResolveSectionTabLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ResolveSectionTabLabelModel {
    pub text: String,
}

impl From<&ResolveSectionTabLabelView> for ResolveSectionTabLabelModel {
    fn from(view: &ResolveSectionTabLabelView) -> Self {
        let ResolveSectionTabLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ResolveSectionTabLabelModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveSectionTabLabelModel {
    type View = ResolveSectionTabLabelView;
}
