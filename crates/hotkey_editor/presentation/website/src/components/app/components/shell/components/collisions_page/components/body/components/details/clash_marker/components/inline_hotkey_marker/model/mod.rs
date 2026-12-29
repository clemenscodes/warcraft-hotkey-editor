use super::view::InlineHotkeyMarkerView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InlineHotkeyMarkerModel {
    pub label: String,
}

impl From<&InlineHotkeyMarkerView> for InlineHotkeyMarkerModel {
    fn from(view: &InlineHotkeyMarkerView) -> Self {
        let InlineHotkeyMarkerView { label } = view.clone();
        Self { label }
    }
}

impl Layer for InlineHotkeyMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for InlineHotkeyMarkerModel {
    type View = InlineHotkeyMarkerView;
}
