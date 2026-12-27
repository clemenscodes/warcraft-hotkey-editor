use super::view::DetailDialogView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct DetailDialogModel {
    pub unit_id: ObjectIdentity,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&DetailDialogView> for DetailDialogModel {
    fn from(view: &DetailDialogView) -> Self {
        let DetailDialogView {
            unit_id,
            open,
            on_open_change,
        } = view.clone();
        Self {
            unit_id,
            open,
            on_open_change,
        }
    }
}

impl Layer for DetailDialogModel {
    type Layer = PresentationLayer;
}

impl Model for DetailDialogModel {
    type View = DetailDialogView;
}
