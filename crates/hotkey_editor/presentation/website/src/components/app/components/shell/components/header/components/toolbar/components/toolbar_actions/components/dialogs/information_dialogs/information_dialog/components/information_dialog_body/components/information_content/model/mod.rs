use super::view::InformationContentView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InformationContentModel {
    pub introduction: &'static str,
    pub caution: Option<&'static str>,
}

impl From<&InformationContentView> for InformationContentModel {
    fn from(view: &InformationContentView) -> Self {
        let InformationContentView {
            introduction,
            caution,
        } = view.clone();
        Self {
            introduction,
            caution,
        }
    }
}

impl Layer for InformationContentModel {
    type Layer = PresentationLayer;
}

impl Model for InformationContentModel {
    type View = InformationContentView;
}
