use dioxus::prelude::Callback;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct UnitDetailDialogView {
    pub unit_id: WarcraftObjectId,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl Layer for UnitDetailDialogView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailDialogView {}
