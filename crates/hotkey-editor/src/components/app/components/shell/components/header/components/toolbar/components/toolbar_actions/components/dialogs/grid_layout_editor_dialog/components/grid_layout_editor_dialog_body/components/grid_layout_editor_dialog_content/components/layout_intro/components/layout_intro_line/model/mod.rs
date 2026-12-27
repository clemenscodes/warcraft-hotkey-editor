use super::view::LayoutIntroLineView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct LayoutIntroLineModel {
    pub line: String,
}

impl From<&LayoutIntroLineView> for LayoutIntroLineModel {
    fn from(view: &LayoutIntroLineView) -> Self {
        let LayoutIntroLineView { line } = view.clone();
        Self { line }
    }
}

impl Layer for LayoutIntroLineModel {
    type Layer = PresentationLayer;
}

impl Model for LayoutIntroLineModel {
    type View = LayoutIntroLineView;
}
