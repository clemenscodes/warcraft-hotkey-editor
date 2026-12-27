use super::view::FooterHeartView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FooterHeartModel {
    pub svg: &'static str,
}

impl From<&FooterHeartView> for FooterHeartModel {
    fn from(view: &FooterHeartView) -> Self {
        let FooterHeartView { svg } = view.clone();
        Self { svg }
    }
}

impl Layer for FooterHeartModel {
    type Layer = PresentationLayer;
}

impl Model for FooterHeartModel {
    type View = FooterHeartView;
}
