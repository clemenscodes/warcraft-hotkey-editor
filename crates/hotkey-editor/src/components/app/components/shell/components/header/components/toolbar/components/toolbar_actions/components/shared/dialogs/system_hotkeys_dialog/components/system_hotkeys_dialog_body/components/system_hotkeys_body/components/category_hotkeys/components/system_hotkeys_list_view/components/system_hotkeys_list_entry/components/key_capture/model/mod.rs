use super::view::KeyCaptureView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct KeyCaptureModel {
    pub section_id: WarcraftObjectId,
}

impl From<&KeyCaptureView> for KeyCaptureModel {
    fn from(view: &KeyCaptureView) -> Self {
        let KeyCaptureView { section_id } = view.clone();
        Self { section_id }
    }
}

impl Layer for KeyCaptureModel {
    type Layer = PresentationLayer;
}

impl Model for KeyCaptureModel {
    type View = KeyCaptureView;
}
