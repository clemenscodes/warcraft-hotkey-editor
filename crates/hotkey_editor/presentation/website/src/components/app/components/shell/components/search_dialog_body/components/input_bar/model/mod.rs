use super::view::InputBarView;
use dioxus::prelude::{EventHandler, FormEvent, KeyboardEvent, MouseEvent, ReadSignal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InputBarModel {
    pub value: ReadSignal<String>,
    pub placeholder: &'static str,
    pub input_handler: EventHandler<FormEvent>,
    pub keydown_handler: EventHandler<KeyboardEvent>,
    pub clear_handler: EventHandler<MouseEvent>,
    pub active_filter_count: usize,
    pub panel_state: bool,
    pub toggle_panel_handler: EventHandler<MouseEvent>,
}

impl From<&InputBarView> for InputBarModel {
    fn from(view: &InputBarView) -> Self {
        let InputBarView {
            value,
            placeholder,
            input_handler,
            keydown_handler,
            clear_handler,
            active_filter_count,
            panel_state,
            toggle_panel_handler,
        } = view.clone();
        Self {
            value,
            placeholder,
            input_handler,
            keydown_handler,
            clear_handler,
            active_filter_count,
            panel_state,
            toggle_panel_handler,
        }
    }
}

impl Layer for InputBarModel {
    type Layer = PresentationLayer;
}

impl Model for InputBarModel {
    type View = InputBarView;
}
