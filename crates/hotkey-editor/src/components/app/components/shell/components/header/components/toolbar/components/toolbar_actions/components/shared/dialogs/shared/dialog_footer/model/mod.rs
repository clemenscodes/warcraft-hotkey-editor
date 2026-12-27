use super::view::DialogFooterView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DialogFooterModel {
    pub label: &'static str,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&DialogFooterView> for DialogFooterModel {
    fn from(view: &DialogFooterView) -> Self {
        let DialogFooterView { label, onclick } = view.clone();
        Self { label, onclick }
    }
}

impl Layer for DialogFooterModel {
    type Layer = PresentationLayer;
}

impl Model for DialogFooterModel {
    type View = DialogFooterView;
}

impl ddd::Layered for DialogFooterModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for DialogFooterModel {
    type View = DialogFooterView;
}
