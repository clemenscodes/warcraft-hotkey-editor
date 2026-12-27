use super::view::ResolveApplyBarView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolveApplyBarModel {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
    pub run_state: bool,
    pub on_apply: EventHandler<MouseEvent>,
}

impl From<&ResolveApplyBarView> for ResolveApplyBarModel {
    fn from(view: &ResolveApplyBarView) -> Self {
        let ResolveApplyBarView {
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

impl Layer for ResolveApplyBarModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveApplyBarModel {
    type View = ResolveApplyBarView;
}
