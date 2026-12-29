use super::view::InformationDialogView;
use dioxus::prelude::{Callback, EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InformationDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
    pub title: &'static str,
    pub introduction: &'static str,
    pub caution: Option<&'static str>,
    pub primary_label: &'static str,
    pub primary_handler: EventHandler<MouseEvent>,
}

impl From<&InformationDialogView> for InformationDialogModel {
    fn from(view: &InformationDialogView) -> Self {
        let InformationDialogView {
            open_state,
            open_change_handler,
            title,
            introduction,
            caution,
            primary_label,
            primary_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
            title,
            introduction,
            caution,
            primary_label,
            primary_handler,
        }
    }
}

impl Layer for InformationDialogModel {
    type Layer = PresentationLayer;
}

impl Model for InformationDialogModel {
    type View = InformationDialogView;
}
