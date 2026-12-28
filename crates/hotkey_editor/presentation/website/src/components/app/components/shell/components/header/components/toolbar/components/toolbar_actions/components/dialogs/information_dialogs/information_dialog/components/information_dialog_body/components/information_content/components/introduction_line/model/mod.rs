use super::view::IntroductionLineView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct IntroductionLineModel {
    pub introduction: &'static str,
}

impl From<&IntroductionLineView> for IntroductionLineModel {
    fn from(view: &IntroductionLineView) -> Self {
        let IntroductionLineView { introduction } = view.clone();
        Self { introduction }
    }
}

impl Layer for IntroductionLineModel {
    type Layer = PresentationLayer;
}

impl Model for IntroductionLineModel {
    type View = IntroductionLineView;
}
