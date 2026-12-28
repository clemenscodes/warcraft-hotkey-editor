use super::view::FooterHeartView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct FooterHeartModel {
    pub graphic: &'static str,
}

impl From<&FooterHeartView> for FooterHeartModel {
    fn from(view: &FooterHeartView) -> Self {
        let FooterHeartView { graphic } = view.clone();
        Self { graphic }
    }
}

impl Layer for FooterHeartModel {
    type Layer = PresentationLayer;
}

impl Model for FooterHeartModel {
    type View = FooterHeartView;
}
