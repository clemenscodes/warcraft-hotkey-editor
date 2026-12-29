use super::view::StatisticIconFrameView;
use dioxus::prelude::Asset;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct StatisticIconFrameModel {
    pub source: Asset,
    pub alternative: String,
}

impl From<&StatisticIconFrameView> for StatisticIconFrameModel {
    fn from(view: &StatisticIconFrameView) -> Self {
        let StatisticIconFrameView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for StatisticIconFrameModel {
    type Layer = PresentationLayer;
}

impl Model for StatisticIconFrameModel {
    type View = StatisticIconFrameView;
}
