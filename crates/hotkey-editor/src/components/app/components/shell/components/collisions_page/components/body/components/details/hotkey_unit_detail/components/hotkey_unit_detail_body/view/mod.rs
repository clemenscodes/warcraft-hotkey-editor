use super::HotkeyUnitDetailBody;
use super::model::HotkeyUnitDetailBodyModel;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct HotkeyUnitDetailBodyView {
    pub units: Vec<HotkeyUnitView>,
}

impl Layer for HotkeyUnitDetailBodyView {
    type Layer = PresentationLayer;
}

impl View for HotkeyUnitDetailBodyView {}

impl Render for HotkeyUnitDetailBodyView {
    type Model = HotkeyUnitDetailBodyModel;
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

impl ddd::Layered for HotkeyUnitDetailBodyView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for HotkeyUnitDetailBodyView {}
