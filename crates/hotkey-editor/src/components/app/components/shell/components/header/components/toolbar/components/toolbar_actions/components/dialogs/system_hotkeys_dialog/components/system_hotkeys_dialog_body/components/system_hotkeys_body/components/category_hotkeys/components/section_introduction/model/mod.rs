use super::view::SectionIntroductionView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SectionIntroductionModel {
    #[props(into)]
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
