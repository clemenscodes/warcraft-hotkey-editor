use super::view::FilterSwitchView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FilterSwitchModel {
    pub is_on: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&FilterSwitchView> for FilterSwitchModel {
    fn from(view: &FilterSwitchView) -> Self {
        let FilterSwitchView { is_on, onclick } = view.clone();
        Self { is_on, onclick }
    }
}

impl Layer for FilterSwitchModel {
    type Layer = PresentationLayer;
}

impl Model for FilterSwitchModel {
    type View = FilterSwitchView;
}
