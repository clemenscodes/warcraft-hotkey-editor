use super::view::PickerBoardHostView;
use crate::components::app::components::shell::components::key_picker_board::KeyColumn;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct PickerBoardHostModel {
    pub columns: Vec<KeyColumn>,
    pub pick_handler: EventHandler<KeyCode>,
    pub close_handler: EventHandler<()>,
}

impl From<&PickerBoardHostView> for PickerBoardHostModel {
    fn from(view: &PickerBoardHostView) -> Self {
        let PickerBoardHostView {
            columns,
            pick_handler,
            close_handler,
        } = view.clone();
        Self {
            columns,
            pick_handler,
            close_handler,
        }
    }
}

impl Layer for PickerBoardHostModel {
    type Layer = PresentationLayer;
}

impl Model for PickerBoardHostModel {
    type View = PickerBoardHostView;
}
