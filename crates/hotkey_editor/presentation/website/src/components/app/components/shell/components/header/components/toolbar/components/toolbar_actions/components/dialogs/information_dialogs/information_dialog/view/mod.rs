use dioxus::prelude::{Callback, EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct InformationDialogView {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
    pub title: &'static str,
    pub introduction: &'static str,
    pub caution: Option<&'static str>,
    pub primary_label: &'static str,
    pub primary_handler: EventHandler<MouseEvent>,
}

impl Layer for InformationDialogView {
    type Layer = PresentationLayer;
}

impl View for InformationDialogView {}
