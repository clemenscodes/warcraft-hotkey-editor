use super::state::{TooltipAnchor, TooltipPosition};
use super::view::TooltipView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TooltipModel {
    pub text: String,
    pub tooltip_position: TooltipPosition,
    pub anchor: TooltipAnchor,
}

impl From<&TooltipView> for TooltipModel {
    fn from(view: &TooltipView) -> Self {
        let TooltipView {
            text,
            tooltip_position,
            anchor,
        } = view.clone();
        Self {
            text,
            tooltip_position,
            anchor,
        }
    }
}

impl Layer for TooltipModel {
    type Layer = PresentationLayer;
}

impl Model for TooltipModel {
    type View = TooltipView;
}
