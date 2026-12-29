use super::model::AbilityIconModel;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::{EventHandler, MouseEvent, Signal, WritableExt, use_signal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct AbilityIconPresentation {
    pub(super) open_state: Signal<Option<InspectedAbility>>,
    pub(super) icon_source: Option<String>,
    pub(super) icon_alternative: String,
    pub(super) count: usize,
    pub(super) winner_state: bool,
    pub(super) title: String,
    pub(super) lock_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_ability_icon(props: &AbilityIconModel) -> AbilityIconPresentation {
    let mut open_state = use_signal(|| None::<InspectedAbility>);
    let inspection = props.inspection.clone();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        let open_inspection = inspection.clone();
        open_state.set(Some(open_inspection));
    });
    let name = props.name.clone();
    let carrier_count = props.carrier_count;
    let title = format!("{name} — {carrier_count} carriers");
    let icon_source = props.icon_address.clone();
    let icon_alternative = name;
    let count = carrier_count;
    let winner_state = props.winner_state;
    let lock_state = props.lock_state;
    AbilityIconPresentation {
        open_state,
        icon_source,
        icon_alternative,
        count,
        winner_state,
        title,
        lock_state,
        click_handler,
    }
}

impl Layer for AbilityIconPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for AbilityIconPresentation {
    type Model = AbilityIconModel;
}
