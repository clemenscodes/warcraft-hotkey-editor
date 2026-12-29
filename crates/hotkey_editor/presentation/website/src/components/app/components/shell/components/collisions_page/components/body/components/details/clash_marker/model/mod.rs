use super::state::ClashMarker;
use super::view::ClashMarkerView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ClashMarkerModel {
    pub marker: ClashMarker,
    pub top_row_state: bool,
}

impl From<&ClashMarkerView> for ClashMarkerModel {
    fn from(view: &ClashMarkerView) -> Self {
        let ClashMarkerView {
            marker,
            top_row_state,
        } = view.clone();
        Self {
            marker,
            top_row_state,
        }
    }
}

impl Layer for ClashMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for ClashMarkerModel {
    type View = ClashMarkerView;
}
