use super::icon_radius::IconRadius;
use super::view::FramedIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FramedIconModel {
    pub source: Option<String>,
    pub alternative: String,
    pub radius: IconRadius,
    pub hover_glow: bool,
    pub placeholder: bool,
}

impl From<&FramedIconView> for FramedIconModel {
    fn from(view: &FramedIconView) -> Self {
        let FramedIconView {
            source,
            alternative,
            radius,
            hover_glow,
            placeholder,
        } = view.clone();
        Self {
            source,
            alternative,
            radius,
            hover_glow,
            placeholder,
        }
    }
}

impl Layer for FramedIconModel {
    type Layer = PresentationLayer;
}

impl Model for FramedIconModel {
    type View = FramedIconView;
}
