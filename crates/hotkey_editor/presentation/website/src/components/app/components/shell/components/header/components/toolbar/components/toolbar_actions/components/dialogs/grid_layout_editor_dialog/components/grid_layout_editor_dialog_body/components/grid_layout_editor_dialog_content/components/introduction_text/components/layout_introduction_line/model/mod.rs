use super::view::LayoutIntroductionLineView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct LayoutIntroductionLineModel {
    pub line: String,
}

impl From<&LayoutIntroductionLineView> for LayoutIntroductionLineModel {
    fn from(view: &LayoutIntroductionLineView) -> Self {
        let LayoutIntroductionLineView { line } = view.clone();
        Self { line }
    }
}

impl Layer for LayoutIntroductionLineModel {
    type Layer = PresentationLayer;
}

impl Model for LayoutIntroductionLineModel {
    type View = LayoutIntroductionLineView;
}
