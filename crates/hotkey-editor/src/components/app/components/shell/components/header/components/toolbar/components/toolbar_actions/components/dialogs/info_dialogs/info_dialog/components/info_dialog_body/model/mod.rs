use super::view::InfoDialogBodyView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoDialogBodyModel {
    pub intro: &'static str,
    pub caution: Option<&'static str>,
}

impl From<&InfoDialogBodyView> for InfoDialogBodyModel {
    fn from(view: &InfoDialogBodyView) -> Self {
        let InfoDialogBodyView { intro, caution } = view.clone();
        Self { intro, caution }
    }
}

impl Layer for InfoDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for InfoDialogBodyModel {
    type View = InfoDialogBodyView;
}
