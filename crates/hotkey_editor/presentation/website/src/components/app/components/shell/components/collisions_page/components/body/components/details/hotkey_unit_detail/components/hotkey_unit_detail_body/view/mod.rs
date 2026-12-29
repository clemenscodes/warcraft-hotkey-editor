use super::HotkeyUnitDetailBody;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct HotkeyUnitDetailBodyView {
    pub units: Vec<HotkeyUnitView>,
}

impl Layer for HotkeyUnitDetailBodyView {
    type Layer = PresentationLayer;
}

impl View for HotkeyUnitDetailBodyView {}

impl Region for HotkeyUnitDetailBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let units = self.units.clone();
        rsx! {
            HotkeyUnitDetailBody {
                units,
            }
        }
    }
}
