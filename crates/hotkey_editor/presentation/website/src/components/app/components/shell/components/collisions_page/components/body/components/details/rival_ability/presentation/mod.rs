use super::model::RivalAbilityModel;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct RivalAbilityPresentation {
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) icon_source: Option<String>,
    pub(super) icon_alternative: String,
    pub(super) name: String,
    pub(super) ability_identity: ObjectIdentity,
}

pub(super) fn use_rival_ability(props: &RivalAbilityModel) -> RivalAbilityPresentation {
    let name = props.ability_name.clone();
    let ability_identity = props.ability_identity;
    let unit_identity = props.unit_identity;
    let icon_source = props.icon_address.clone();
    let icon_alternative = name.clone();
    let view_navigation = use_view_navigation();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        view_navigation.open_unit(unit_identity)
    });
    RivalAbilityPresentation {
        click_handler,
        icon_source,
        icon_alternative,
        name,
        ability_identity,
    }
}

impl Layer for RivalAbilityPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for RivalAbilityPresentation {
    type Model = RivalAbilityModel;
}
