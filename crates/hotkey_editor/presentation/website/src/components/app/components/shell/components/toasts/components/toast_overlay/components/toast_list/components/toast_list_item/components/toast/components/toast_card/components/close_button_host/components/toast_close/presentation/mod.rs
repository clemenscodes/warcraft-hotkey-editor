use super::model::ToastCloseModel;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub struct ToastClosePresentation {
    pub(super) click_handler: EventHandler<MouseEvent>,
}

impl From<&ToastCloseModel> for ToastClosePresentation {
    fn from(model: &ToastCloseModel) -> Self {
        let identity = model.identity;
        let remove_handler = model.remove_handler;
        let click_handler = EventHandler::new(move |_event: MouseEvent| {
            remove_handler.call(identity);
        });
        Self { click_handler }
    }
}

impl Layer for ToastClosePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ToastClosePresentation {
    type Model = ToastCloseModel;
}
