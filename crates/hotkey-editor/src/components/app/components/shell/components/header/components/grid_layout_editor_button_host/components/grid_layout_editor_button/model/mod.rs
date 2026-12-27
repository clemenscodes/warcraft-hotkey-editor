use super::view::GridLayoutEditorButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GridLayoutEditorButtonModel {
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&GridLayoutEditorButtonView> for GridLayoutEditorButtonModel {
    fn from(view: &GridLayoutEditorButtonView) -> Self {
        let GridLayoutEditorButtonView { is_open, onclick } = view.clone();
        Self { is_open, onclick }
    }
}

impl Layer for GridLayoutEditorButtonModel {
    type Layer = PresentationLayer;
}

impl Model for GridLayoutEditorButtonModel {
    type View = GridLayoutEditorButtonView;
}
