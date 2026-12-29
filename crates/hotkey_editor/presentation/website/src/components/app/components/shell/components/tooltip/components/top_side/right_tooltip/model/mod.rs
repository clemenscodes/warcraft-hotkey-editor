use super::view::RightTooltipView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct RightTooltipModel {
    pub text: String,
}

impl From<&RightTooltipView> for RightTooltipModel {
    fn from(view: &RightTooltipView) -> Self {
        let RightTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for RightTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for RightTooltipModel {
    type View = RightTooltipView;
}
