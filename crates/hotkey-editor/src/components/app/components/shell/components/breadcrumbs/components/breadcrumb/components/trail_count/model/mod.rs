use super::view::TrailCountView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct TrailCountModel {
    pub count: usize,
}

impl From<&TrailCountView> for TrailCountModel {
    fn from(view: &TrailCountView) -> Self {
        let TrailCountView { count } = view.clone();
        Self { count }
    }
}

impl Layer for TrailCountModel {
    type Layer = PresentationLayer;
}

impl Model for TrailCountModel {
    type View = TrailCountView;
}
