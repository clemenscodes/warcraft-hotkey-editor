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
pub fn DetailDialog(props: DetailDialogModel) -> Element {
    let DetailDialogPresentation {
        open,
        on_open_change,
        icon,
    } = use_detail_dialog(&props);
    let Some(icon) = icon else {
        return rsx! {};
    };
    let ResolvedDialogUnit {
        unit_name,
        portrait_url,
        description_text,
        combat,
        hero_attributes,
        evasion,
    } = icon;
    let body = UnitDetailDialogBodyView {
        portrait_url,
        description_text,
        combat,
        hero_attributes,
        evasion,
    };
    rsx! {
        WarcraftDialog::<UnitDetailDialogBodyView, EmptyRegion> {
            title: unit_name,
            body,
            open,
            on_open_change,
        }
    }
}

assert_component!(DetailDialog);
