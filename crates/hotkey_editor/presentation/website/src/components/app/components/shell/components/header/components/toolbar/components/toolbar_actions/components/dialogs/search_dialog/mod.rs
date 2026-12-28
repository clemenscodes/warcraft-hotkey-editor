mod data;
mod model;
mod view;

pub use view::SearchDialogView;

use crate::components::app::components::shell::components::search_dialog_body::SearchDialogBodyView;
use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use crate::services::search_dialog::context::use_search_dialog_dismiss_provider;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::SearchDialogModel;
use tw_macro::assert_component;

#[component]
pub fn SearchDialog(props: SearchDialogView) -> Element {
    let model = SearchDialogModel::from(&props);
    let open_state = model.open_state;
    let open_change_handler = model.open_change_handler;
    use_search_dialog_dismiss_provider(open_change_handler);
    let body = SearchDialogBodyView::default();
    rsx! {
        WarcraftDialog::<SearchDialogBodyView, EmptyRegion> {
            title: data::TITLE,
            body,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(SearchDialog);
