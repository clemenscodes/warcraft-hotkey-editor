use super::view::RaceTabLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct RaceTabLabelModel {
    pub label: String,
}

impl From<&RaceTabLabelView> for RaceTabLabelModel {
    fn from(view: &RaceTabLabelView) -> Self {
        let RaceTabLabelView { label } = view.clone();
        Self { label }
    }
}

impl Layer for RaceTabLabelModel {
    type Layer = PresentationLayer;
}

impl Model for RaceTabLabelModel {
    type View = RaceTabLabelView;
}
