use super::view::LeftTooltipView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct LeftTooltipModel {
    pub text: String,
}

impl From<&LeftTooltipView> for LeftTooltipModel {
    fn from(view: &LeftTooltipView) -> Self {
        let LeftTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for LeftTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for LeftTooltipModel {
    type View = LeftTooltipView;
}
