use super::model::UnitListSearchInputModel;
use dioxus::prelude::{EventHandler, FormEvent, KeyboardEvent, ReadSignal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct UnitListSearchInputPresentation {
    pub(super) value: ReadSignal<String>,
    pub(super) placeholder: &'static str,
    pub(super) input_handler: EventHandler<FormEvent>,
    pub(super) keydown_handler: EventHandler<KeyboardEvent>,
}

impl Layer for UnitListSearchInputPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UnitListSearchInputPresentation {
    type Model = UnitListSearchInputModel;
}

pub(super) fn use_unit_list_search_input(
    props: &UnitListSearchInputModel,
) -> UnitListSearchInputPresentation {
    let value = props.value;
    let placeholder = props.placeholder;
    let input_handler = props.input_handler;
    let keydown_handler = props.keydown_handler;
    UnitListSearchInputPresentation {
        value,
        placeholder,
        input_handler,
        keydown_handler,
    }
}
