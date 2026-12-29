use super::view::LegendDescriptionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct LegendDescriptionModel {
    pub description: String,
}

impl From<&LegendDescriptionView> for LegendDescriptionModel {
    fn from(view: &LegendDescriptionView) -> Self {
        let LegendDescriptionView { description } = view.clone();
        Self { description }
    }
}

impl Layer for LegendDescriptionModel {
    type Layer = PresentationLayer;
}

impl Model for LegendDescriptionModel {
    type View = LegendDescriptionView;
}
