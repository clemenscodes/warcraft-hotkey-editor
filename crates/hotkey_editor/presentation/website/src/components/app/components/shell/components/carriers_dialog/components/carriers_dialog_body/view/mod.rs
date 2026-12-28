use super::CarriersDialogBody;
use crate::services::carriers::CarrierUnitView;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct CarriersDialogBodyView {
    pub carriers: Vec<CarrierUnitView>,
}

impl Layer for CarriersDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for CarriersDialogBodyView {}

impl Region for CarriersDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let carriers = self.carriers.clone();
        rsx! {
            CarriersDialogBody {
                carriers,
            }
        }
    }
}
