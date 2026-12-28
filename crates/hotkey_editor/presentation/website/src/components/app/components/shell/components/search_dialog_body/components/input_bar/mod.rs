pub mod components;
mod model;
mod view;

pub use view::InputBarView;
mod style;

use crate::components::app::components::shell::components::search_dialog_body::components::input_bar::components::glyph_icon::GlyphIcon;
use crate::components::app::components::shell::components::search_dialog_body::components::input_bar::components::unit_list_search_input::UnitListSearchInput;
use components::filter_trigger::FilterTrigger;
use components::search_clear::SearchClear;
use dioxus::prelude::{Element, ReadableExt, component, dioxus_elements, rsx};
use model::InputBarModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InputBar(props: InputBarView) -> Element {
    let model = InputBarModel::from(&props);
    let value = model.value;
    let placeholder = model.placeholder;
    let input_handler = model.input_handler;
    let keydown_handler = model.keydown_handler;
    let clear_handler = model.clear_handler;
    let text_presence = !value.read().is_empty();
    let active_filter_count = model.active_filter_count;
    let panel_state = model.panel_state;
    let toggle_panel_handler = model.toggle_panel_handler;
    rsx! {
        div {
            class: CLASS,
            FilterTrigger {
                activity: panel_state,
                count: active_filter_count,
                click_handler: toggle_panel_handler,
            }
            GlyphIcon {}
            UnitListSearchInput {
                value,
                placeholder,
                input_handler,
                keydown_handler,
            }
            if text_presence {
                SearchClear {
                    click_handler: clear_handler,
                }
            }
        }
    }
}

assert_component!(InputBar);
