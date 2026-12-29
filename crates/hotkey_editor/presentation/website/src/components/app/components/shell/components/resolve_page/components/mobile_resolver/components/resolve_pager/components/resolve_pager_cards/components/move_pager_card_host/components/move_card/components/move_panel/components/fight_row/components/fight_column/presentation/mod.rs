use super::model::FightColumnModel;
use crate::services::carriers::InspectedAbility;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct FightColumnPresentation {
    pub(super) name: String,
    pub(super) object_identity: ObjectIdentity,
    pub(super) has_unit: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) icon_address: Option<String>,
    pub(super) carrier_count: usize,
    pub(super) lock_state: bool,
    pub(super) inspection: InspectedAbility,
}

pub(super) fn use_fight_column(props: &FightColumnModel) -> FightColumnPresentation {
    let view_navigation = use_view_navigation();
    let move_view = props.move_view.clone();
    let mover = move_view.mover();
    let mover_unit_identity = move_view.mover_unit_identity();
    let has_unit = mover_unit_identity.is_some();
    let name = mover.name().to_owned();
    let object_identity = mover.object_identity();
    let icon_address = mover.icon_address().map(str::to_owned);
    let carrier_count = move_view.mover_carrier_count();
    let carrier_unit_identities_reference = move_view.mover_carrier_unit_identities();
    let carrier_unit_identities = carrier_unit_identities_reference.to_vec();
    let lock_state = carrier_unit_identities.is_empty();
    let inspection_name = name.clone();
    let inspection = InspectedAbility::from((inspection_name, carrier_unit_identities));
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        mover_unit_identity
            .into_iter()
            .for_each(|unit_identity| view_navigation.open_unit(unit_identity));
    });
    FightColumnPresentation {
        name,
        object_identity,
        has_unit,
        click_handler,
        icon_address,
        carrier_count,
        lock_state,
        inspection,
    }
}

impl Layer for FightColumnPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for FightColumnPresentation {
    type Model = FightColumnModel;
}
