use super::view::HotkeyPagerCardHostView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HotkeyPagerCardHostModel {
    pub unit: HotkeyUnitView,
}

impl From<&HotkeyPagerCardHostView> for HotkeyPagerCardHostModel {
    fn from(view: &HotkeyPagerCardHostView) -> Self {
        let HotkeyPagerCardHostView { unit } = view.clone();
        Self { unit }
    }
}

impl Layer for HotkeyPagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyPagerCardHostModel {
    type View = HotkeyPagerCardHostView;
}
