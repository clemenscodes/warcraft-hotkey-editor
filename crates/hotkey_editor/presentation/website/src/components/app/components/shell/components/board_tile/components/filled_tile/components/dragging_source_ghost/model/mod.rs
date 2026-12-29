use super::view::DraggingSourceGhostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DraggingSourceGhostModel {
    pub activity: bool,
}

impl From<&DraggingSourceGhostView> for DraggingSourceGhostModel {
    fn from(view: &DraggingSourceGhostView) -> Self {
        let DraggingSourceGhostView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for DraggingSourceGhostModel {
    type Layer = PresentationLayer;
}

impl Model for DraggingSourceGhostModel {
    type View = DraggingSourceGhostView;
}
