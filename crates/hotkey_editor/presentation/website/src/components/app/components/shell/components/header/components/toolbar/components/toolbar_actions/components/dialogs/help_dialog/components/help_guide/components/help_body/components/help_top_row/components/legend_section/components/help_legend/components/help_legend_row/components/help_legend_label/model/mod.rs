use super::view::HelpLegendLabelView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct HelpLegendLabelModel {
    pub label: String,
}

impl From<&HelpLegendLabelView> for HelpLegendLabelModel {
    fn from(view: &HelpLegendLabelView) -> Self {
        let HelpLegendLabelView { label } = view.clone();
        Self { label }
    }
}

impl Layer for HelpLegendLabelModel {
    type Layer = PresentationLayer;
}

impl Model for HelpLegendLabelModel {
    type View = HelpLegendLabelView;
}
