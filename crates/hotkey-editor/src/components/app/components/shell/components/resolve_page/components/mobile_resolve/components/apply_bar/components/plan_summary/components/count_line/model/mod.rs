use super::view::CountLineView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct CountLineModel {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
}

impl From<&CountLineView> for CountLineModel {
    fn from(view: &CountLineView) -> Self {
        let CountLineView {
            moves_text,
            unresolved_count,
        } = view.clone();
        Self {
            moves_text,
            unresolved_count,
        }
    }
}

impl Layer for CountLineModel {
    type Layer = PresentationLayer;
}

impl Model for CountLineModel {
    type View = CountLineView;
}
