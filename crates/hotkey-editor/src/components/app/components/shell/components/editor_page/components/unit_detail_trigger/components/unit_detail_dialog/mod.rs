pub mod components;
mod model;
mod presentation;
mod view;

pub use view::UnitDetailDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::unit_detail_dialog_body::UnitDetailDialogBodyView;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::UnitDetailDialogModel;
use presentation::{ResolvedDialogUnit, UnitDetailDialogPresentation, use_unit_detail_dialog};
use tw_macro::assert_component;

#[component]
pub fn UnitDetailDialog(props: UnitDetailDialogModel) -> Element {
    let UnitDetailDialogPresentation {
        open,
        on_open_change,
        icon,
    } = use_unit_detail_dialog(&props);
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

assert_component!(UnitDetailDialog);
