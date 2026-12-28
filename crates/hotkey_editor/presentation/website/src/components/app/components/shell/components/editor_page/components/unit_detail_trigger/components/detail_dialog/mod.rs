pub mod components;
mod model;
mod presentation;
mod view;

pub use view::DetailDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::unit_detail_dialog_body::UnitDetailDialogBodyView;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::DetailDialogModel;
use presentation::{DetailDialogPresentation, ResolvedDialogUnit, use_detail_dialog};
use tw_macro::assert_component;

#[component]
pub fn DetailDialog(props: DetailDialogView) -> Element {
    let model = DetailDialogModel::from(&props);
    let DetailDialogPresentation {
        open_state,
        open_change_handler,
        icon,
    } = use_detail_dialog(&model);
    let ResolvedDialogUnit {
        unit_name,
        portrait_address,
        description_text,
        combat,
        hero_attributes,
        evasion,
    } = icon;
    let body = UnitDetailDialogBodyView {
        portrait_address,
        description_text,
        combat,
        hero_attributes,
        evasion,
    };
    rsx! {
        WarcraftDialog::<UnitDetailDialogBodyView, EmptyRegion> {
            title: unit_name,
            body,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(DetailDialog);
