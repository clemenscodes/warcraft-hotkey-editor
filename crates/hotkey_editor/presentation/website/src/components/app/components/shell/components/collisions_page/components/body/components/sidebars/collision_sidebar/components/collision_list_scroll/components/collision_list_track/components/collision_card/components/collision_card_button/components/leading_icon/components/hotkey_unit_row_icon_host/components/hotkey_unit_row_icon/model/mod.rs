use super::view::HotkeyUnitRowIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct HotkeyUnitRowIconModel {
    pub icon_address: Option<String>,
    pub alternative: String,
}

impl From<&HotkeyUnitRowIconView> for HotkeyUnitRowIconModel {
    fn from(view: &HotkeyUnitRowIconView) -> Self {
        let HotkeyUnitRowIconView {
            icon_address,
            alternative,
        } = view.clone();
        Self {
            icon_address,
            alternative,
        }
    }
}

impl Layer for HotkeyUnitRowIconModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyUnitRowIconModel {
    type View = HotkeyUnitRowIconView;
}
