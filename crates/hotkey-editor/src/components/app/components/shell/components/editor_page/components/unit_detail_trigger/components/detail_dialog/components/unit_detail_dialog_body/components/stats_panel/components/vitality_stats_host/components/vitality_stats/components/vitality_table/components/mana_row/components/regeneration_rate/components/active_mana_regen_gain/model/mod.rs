use super::view::ActiveManaRegenGainView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveManaRegenGainModel {
    #[props(into)]
    pub text: String,
}

impl From<&ActiveManaRegenGainView> for ActiveManaRegenGainModel {
    fn from(view: &ActiveManaRegenGainView) -> Self {
        let ActiveManaRegenGainView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ActiveManaRegenGainModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveManaRegenGainModel {
    type View = ActiveManaRegenGainView;
}
