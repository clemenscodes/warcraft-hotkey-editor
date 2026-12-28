use super::view::DialogHeaderView;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct DialogHeaderModel {
    pub title: String,
    pub close_handler: EventHandler<()>,
}

impl From<&DialogHeaderView> for DialogHeaderModel {
    fn from(view: &DialogHeaderView) -> Self {
        let DialogHeaderView {
            title,
            close_handler,
        } = view.clone();
        Self {
            title,
            close_handler,
        }
    }
}

impl Layer for DialogHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for DialogHeaderModel {
    type View = DialogHeaderView;
}
