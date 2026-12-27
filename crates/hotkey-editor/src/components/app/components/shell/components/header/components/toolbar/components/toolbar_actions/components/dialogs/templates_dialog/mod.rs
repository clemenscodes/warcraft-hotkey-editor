pub mod components;
mod data;
mod model;
mod presentation;
mod view;

pub use view::TemplatesDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::templates_dialog_body::TemplatesDialogBodyView;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::TemplatesDialogModel;
use presentation::{TemplatesDialogPresentation, use_templates_dialog};
use tw_macro::assert_component;

#[component]
pub fn TemplatesDialog(props: TemplatesDialogModel) -> Element {
    let TemplatesDialogPresentation {
        open,
        on_open_change,
        cards,
    } = use_templates_dialog(&props);
    let body = TemplatesDialogBodyView { cards };
    rsx! {
        WarcraftDialog::<TemplatesDialogBodyView,EmptyRegion> {
            title: data::TITLE,
            body,
            open,
            on_open_change,
        }
    }
}

assert_component!(TemplatesDialog);
