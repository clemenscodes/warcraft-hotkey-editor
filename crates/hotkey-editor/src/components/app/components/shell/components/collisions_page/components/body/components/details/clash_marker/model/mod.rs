use super::state::ClashMarker;
use super::view::ClashMarkerView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ClashMarkerModel {
    pub marker: ClashMarker,
    #[props(default)]
    pub is_top: bool,
}

impl From<&ClashMarkerView> for ClashMarkerModel {
    fn from(view: &ClashMarkerView) -> Self {
        let ClashMarkerView { marker, is_top } = view.clone();
        Self { marker, is_top }
    }
}

impl Layer for ClashMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for ClashMarkerModel {
    type View = ClashMarkerView;
}
