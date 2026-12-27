use super::view::CenterTooltipView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CenterTooltipModel {
    pub text: String,
}

impl From<&CenterTooltipView> for CenterTooltipModel {
    fn from(view: &CenterTooltipView) -> Self {
        let CenterTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for CenterTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for CenterTooltipModel {
    type View = CenterTooltipView;
}
