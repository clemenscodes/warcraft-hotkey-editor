use super::view::IntroductionLineView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IntroductionLineModel {
    pub intro: &'static str,
}

impl From<&IntroductionLineView> for IntroductionLineModel {
    fn from(view: &IntroductionLineView) -> Self {
        let IntroductionLineView { intro } = view.clone();
        Self { intro }
    }
}

impl Layer for IntroductionLineModel {
    type Layer = PresentationLayer;
}

impl Model for IntroductionLineModel {
    type View = IntroductionLineView;
}
