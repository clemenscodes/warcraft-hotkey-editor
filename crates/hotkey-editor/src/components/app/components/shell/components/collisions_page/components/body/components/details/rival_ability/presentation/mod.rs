use super::model::RivalAbilityModel;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use warcraft_core_identity::ObjectIdentity;

pub(super) struct RivalAbilityPresentation {
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) icon_src: Option<String>,
    pub(super) icon_alt: String,
    pub(super) name: String,
    pub(super) ability_id: ObjectIdentity,
}

pub(super) fn use_rival_ability(props: &RivalAbilityModel) -> RivalAbilityPresentation {
    let name = props.ability_name.clone();
    let ability_id = props.ability_id;
    let unit_id = props.unit_id;
    let icon_src = props.icon_url.clone();
    let icon_alt = name.clone();
    let view_navigation = use_view_navigation();
    let onclick = EventHandler::new(move |_event: MouseEvent| view_navigation.open_unit(unit_id));
    RivalAbilityPresentation {
        onclick,
        icon_src,
        icon_alt,
        name,
        ability_id,
    }
}

impl Layer for RivalAbilityPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for RivalAbilityPresentation {
    type Model = RivalAbilityModel;
}
