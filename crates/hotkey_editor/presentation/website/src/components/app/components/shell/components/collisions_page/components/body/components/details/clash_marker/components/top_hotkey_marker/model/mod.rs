use super::view::TopHotkeyMarkerView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TopHotkeyMarkerModel {
    pub label: String,
}

impl From<&TopHotkeyMarkerView> for TopHotkeyMarkerModel {
    fn from(view: &TopHotkeyMarkerView) -> Self {
        let TopHotkeyMarkerView { label } = view.clone();
        Self { label }
    }
}

impl Layer for TopHotkeyMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for TopHotkeyMarkerModel {
    type View = TopHotkeyMarkerView;
}
