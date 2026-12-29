use super::view::SectionIntroductionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SectionIntroductionModel {
    pub text: String,
}

impl From<&SectionIntroductionView> for SectionIntroductionModel {
    fn from(view: &SectionIntroductionView) -> Self {
        let SectionIntroductionView { text } = view.clone();
        Self { text }
    }
}

impl Layer for SectionIntroductionModel {
    type Layer = PresentationLayer;
}

impl Model for SectionIntroductionModel {
    type View = SectionIntroductionView;
}
