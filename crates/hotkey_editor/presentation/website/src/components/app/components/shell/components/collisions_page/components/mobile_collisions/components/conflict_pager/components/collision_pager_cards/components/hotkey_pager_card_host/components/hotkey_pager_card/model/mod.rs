use super::view::HotkeyPagerCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HotkeyPagerCardModel {
    pub unit: HotkeyUnitView,
}

impl From<&HotkeyPagerCardView> for HotkeyPagerCardModel {
    fn from(view: &HotkeyPagerCardView) -> Self {
        let HotkeyPagerCardView { unit } = view.clone();
        Self { unit }
    }
}

impl Layer for HotkeyPagerCardModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyPagerCardModel {
    type View = HotkeyPagerCardView;
}
