use super::view::HotkeysContentView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HotkeysContentModel {
    pub units: Vec<HotkeyUnitView>,
}

impl From<&HotkeysContentView> for HotkeysContentModel {
    fn from(view: &HotkeysContentView) -> Self {
        let HotkeysContentView { units } = view.clone();
        Self { units }
    }
}

impl Layer for HotkeysContentModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeysContentModel {
    type View = HotkeysContentView;
}
