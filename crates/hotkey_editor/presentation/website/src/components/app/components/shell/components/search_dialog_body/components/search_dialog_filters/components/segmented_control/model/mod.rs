use super::view::{SegmentChoice, SegmentedControlView};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
