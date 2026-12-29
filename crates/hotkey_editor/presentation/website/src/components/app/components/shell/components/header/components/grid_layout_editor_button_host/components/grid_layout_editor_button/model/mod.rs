use super::view::GridLayoutEditorButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct GridLayoutEditorButtonModel {
    pub open_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&GridLayoutEditorButtonView> for GridLayoutEditorButtonModel {
    fn from(view: &GridLayoutEditorButtonView) -> Self {
        let GridLayoutEditorButtonView {
            open_state,
            click_handler,
        } = view.clone();
        Self {
            open_state,
            click_handler,
        }
    }
}

impl Layer for GridLayoutEditorButtonModel {
    type Layer = PresentationLayer;
}

impl Model for GridLayoutEditorButtonModel {
    type View = GridLayoutEditorButtonView;
}
