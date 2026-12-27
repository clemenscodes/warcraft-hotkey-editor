use super::view::DialogHeaderView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DialogHeaderModel {
    #[props(into)]
    pub title: String,
    pub on_close: EventHandler<()>,
}

impl From<&DialogHeaderView> for DialogHeaderModel {
    fn from(view: &DialogHeaderView) -> Self {
        let DialogHeaderView { title, on_close } = view.clone();
        Self { title, on_close }
    }
}

impl Layer for DialogHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for DialogHeaderModel {
    type View = DialogHeaderView;
}
