use super::view::HotkeyUnitRowIconHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct HotkeyUnitRowIconHostModel {
    pub icon_address: Option<String>,
    pub alternative: String,
}

impl From<&HotkeyUnitRowIconHostView> for HotkeyUnitRowIconHostModel {
    fn from(view: &HotkeyUnitRowIconHostView) -> Self {
        let HotkeyUnitRowIconHostView {
            icon_address,
            alternative,
        } = view.clone();
        Self {
            icon_address,
            alternative,
        }
    }
}

impl Layer for HotkeyUnitRowIconHostModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyUnitRowIconHostModel {
    type View = HotkeyUnitRowIconHostView;
}
