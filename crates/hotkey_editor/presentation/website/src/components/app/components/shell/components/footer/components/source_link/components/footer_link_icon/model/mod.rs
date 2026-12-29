use super::view::FooterLinkIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FooterLinkIconModel {
    pub icon: Option<&'static str>,
}

impl From<&FooterLinkIconView> for FooterLinkIconModel {
    fn from(view: &FooterLinkIconView) -> Self {
        let FooterLinkIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for FooterLinkIconModel {
    type Layer = PresentationLayer;
}

impl Model for FooterLinkIconModel {
    type View = FooterLinkIconView;
}
