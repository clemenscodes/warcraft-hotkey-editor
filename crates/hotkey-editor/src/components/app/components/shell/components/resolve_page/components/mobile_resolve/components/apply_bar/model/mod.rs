use super::view::ApplyBarView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ApplyBarModel {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
    pub run_state: bool,
    pub on_apply: EventHandler<MouseEvent>,
}

impl From<&ApplyBarView> for ApplyBarModel {
    fn from(view: &ApplyBarView) -> Self {
        let ApplyBarView {
            moves_text,
            unresolved_count,
            run_state,
            on_apply,
        } = view.clone();
        Self {
            moves_text,
            unresolved_count,
            run_state,
            on_apply,
        }
    }
}

impl Layer for ApplyBarModel {
    type Layer = PresentationLayer;
}

impl Model for ApplyBarModel {
    type View = ApplyBarView;
}
