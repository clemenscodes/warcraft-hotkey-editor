use super::view::{SegmentChoice, SegmentedControlView};
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SegmentedControlModel {
    pub options: Vec<SegmentChoice>,
}

impl From<&SegmentedControlView> for SegmentedControlModel {
    fn from(view: &SegmentedControlView) -> Self {
        let SegmentedControlView { options } = view.clone();
        Self { options }
    }
}

impl Layer for SegmentedControlModel {
    type Layer = PresentationLayer;
}

impl Model for SegmentedControlModel {
    type View = SegmentedControlView;
}
