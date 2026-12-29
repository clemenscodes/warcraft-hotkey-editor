use super::view::DraggableMarkerView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DraggableMarkerModel {
    pub activity: bool,
}

impl From<&DraggableMarkerView> for DraggableMarkerModel {
    fn from(view: &DraggableMarkerView) -> Self {
        let DraggableMarkerView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for DraggableMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for DraggableMarkerModel {
    type View = DraggableMarkerView;
}
