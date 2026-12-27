use super::view::DialogFooterButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DialogFooterButtonModel {
    pub onclick: EventHandler<MouseEvent>,
    #[props(into)]
    pub label: String,
}

impl From<&DialogFooterButtonView> for DialogFooterButtonModel {
    fn from(view: &DialogFooterButtonView) -> Self {
        let DialogFooterButtonView { onclick, label } = view.clone();
        Self { onclick, label }
    }
}

impl Layer for DialogFooterButtonModel {
    type Layer = PresentationLayer;
}

impl Model for DialogFooterButtonModel {
    type View = DialogFooterButtonView;
}
