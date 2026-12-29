use super::view::CountLineView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct CountLineModel {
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
