use super::model::AbilityIconModel;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::{EventHandler, MouseEvent, Signal, WritableExt, use_signal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

pub(super) struct AbilityIconPresentation {
    pub(super) open_state: Signal<Option<InspectedAbility>>,
    pub(super) icon_src: Option<String>,
    pub(super) icon_alt: String,
    pub(super) count: usize,
    pub(super) is_winner: bool,
    pub(super) title: String,
    pub(super) lock_state: bool,
    pub(super) onclick: EventHandler<MouseEvent>,
}

pub(super) fn use_ability_icon(props: &AbilityIconModel) -> AbilityIconPresentation {
    let mut open_state = use_signal(|| None::<InspectedAbility>);
    let inspection = props.inspection.clone();
    let onclick = EventHandler::new(move |_event: MouseEvent| {
        let open_inspection = inspection.clone();
        open_state.set(Some(open_inspection));
    });
    let name = props.name.clone();
    let carrier_count = props.carrier_count;
    let title = format!("{name} — {carrier_count} carriers");
    let icon_src = props.icon_url.clone();
    let icon_alt = name;
    let count = carrier_count;
    let is_winner = props.is_winner;
    let lock_state = props.lock_state;
    AbilityIconPresentation {
        open_state,
        icon_src,
        icon_alt,
        count,
        is_winner,
        title,
        lock_state,
        onclick,
    }
}

impl Layer for AbilityIconPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for AbilityIconPresentation {
    type Model = AbilityIconModel;
}
