use super::model::HelpDialogModel;
use dioxus::prelude::{Callback, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_infrastructure_repository_local_storage::first_visit::FirstVisitPersistence;

pub(super) struct HelpDialogPresentation {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
    pub(super) dismiss_handler: Callback<MouseEvent>,
}

impl From<&HelpDialogModel> for HelpDialogPresentation {
    fn from(model: &HelpDialogModel) -> Self {
        let open_state = model.open_state;
        let open_change_handler = model.open_change_handler;
        let dismiss_handler = Callback::new(move |_event: MouseEvent| {
            FirstVisitPersistence::mark_completion();
            open_change_handler.call(false);
        });
        Self {
            open_state,
            open_change_handler,
            dismiss_handler,
        }
    }
}

impl Layer for HelpDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for HelpDialogPresentation {
    type Model = HelpDialogModel;
}
