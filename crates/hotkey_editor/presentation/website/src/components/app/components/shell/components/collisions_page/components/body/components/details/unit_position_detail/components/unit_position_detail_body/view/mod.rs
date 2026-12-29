use super::UnitPositionDetailBody;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct UnitPositionDetailBodyView {
    pub units: Vec<UnitPositionUnitView>,
}

impl Layer for UnitPositionDetailBodyView {
    type Layer = PresentationLayer;
}

impl View for UnitPositionDetailBodyView {}

impl Region for UnitPositionDetailBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let units = self.units.clone();
        rsx! {
            UnitPositionDetailBody {
                units,
            }
        }
    }
}
