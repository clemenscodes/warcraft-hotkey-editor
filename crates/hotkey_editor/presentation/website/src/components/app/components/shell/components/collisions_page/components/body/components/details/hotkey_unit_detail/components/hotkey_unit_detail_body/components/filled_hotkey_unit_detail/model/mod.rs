use super::view::FilledHotkeyUnitDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FilledHotkeyUnitDetailModel {
    pub unit_view: HotkeyUnitView,
}

impl From<&FilledHotkeyUnitDetailView> for FilledHotkeyUnitDetailModel {
    fn from(view: &FilledHotkeyUnitDetailView) -> Self {
        let FilledHotkeyUnitDetailView { unit_view } = view.clone();
        Self { unit_view }
    }
}

impl Layer for FilledHotkeyUnitDetailModel {
    type Layer = PresentationLayer;
}

impl Model for FilledHotkeyUnitDetailModel {
    type View = FilledHotkeyUnitDetailView;
}
