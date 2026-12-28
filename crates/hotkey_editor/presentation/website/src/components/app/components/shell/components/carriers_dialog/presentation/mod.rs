use super::model::CarriersDialogModel;
use crate::services::carriers::{self, CarrierUnitView};
use crate::services::game_reference::use_game_reference;
use dioxus::prelude::Callback;
use dioxus::prelude::ReadableExt;

pub(super) struct OpenCarriersDialog {
    pub(super) title: String,
    pub(super) carriers: Vec<CarrierUnitView>,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_carriers_dialog(props: &CarriersDialogModel) -> Option<OpenCarriersDialog> {
    let ability = props.ability.clone()?;
    let title = ability.ability_name().to_owned();
    let carrier_unit_identities = ability.carrier_unit_identities();
    let carriers = carriers::resolve_carriers(
        use_game_reference().read().catalog(),
        carrier_unit_identities,
    );
    let close_handler = props.close_handler;
    let open_change_handler = Callback::new(move |_open_state: bool| close_handler.call(()));
    let dialog = OpenCarriersDialog {
        title,
        carriers,
        open_change_handler,
    };
    Some(dialog)
}
