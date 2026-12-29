use super::view::StatisticIconImageView;
use dioxus::prelude::Asset;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct StatisticIconImageModel {
    pub source: Asset,
    pub alternative: String,
}

impl From<&StatisticIconImageView> for StatisticIconImageModel {
    fn from(view: &StatisticIconImageView) -> Self {
        let StatisticIconImageView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for StatisticIconImageModel {
    type Layer = PresentationLayer;
}

impl Model for StatisticIconImageModel {
    type View = StatisticIconImageView;
}
