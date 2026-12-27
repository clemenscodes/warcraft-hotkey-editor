use super::CarriersDialogBody;
use super::model::CarriersDialogBodyModel;
use crate::services::carriers::CarrierUnitView;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct CarriersDialogBodyView {
    pub carriers: Vec<CarrierUnitView>,
}

impl Layer for CarriersDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for CarriersDialogBodyView {}

impl Render for CarriersDialogBodyView {
    type Model = CarriersDialogBodyModel;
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

impl ddd::Layered for CarriersDialogBodyView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for CarriersDialogBodyView {}
