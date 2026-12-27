pub mod components;
mod model;
mod view;

pub use view::ItemGroupView;
mod style;

use components::burger_upload_item::BurgerUploadItem;
use components::download_item::DownloadItem;
use components::help_item::HelpItem;
use components::preview_item::PreviewItem;
use components::redo_item::RedoItem;
use components::resolve_item::ResolveItem;
use components::system_hotkeys_item::SystemHotkeysItem;
use components::templates_item::TemplatesItem;
use components::undo_item::UndoItem;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ItemGroupModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ItemGroup(props: ItemGroupModel) -> Element {
    let on_close = props.on_close;
    rsx! {
        div {
            class: CLASS,
            role: "menu",
            aria_label: "File actions",
            UndoItem {
                on_close,
            }
            RedoItem {
                on_close,
            }
            BurgerUploadItem {}
            TemplatesItem {}
            SystemHotkeysItem {}
            ResolveItem {
                on_close,
            }
            PreviewItem {}
            DownloadItem {}
            HelpItem {}
        }
    }
}

assert_component!(ItemGroup);
