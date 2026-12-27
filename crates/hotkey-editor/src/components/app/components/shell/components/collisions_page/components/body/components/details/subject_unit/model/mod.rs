use super::view::SubjectUnitView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;
#[derive(Props, Clone, PartialEq)]
pub struct SubjectUnitModel {
    pub unit_id: ObjectIdentity,
    pub icon_url: Option<String>,
    #[props(into)]
    pub name: String,
}

impl From<&SubjectUnitView> for SubjectUnitModel {
    fn from(view: &SubjectUnitView) -> Self {
        let SubjectUnitView {
            unit_id,
            icon_url,
            name,
        } = view.clone();
        Self {
            unit_id,
            icon_url,
            name,
        }
    }
}

impl Layer for SubjectUnitModel {
    type Layer = PresentationLayer;
}

impl Model for SubjectUnitModel {
    type View = SubjectUnitView;
}
