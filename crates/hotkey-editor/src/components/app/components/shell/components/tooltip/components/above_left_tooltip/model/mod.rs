use super::view::AboveLeftTooltipView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AboveLeftTooltipModel {
    pub text: String,
}

impl From<&AboveLeftTooltipView> for AboveLeftTooltipModel {
    fn from(view: &AboveLeftTooltipView) -> Self {
        let AboveLeftTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AboveLeftTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for AboveLeftTooltipModel {
    type View = AboveLeftTooltipView;
}
